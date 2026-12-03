//! Enterprise CRM Database Schema DDL & Auto-Migration.
//!
//! Provides automated, idempotent generation of CRM tables without altering
//! or colliding with standard Saleor tables.

use sea_orm::{ConnectionTrait, DatabaseConnection, DbBackend, Statement};
use crate::Result;

pub const CRM_SCHEMA_DDL: &str = r#"
CREATE TABLE IF NOT EXISTS crm_product_reviews (
    id UUID PRIMARY KEY,
    product_id INT NOT NULL,
    user_id INT,
    user_email VARCHAR(255) NOT NULL,
    user_name VARCHAR(255) NOT NULL,
    rating SMALLINT NOT NULL CHECK (rating >= 1 AND rating <= 5),
    title VARCHAR(255),
    content TEXT NOT NULL,
    pros JSONB NOT NULL DEFAULT '[]'::jsonb,
    cons JSONB NOT NULL DEFAULT '[]'::jsonb,
    is_verified_buyer BOOLEAN NOT NULL DEFAULT FALSE,
    status VARCHAR(30) NOT NULL DEFAULT 'PENDING',
    admin_reply TEXT,
    admin_reply_at TIMESTAMPTZ,
    likes_count INT NOT NULL DEFAULT 0,
    dislikes_count INT NOT NULL DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX IF NOT EXISTS idx_crm_reviews_product_status ON crm_product_reviews(product_id, status);
CREATE INDEX IF NOT EXISTS idx_crm_reviews_user_id ON crm_product_reviews(user_id);

CREATE TABLE IF NOT EXISTS crm_wallets (
    id UUID PRIMARY KEY,
    user_id INT NOT NULL UNIQUE,
    balance DECIMAL(15, 2) NOT NULL DEFAULT 0.00 CHECK (balance >= 0.00),
    currency VARCHAR(10) NOT NULL DEFAULT 'USD',
    is_frozen BOOLEAN NOT NULL DEFAULT FALSE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX IF NOT EXISTS idx_crm_wallets_user_id ON crm_wallets(user_id);

CREATE TABLE IF NOT EXISTS crm_wallet_transactions (
    id UUID PRIMARY KEY,
    wallet_id UUID NOT NULL REFERENCES crm_wallets(id) ON DELETE CASCADE,
    amount DECIMAL(15, 2) NOT NULL,
    transaction_type VARCHAR(40) NOT NULL,
    reference_id VARCHAR(255),
    description TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX IF NOT EXISTS idx_crm_wallet_tx_wallet_id ON crm_wallet_transactions(wallet_id);
CREATE INDEX IF NOT EXISTS idx_crm_wallet_tx_created ON crm_wallet_transactions(created_at);
CREATE UNIQUE INDEX IF NOT EXISTS idx_crm_wallet_tx_idempotency
    ON crm_wallet_transactions(wallet_id, transaction_type, reference_id)
    WHERE reference_id IS NOT NULL;

CREATE TABLE IF NOT EXISTS crm_tickets (
    id UUID PRIMARY KEY,
    ticket_number VARCHAR(50) NOT NULL UNIQUE,
    user_id INT NOT NULL,
    order_id UUID,
    subject VARCHAR(255) NOT NULL,
    priority VARCHAR(30) NOT NULL DEFAULT 'MEDIUM',
    status VARCHAR(30) NOT NULL DEFAULT 'OPEN',
    department VARCHAR(50) NOT NULL DEFAULT 'SUPPORT',
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX IF NOT EXISTS idx_crm_tickets_user_id ON crm_tickets(user_id);
CREATE INDEX IF NOT EXISTS idx_crm_tickets_status ON crm_tickets(status);
CREATE INDEX IF NOT EXISTS idx_crm_tickets_order_id ON crm_tickets(order_id);

CREATE TABLE IF NOT EXISTS crm_ticket_messages (
    id UUID PRIMARY KEY,
    ticket_id UUID NOT NULL REFERENCES crm_tickets(id) ON DELETE CASCADE,
    sender_user_id INT NOT NULL,
    is_staff BOOLEAN NOT NULL DEFAULT FALSE,
    message TEXT NOT NULL,
    attachments JSONB NOT NULL DEFAULT '[]'::jsonb,
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX IF NOT EXISTS idx_crm_ticket_msgs_ticket_id ON crm_ticket_messages(ticket_id);
"#;

/// Apply CRM schema DDL migration to the database
pub async fn apply_crm_migrations(db: &DatabaseConnection) -> Result<()> {
    let stmts: Vec<&str> = CRM_SCHEMA_DDL
        .split(';')
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .collect();

    for stmt_sql in stmts {
        let stmt = Statement::from_string(DbBackend::Postgres, stmt_sql.to_string());
        db.execute(stmt).await?;
    }

    Ok(())
}
