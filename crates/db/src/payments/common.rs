//! Common payment helpers and status refreshes.

use rust_decimal::Decimal;
use saleor_rustify_core::psp::PspAction;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, EntityTrait, QueryFilter, Set,
};
use uuid::Uuid;

use crate::{
    entities::{order_order, payment_transactionitem},
    DbError, Result,
};

pub(crate) fn gateway_err(msg: impl Into<String>) -> DbError {
    DbError::SeaOrm(sea_orm::DbErr::Custom(msg.into()))
}

pub(crate) fn merge_json(cur: &serde_json::Value, upd: &serde_json::Value) -> serde_json::Value {
    let mut base = cur.as_object().cloned().unwrap_or_default();
    if let Some(u) = upd.as_object() {
        for (k, v) in u {
            base.insert(k.clone(), v.clone());
        }
    }
    serde_json::Value::Object(base)
}

/// Record-only types: Django's `get_already_existing_event` skips dedup
/// matching for these — they are customer-action records, not money.
pub(crate) fn is_record_only(event_type: &str) -> bool {
    event_type == "info" || event_type.ends_with("_action_required")
}

pub(crate) async fn set_actions(
    db: &impl sea_orm::ConnectionTrait,
    transaction_id: i32,
    actions: &[&str],
    psp_reference: Option<String>,
) -> Result<()> {
    let row = payment_transactionitem::Entity::find_by_id(transaction_id)
        .one(db)
        .await?
        .ok_or_else(|| {
            DbError::SeaOrm(sea_orm::DbErr::RecordNotFound(transaction_id.to_string()))
        })?;
    let mut am: payment_transactionitem::ActiveModel = row.into();
    am.available_actions = Set(actions.iter().map(|s| s.to_string()).collect());
    if let Some(psp) = psp_reference {
        am.psp_reference = Set(Some(psp));
    }
    am.update(db).await?;
    Ok(())
}

/// Post-action `available_actions`, mirroring the manual gateway's sets.
/// None = leave untouched (refund keeps prior actions; pending/challenge
/// states don't advertise new moves).
pub(crate) fn post_actions(action: PspAction) -> Option<&'static [&'static str]> {
    match action {
        PspAction::Authorize => Some(&["charge", "cancel"]),
        PspAction::Charge => Some(&["refund"]),
        PspAction::Refund => None,
        PspAction::Cancel => Some(&[]),
    }
}

/// Refresh an order's authorize/charge statuses from its transactions'
/// coverage, mirroring Django's evaluation (full/partial/none over
/// order total; granted refunds out of v1 scope).
pub async fn refresh_order_statuses(
    db: &impl sea_orm::ConnectionTrait,
    order_id: Option<Uuid>,
) -> Result<()> {
    let Some(oid) = order_id else { return Ok(()) };
    let txns = payment_transactionitem::Entity::find()
        .filter(payment_transactionitem::Column::OrderId.eq(oid))
        .all(db)
        .await?;
    let auth_covered: Decimal = txns
        .iter()
        .map(|t| t.authorized_value + t.charged_value)
        .sum();
    let charge_covered: Decimal = txns.iter().map(|t| t.charged_value).sum();
    let Some(order) = order_order::Entity::find_by_id(oid).one(db).await? else {
        return Ok(());
    };
    let total = order.total_gross_amount;
    let mut am: order_order::ActiveModel = order.into();
    am.authorize_status =
        Set(saleor_rustify_core::payments::coverage_status(auth_covered, total).to_string());
    am.charge_status =
        Set(saleor_rustify_core::payments::coverage_status(charge_covered, total).to_string());
    am.update(db).await?;
    Ok(())
}
