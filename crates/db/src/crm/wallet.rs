//! Customer Digital Wallet & Ledger Transactions Service.

use chrono::Utc;
use rust_decimal::Decimal;
use sea_orm::{
    ConnectionTrait, DatabaseConnection, DbBackend, FromQueryResult, Statement,
    TransactionTrait,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use saleor_rustify_core::crm::{WalletDomain, WalletTransactionType};
use crate::{DbError, Result};

#[derive(Debug, Clone, FromQueryResult, Serialize, Deserialize)]
pub struct WalletRow {
    pub id: Uuid,
    pub user_id: i32,
    pub balance: Decimal,
    pub currency: String,
    pub is_frozen: bool,
    pub created_at: chrono::DateTime<Utc>,
    pub updated_at: chrono::DateTime<Utc>,
}

#[derive(Debug, Clone, FromQueryResult, Serialize, Deserialize)]
pub struct WalletTransactionRow {
    pub id: Uuid,
    pub wallet_id: Uuid,
    pub amount: Decimal,
    pub transaction_type: String,
    pub reference_id: Option<String>,
    pub description: String,
    pub created_at: chrono::DateTime<Utc>,
}

/// Retrieve or initialize a user's wallet
pub async fn get_or_create_wallet(
    db: &DatabaseConnection,
    user_id: i32,
    currency: &str,
) -> Result<WalletRow> {
    let sql = "SELECT * FROM crm_wallets WHERE user_id = $1";
    let stmt = Statement::from_sql_and_values(DbBackend::Postgres, sql, [user_id.into()]);
    if let Some(w) = WalletRow::find_by_statement(stmt).one(db).await? {
        return Ok(w);
    }

    let wallet_id = Uuid::new_v4();
    let now = Utc::now();
    let insert_sql = r#"
        INSERT INTO crm_wallets (id, user_id, balance, currency, is_frozen, created_at, updated_at)
        VALUES ($1, $2, 0.00, $3, false, $4, $5)
        ON CONFLICT (user_id) DO UPDATE SET updated_at = EXCLUDED.updated_at
        RETURNING *
    "#;
    let insert_stmt = Statement::from_sql_and_values(
        DbBackend::Postgres,
        insert_sql,
        [wallet_id.into(), user_id.into(), currency.to_string().into(), now.into(), now.into()],
    );
    let row = WalletRow::find_by_statement(insert_stmt)
        .one(db)
        .await?
        .ok_or_else(|| DbError::App("failed to create wallet".into()))?;
    Ok(row)
}

/// Atomic wallet transaction: balance adjustment + ledger audit row
pub async fn transact_wallet(
    db: &DatabaseConnection,
    user_id: i32,
    tx_type: WalletTransactionType,
    amount: Decimal,
    reference_id: Option<String>,
    description: &str,
) -> Result<WalletRow> {
    if amount <= Decimal::ZERO {
        return Err(DbError::App("transaction amount must be positive".into()));
    }

    let txn = db.begin().await?;

    // Lock wallet row for update
    let lock_sql = "SELECT * FROM crm_wallets WHERE user_id = $1 FOR UPDATE";
    let lock_stmt = Statement::from_sql_and_values(DbBackend::Postgres, lock_sql, [user_id.into()]);
    let current: WalletRow = match WalletRow::find_by_statement(lock_stmt).one(&txn).await? {
        Some(w) => w,
        None => {
            // create on the fly in transaction
            let wid = Uuid::new_v4();
            let now = Utc::now();
            let ins_sql = r#"
                INSERT INTO crm_wallets (id, user_id, balance, currency, is_frozen, created_at, updated_at)
                VALUES ($1, $2, 0.00, 'USD', false, $3, $4)
                RETURNING *
            "#;
            let ins_stmt = Statement::from_sql_and_values(
                DbBackend::Postgres,
                ins_sql,
                [wid.into(), user_id.into(), now.into(), now.into()],
            );
            WalletRow::find_by_statement(ins_stmt).one(&txn).await?.unwrap()
        }
    };

    let mut domain = WalletDomain {
        id: current.id,
        user_id: current.user_id,
        balance: current.balance,
        currency: current.currency.clone(),
        is_frozen: current.is_frozen,
        created_at: current.created_at,
        updated_at: current.updated_at,
    };

    domain.apply_transaction(tx_type, amount).map_err(|e| DbError::App(e.to_string()))?;

    // Record ledger transaction row
    let tx_id = Uuid::new_v4();
    let tx_sql = r#"
        INSERT INTO crm_wallet_transactions (id, wallet_id, amount, transaction_type, reference_id, description, created_at)
        VALUES ($1, $2, $3, $4, $5, $6, $7)
    "#;
    let signed_amount = if tx_type.is_debit() { -amount } else { amount };
    let tx_stmt = Statement::from_sql_and_values(
        DbBackend::Postgres,
        tx_sql,
        [
            tx_id.into(),
            current.id.into(),
            signed_amount.into(),
            tx_type.as_str().into(),
            reference_id.into(),
            description.to_string().into(),
            Utc::now().into(),
        ],
    );
    txn.execute(tx_stmt).await?;

    // Update wallet balance
    let upd_sql = "UPDATE crm_wallets SET balance = $1, updated_at = $2 WHERE id = $3 RETURNING *";
    let upd_stmt = Statement::from_sql_and_values(
        DbBackend::Postgres,
        upd_sql,
        [domain.balance.into(), Utc::now().into(), current.id.into()],
    );
    let updated_wallet = WalletRow::find_by_statement(upd_stmt)
        .one(&txn)
        .await?
        .ok_or_else(|| DbError::App("failed to update wallet balance".into()))?;

    txn.commit().await?;
    Ok(updated_wallet)
}

/// Retrieve a wallet by id (used for ownership checks on read paths).
pub async fn get_wallet_by_id(
    db: &DatabaseConnection,
    wallet_id: Uuid,
) -> Result<Option<WalletRow>> {
    let sql = "SELECT * FROM crm_wallets WHERE id = $1";
    let stmt = Statement::from_sql_and_values(DbBackend::Postgres, sql, [wallet_id.into()]);
    Ok(WalletRow::find_by_statement(stmt).one(db).await?)
}

/// Retrieve wallet transaction history
pub async fn list_wallet_transactions(
    db: &DatabaseConnection,
    wallet_id: Uuid,
    limit: u64,
    offset: u64,
) -> Result<Vec<WalletTransactionRow>> {
    let sql = format!(
        "SELECT * FROM crm_wallet_transactions WHERE wallet_id = $1 ORDER BY created_at DESC LIMIT {} OFFSET {}",
        limit, offset
    );
    let stmt = Statement::from_sql_and_values(DbBackend::Postgres, &sql, [wallet_id.into()]);
    let rows = WalletTransactionRow::find_by_statement(stmt).all(db).await?;
    Ok(rows)
}
