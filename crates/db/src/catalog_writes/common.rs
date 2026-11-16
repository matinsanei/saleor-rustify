//! Common helpers for catalog writes.

use chrono::Utc;
use sea_orm::{ConnectionTrait, Statement};

use crate::{DbError, Result};

pub fn now() -> sea_orm::prelude::DateTimeWithTimeZone {
    Utc::now().into()
}

pub async fn exec(db: &impl ConnectionTrait, sql: &str, params: Vec<sea_orm::Value>) -> Result<u64> {
    let st = Statement::from_sql_and_values(sea_orm::DatabaseBackend::Postgres, sql, params);
    Ok(db.execute(st).await.map_err(DbError::SeaOrm)?.rows_affected())
}

/// Best-effort plaintext for EditorJS JSON descriptions (Saleor's
/// `description_plaintext` feeds search; exact JS sanitizer not ported).
pub fn plaintext_of(desc_json: &str) -> String {
    let mut out = String::new();
    let mut rest = desc_json;
    while let Some(i) = rest.find("\"text\"") {
        rest = &rest[i + 6..];
        let rest2 = rest.trim_start_matches([':', ' ', '"']);
        let mut val = String::new();
        let mut esc = false;
        let mut closed = false;
        for c in rest2.chars() {
            if esc {
                match c {
                    'n' => val.push('\n'),
                    't' => val.push('\t'),
                    other => val.push(other),
                }
                esc = false;
            } else if c == '\\' {
                esc = true;
            } else if c == '"' {
                closed = true;
                break;
            } else {
                val.push(c);
            }
        }
        if !closed {
            break;
        }
        if !val.trim().is_empty() {
            if !out.is_empty() {
                out.push(' ');
            }
            out.push_str(val.trim());
        }
        rest = &rest2[val.len()..];
    }
    out
}

pub async fn slug_taken(db: &impl ConnectionTrait, table: &str, slug: &str, not_id: Option<i32>) -> Result<bool> {
    let sql = match not_id {
        Some(_) => format!("SELECT 1 FROM {table} WHERE slug = $1 AND id <> $2 LIMIT 1"),
        None => format!("SELECT 1 FROM {table} WHERE slug = $1 LIMIT 1"),
    };
    let mut params: Vec<sea_orm::Value> = vec![slug.to_string().into()];
    if let Some(n) = not_id {
        params.push(n.into());
    }
    let st = Statement::from_sql_and_values(sea_orm::DatabaseBackend::Postgres, sql, params);
    Ok(db.query_one(st).await.map_err(DbError::SeaOrm)?.is_some())
}
