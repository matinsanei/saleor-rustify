//! Omnichannel Customer Support Helpdesk / Tickets Service.

use chrono::Utc;
use sea_orm::{
    ConnectionTrait, DatabaseConnection, DbBackend, FromQueryResult, Statement,
    TransactionTrait,
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use uuid::Uuid;

use saleor_rustify_core::crm::{TicketDepartment, TicketPriority, TicketStatus};
use crate::{DbError, Result};

#[derive(Debug, Clone, FromQueryResult, Serialize, Deserialize)]
pub struct TicketRow {
    pub id: Uuid,
    pub ticket_number: String,
    pub user_id: i32,
    pub order_id: Option<Uuid>,
    pub subject: String,
    pub priority: String,
    pub status: String,
    pub department: String,
    pub created_at: chrono::DateTime<Utc>,
    pub updated_at: chrono::DateTime<Utc>,
}

#[derive(Debug, Clone, FromQueryResult, Serialize, Deserialize)]
pub struct TicketMessageRow {
    pub id: Uuid,
    pub ticket_id: Uuid,
    pub sender_user_id: i32,
    pub is_staff: bool,
    pub message: String,
    pub attachments: serde_json::Value,
    pub created_at: chrono::DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TicketDetails {
    pub ticket: TicketRow,
    pub messages: Vec<TicketMessageRow>,
}

/// Create a new support ticket with initial message
pub async fn create_ticket(
    db: &DatabaseConnection,
    user_id: i32,
    order_id: Option<Uuid>,
    subject: &str,
    priority: TicketPriority,
    department: TicketDepartment,
    initial_message: &str,
    attachments: Vec<String>,
) -> Result<TicketRow> {
    if subject.trim().is_empty() {
        return Err(DbError::App("ticket subject cannot be empty".into()));
    }
    if initial_message.trim().is_empty() {
        return Err(DbError::App("initial ticket message cannot be empty".into()));
    }

    let txn = db.begin().await?;
    let ticket_id = Uuid::new_v4();
    let now = Utc::now();
    let ticket_num = format!("TCK-{}", &ticket_id.to_string()[..8].to_uppercase());

    let ins_ticket = r#"
        INSERT INTO crm_tickets (id, ticket_number, user_id, order_id, subject, priority, status, department, created_at, updated_at)
        VALUES ($1, $2, $3, $4, $5, $6, 'OPEN', $7, $8, $9)
        RETURNING *
    "#;
    let stmt = Statement::from_sql_and_values(
        DbBackend::Postgres,
        ins_ticket,
        [
            ticket_id.into(),
            ticket_num.into(),
            user_id.into(),
            order_id.into(),
            subject.to_string().into(),
            priority.as_str().into(),
            department.as_str().into(),
            now.into(),
            now.into(),
        ],
    );
    let row: TicketRow = TicketRow::find_by_statement(stmt)
        .one(&txn)
        .await?
        .ok_or_else(|| DbError::App("failed to create ticket".into()))?;

    // Create initial message
    let msg_id = Uuid::new_v4();
    let ins_msg = r#"
        INSERT INTO crm_ticket_messages (id, ticket_id, sender_user_id, is_staff, message, attachments, created_at)
        VALUES ($1, $2, $3, false, $4, $5, $6)
    "#;
    let msg_stmt = Statement::from_sql_and_values(
        DbBackend::Postgres,
        ins_msg,
        [
            msg_id.into(),
            ticket_id.into(),
            user_id.into(),
            initial_message.to_string().into(),
            json!(attachments).into(),
            now.into(),
        ],
    );
    txn.execute(msg_stmt).await?;

    txn.commit().await?;
    Ok(row)
}

/// Reply to an existing support ticket
pub async fn reply_ticket(
    db: &DatabaseConnection,
    ticket_id: Uuid,
    sender_user_id: i32,
    is_staff: bool,
    message: &str,
    attachments: Vec<String>,
) -> Result<TicketMessageRow> {
    if message.trim().is_empty() {
        return Err(DbError::App("message cannot be empty".into()));
    }

    let txn = db.begin().await?;
    let now = Utc::now();
    let next_status = if is_staff {
        TicketStatus::WaitingForCustomer
    } else {
        TicketStatus::InProgress
    };

    // Update ticket status & updated_at
    let upd_sql = "UPDATE crm_tickets SET status = $1, updated_at = $2 WHERE id = $3";
    let upd_stmt = Statement::from_sql_and_values(
        DbBackend::Postgres,
        upd_sql,
        [next_status.as_str().into(), now.into(), ticket_id.into()],
    );
    txn.execute(upd_stmt).await?;

    // Insert message
    let msg_id = Uuid::new_v4();
    let ins_sql = r#"
        INSERT INTO crm_ticket_messages (id, ticket_id, sender_user_id, is_staff, message, attachments, created_at)
        VALUES ($1, $2, $3, $4, $5, $6, $7)
        RETURNING *
    "#;
    let ins_stmt = Statement::from_sql_and_values(
        DbBackend::Postgres,
        ins_sql,
        [
            msg_id.into(),
            ticket_id.into(),
            sender_user_id.into(),
            is_staff.into(),
            message.to_string().into(),
            json!(attachments).into(),
            now.into(),
        ],
    );
    let row: TicketMessageRow = TicketMessageRow::find_by_statement(ins_stmt)
        .one(&txn)
        .await?
        .ok_or_else(|| DbError::App("failed to append ticket message".into()))?;

    txn.commit().await?;
    Ok(row)
}

/// Update ticket status (e.g. resolve, close, reopen)
pub async fn update_ticket_status(
    db: &DatabaseConnection,
    ticket_id: Uuid,
    status: TicketStatus,
) -> Result<()> {
    let now = Utc::now();
    let sql = "UPDATE crm_tickets SET status = $1, updated_at = $2 WHERE id = $3";
    let stmt = Statement::from_sql_and_values(
        DbBackend::Postgres,
        sql,
        [status.as_str().into(), now.into(), ticket_id.into()],
    );
    db.execute(stmt).await?;
    Ok(())
}

/// Retrieve full ticket details and chronological message thread
pub async fn get_ticket_with_messages(
    db: &DatabaseConnection,
    ticket_id: Uuid,
) -> Result<TicketDetails> {
    let t_sql = "SELECT * FROM crm_tickets WHERE id = $1";
    let t_stmt = Statement::from_sql_and_values(DbBackend::Postgres, t_sql, [ticket_id.into()]);
    let ticket: TicketRow = TicketRow::find_by_statement(t_stmt)
        .one(db)
        .await?
        .ok_or_else(|| DbError::App("ticket not found".into()))?;

    let m_sql = "SELECT * FROM crm_ticket_messages WHERE ticket_id = $1 ORDER BY created_at ASC";
    let m_stmt = Statement::from_sql_and_values(DbBackend::Postgres, m_sql, [ticket_id.into()]);
    let messages = TicketMessageRow::find_by_statement(m_stmt).all(db).await?;

    Ok(TicketDetails { ticket, messages })
}

/// List all tickets for a specific customer
pub async fn list_user_tickets(
    db: &DatabaseConnection,
    user_id: i32,
) -> Result<Vec<TicketRow>> {
    let sql = "SELECT * FROM crm_tickets WHERE user_id = $1 ORDER BY updated_at DESC";
    let stmt = Statement::from_sql_and_values(DbBackend::Postgres, sql, [user_id.into()]);
    let rows = TicketRow::find_by_statement(stmt).all(db).await?;
    Ok(rows)
}
