//! Customer and staff audit events.

use chrono::Utc;
use sea_orm::{ActiveModelTrait, ConnectionTrait, Set};
use uuid::Uuid;

use crate::{entities::account_customerevent, Result};

/// Append a `CustomerEvent` row (Django `events.py` emitters).
pub async fn log_event(
    db: &impl ConnectionTrait,
    user_id: i32,
    event_type: &str,
    order_id: Option<Uuid>,
    parameters: serde_json::Value,
) -> Result<()> {
    account_customerevent::ActiveModel {
        date: Set(Utc::now().into()),
        r#type: Set(event_type.to_string()),
        parameters: Set(parameters),
        user_id: Set(Some(user_id)),
        app_id: Set(None),
        order_id: Set(order_id),
        ..Default::default()
    }
    .insert(db)
    .await?;
    Ok(())
}
