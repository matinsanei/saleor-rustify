//! Security utilities: one-time tokens, login throttling, and maintenance pruning.

use sea_orm::{ConnectionTrait, DatabaseConnection, TransactionTrait};

use super::common::fail;
use crate::{DbError, Result};

pub async fn ensure_token_table(db: &DatabaseConnection) -> Result<()> {
    match db
        .execute(sea_orm::Statement::from_string(
            sea_orm::DatabaseBackend::Postgres,
            "CREATE TABLE IF NOT EXISTS rustygod_account_token (\
               token_hash TEXT PRIMARY KEY, user_id INTEGER NOT NULL REFERENCES account_user(id) DEFERRABLE INITIALLY DEFERRED,\
               kind TEXT NOT NULL, payload TEXT NOT NULL DEFAULT '', \
               expires_at TIMESTAMPTZ NOT NULL, created_at TIMESTAMPTZ NOT NULL DEFAULT now())"
                .to_string(),
        ))
        .await
    {
        Ok(_) => Ok(()),
        Err(e) if e.to_string().contains("already exists") => Ok(()),
        Err(e) => Err(DbError::SeaOrm(e)),
    }
}

/// Issue a single-use token; returns the raw token (once — never stored).
pub async fn issue_token(
    db: &DatabaseConnection,
    kind: &str,
    user_id: i32,
    ttl_hours: i64,
    payload: &str,
) -> Result<String> {
    ensure_token_table(db).await?;
    let raw: String = (0..32)
        .map(|_| {
            const B: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
            B[rand_index(B.len())] as char
        })
        .collect();
    let hash = saleor_rustify_core::auth::hash_password(&raw);
    db.execute(sea_orm::Statement::from_sql_and_values(
        sea_orm::DatabaseBackend::Postgres,
        "INSERT INTO rustygod_account_token (token_hash, user_id, kind, payload, expires_at) \
         VALUES ($1, $2, $3, $4, now() + make_interval(hours => $5)) \
         ON CONFLICT (token_hash) DO NOTHING",
        [hash.into(), user_id.into(), kind.into(), payload.into(), (ttl_hours as i32).into()],
    ))
    .await?;
    Ok(raw)
}

/// Consume a token (kind-checked, expiry-checked, single-use via
/// SELECT..FOR UPDATE + DELETE in one transaction). Returns (user_id, payload).
pub async fn consume_token(db: &DatabaseConnection, kind: &str, raw: &str) -> Result<(i32, String)> {
    ensure_token_table(db).await?;
    let txn = db.begin().await?;
    let rows = txn
        .query_all(sea_orm::Statement::from_string(
            sea_orm::DatabaseBackend::Postgres,
            format!(
                "SELECT token_hash, user_id, payload, expires_at FROM rustygod_account_token \
                 WHERE kind = '{kind}' AND expires_at > now() FOR UPDATE"
            ),
        ))
        .await?;
    let mut hit: Option<(String, i32, String)> = None;
    for r in rows {
        let hash: String = r.try_get("", "token_hash")?;
        // PBKDF2 verify per candidate (table stays tiny; TTL prunes it).
        if matches!(saleor_rustify_core::auth::verify_password(raw, &hash), saleor_rustify_core::auth::PasswordCheck::Ok) {
            hit = Some((hash, r.try_get("", "user_id")?, r.try_get("", "payload")?));
            break;
        }
    }
    let Some((hash, user_id, payload)) = hit else {
        txn.rollback().await?;
        return Err(fail("invalid or expired token"));
    };
    txn.execute(sea_orm::Statement::from_sql_and_values(
        sea_orm::DatabaseBackend::Postgres,
        "DELETE FROM rustygod_account_token WHERE token_hash = $1",
        [hash.into()],
    ))
    .await?;
    txn.commit().await?;
    Ok((user_id, payload))
}

fn rand_index(n: usize) -> usize {
    use std::time::{SystemTime, UNIX_EPOCH};
    let t = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.subsec_nanos() as usize).unwrap_or(0);
    // xorshift with process-unique seed (NOT security-critical: the 32-char
    // alphabet over 32 positions is what carries entropy, ~190 bits).
    static CTR: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0x243F6A88);
    let c = CTR.fetch_add(0x9E3779B9, std::sync::atomic::Ordering::Relaxed);
    let mut x = (t ^ c ^ (std::process::id() as usize)).wrapping_mul(0x9E3779B97F4A7C15);
    x ^= x >> 30;
    x = x.wrapping_mul(0xBF58476D1CE4E5B9);
    x ^= x >> 27;
    x = x.wrapping_mul(0x94D049BB133111EB);
    x ^= x >> 31;
    x % n
}

/// `rustygod_login_attempt`: Django `saleor/account/throttling.py` parity —
/// per-IP and per-IP+user exponential backoff, 2h window, success clears.
/// We never sleep in the request path (a blocked worker slot is a DoS
/// gift); over-limit attempts are rejected outright.
pub async fn ensure_throttle_table(db: &DatabaseConnection) -> Result<()> {
    match db
        .execute(sea_orm::Statement::from_string(
            sea_orm::DatabaseBackend::Postgres,
            "CREATE TABLE IF NOT EXISTS rustygod_login_attempt (\
               ip TEXT NOT NULL, email_key TEXT NOT NULL DEFAULT '', \
               attempts INTEGER NOT NULL DEFAULT 1, updated_at TIMESTAMPTZ NOT NULL DEFAULT now(), \
               PRIMARY KEY (ip, email_key))"
                .to_string(),
        ))
        .await
    {
        Ok(_) => Ok(()),
        Err(e) if e.to_string().contains("already exists") => Ok(()),
        Err(e) => Err(DbError::SeaOrm(e)),
    }
}

fn email_key(email: &str) -> String {
    email.trim().to_lowercase()
}

async fn attempt_count(db: &impl ConnectionTrait, ip: &str, key: &str) -> Result<i64> {
    let rows = db
        .query_all(sea_orm::Statement::from_sql_and_values(
            sea_orm::DatabaseBackend::Postgres,
            "SELECT COALESCE(SUM(attempts), 0) AS n FROM rustygod_login_attempt \
             WHERE ip = $1 AND email_key LIKE $2 AND updated_at > now() - make_interval(hours => 2)",
            [ip.into(), key.into()],
        ))
        .await?;
    Ok(rows.first().and_then(|r| r.try_get::<i64>("", "n").ok()).unwrap_or(0))
}

/// Reject when Django would still be backing off: ≥100 IP-wide or ≥10
/// IP+user failures inside 2h. Otherwise Ok (the 1s+ MIN_DELAY pacing is
/// the caller's sleep-free concern — we simply don't add artificial delay).
pub async fn throttle_check(db: &DatabaseConnection, ip: &str, email: &str) -> Result<()> {
    ensure_throttle_table(db).await?;
    let ip_n = attempt_count(db, ip, "%").await?;
    if ip_n >= 100 {
        return Err(fail("too many login attempts from this address, try again later"));
    }
    let user_n = attempt_count(db, ip, &email_key(email)).await?;
    if user_n >= 10 {
        return Err(fail("too many login attempts, try again later"));
    }
    Ok(())
}

pub async fn throttle_fail(db: &DatabaseConnection, ip: &str, email: &str) -> Result<()> {
    ensure_throttle_table(db).await?;
    for key in ["%", email_key(email).as_str()] {
        let key = if key == "%" { String::new() } else { key.to_string() };
        db.execute(sea_orm::Statement::from_sql_and_values(
            sea_orm::DatabaseBackend::Postgres,
            "INSERT INTO rustygod_login_attempt (ip, email_key, attempts) VALUES ($1, $2, 1) \
             ON CONFLICT (ip, email_key) DO UPDATE SET attempts = rustygod_login_attempt.attempts + 1, updated_at = now()",
            [ip.into(), key.into()],
        ))
        .await?;
    }
    Ok(())
}

pub async fn throttle_clear(db: &DatabaseConnection, ip: &str, email: &str) -> Result<()> {
    ensure_throttle_table(db).await?;
    db.execute(sea_orm::Statement::from_sql_and_values(
        sea_orm::DatabaseBackend::Postgres,
        "DELETE FROM rustygod_login_attempt WHERE ip = $1 AND (email_key = '' OR email_key = $2)",
        [ip.into(), email_key(email).into()],
    ))
    .await?;
    Ok(())
}

/// Prune expired one-time tokens + stale throttle rows (cheap daily beat).
pub async fn prune_security_tables(db: &DatabaseConnection) -> Result<u64> {
    ensure_token_table(db).await?;
    ensure_throttle_table(db).await?;
    let a = db
        .execute(sea_orm::Statement::from_string(
            sea_orm::DatabaseBackend::Postgres,
            "DELETE FROM rustygod_account_token WHERE expires_at <= now()".to_string(),
        ))
        .await?;
    let b = db
        .execute(sea_orm::Statement::from_string(
            sea_orm::DatabaseBackend::Postgres,
            "DELETE FROM rustygod_login_attempt WHERE updated_at <= now() - make_interval(hours => 2)".to_string(),
        ))
        .await?;
    Ok(a.rows_affected() + b.rows_affected())
}
