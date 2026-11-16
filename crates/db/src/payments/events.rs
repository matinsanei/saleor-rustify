//! Payment event recording, deduplication, and amount recalculation.

use chrono::Utc;
use rust_decimal::Decimal;
use sea_orm::{
    sea_query::LockType, ActiveModelTrait, ColumnTrait, DatabaseConnection, EntityTrait,
    QueryFilter, QuerySelect, Set,
};

use super::{
    common::{gateway_err, is_record_only, refresh_order_statuses},
    transaction::{view, TxnView},
};
use crate::{
    entities::{payment_transactionevent, payment_transactionitem},
    DbError, Result,
};

pub struct NewEvent {
    pub event_type: String,
    pub amount: Decimal,
    pub currency: String,
    pub psp_reference: Option<String>,
    pub message: String,
    pub idempotency_key: Option<String>,
    pub include_in_calculations: bool,
    pub related_granted_refund_id: Option<i32>,
    /// 3DS/challenge landing URL (Django's `external_url` on
    /// `*_action_required` events). None for plain money events.
    pub external_url: Option<String>,
}

/// Write a math-excluded failure event (Django's
/// `create_failed_transaction_event`): audit trail that never moves
/// buckets, so a rejected write can't fork the amounts.
pub(crate) async fn record_failure_in(
    db: &impl sea_orm::ConnectionTrait,
    transaction_id: i32,
    event_type: &str,
    amount: Decimal,
    currency: &str,
    psp_reference: Option<String>,
    cause: &str,
    idempotency_key: Option<String>,
) -> Result<()> {
    payment_transactionevent::ActiveModel {
        created_at: Set(Utc::now().into()),
        transaction_id: Set(transaction_id),
        r#type: Set(event_type.to_string()),
        amount_value: Set(amount),
        currency: Set(currency.to_string()),
        psp_reference: Set(psp_reference),
        message: Set(Some(cause.to_string())),
        idempotency_key: Set(idempotency_key),
        include_in_calculations: Set(false),
        related_granted_refund_id: Set(None),
        external_url: Set(None),
        ..Default::default()
    }
    .insert(db)
    .await?;
    Ok(())
}

/// Idempotent event report + bucket recalculation in one transaction.
/// (See the `report_event_in` core for the rule set.)
pub async fn report_event(
    db: &DatabaseConnection,
    transaction_id: i32,
    ev: &NewEvent,
) -> Result<TxnView> {
    use sea_orm::TransactionTrait;
    let txn = db.begin().await?;
    // Rejection paths (mismatch, double auth-success) still write their
    // failure audit trail first (Django saves, then raises) — commit it
    // with the error instead of rolling back.
    if let Err(e) = report_event_in(&txn, transaction_id, ev).await {
        let _ = txn.commit().await;
        return Err(e);
    }
    txn.commit().await?;
    let v = view(db, transaction_id).await?;
    refresh_order_statuses(db, v.order_id).await?;
    Ok(v)
}

/// Transactional core of [`report_event`]: same dedup + guards +
/// recalculation, no transaction management, no order-status refresh.
/// Compose this inside bigger atomic flows (paid cancel, return+refund)
/// so money, stock, and status commit or roll back together.
pub async fn report_event_in(
    txn: &impl sea_orm::ConnectionTrait,
    transaction_id: i32,
    ev: &NewEvent,
) -> Result<()> {
    if ev.amount < Decimal::ZERO {
        return Err(DbError::SeaOrm(sea_orm::DbErr::Custom(
            "event amount must be >= 0".into(),
        )));
    }
    // Serialize all writers of one transaction (Django's select_for_update
    // in the report path): concurrent callbacks can't interleave req/ok
    // pairs or double-settle.
    payment_transactionitem::Entity::find_by_id(transaction_id)
        .lock(LockType::Update)
        .one(txn)
        .await?
        .ok_or_else(|| {
            DbError::SeaOrm(sea_orm::DbErr::RecordNotFound(transaction_id.to_string()))
        })?;
    if let Some(key) = ev.idempotency_key.clone() {
        if payment_transactionevent::Entity::find()
            .filter(payment_transactionevent::Column::TransactionId.eq(transaction_id))
            .filter(payment_transactionevent::Column::IdempotencyKey.eq(key))
            .one(txn)
            .await?
            .is_some()
        {
            // Replay: no duplicate; the caller owns commit/refresh.
            return Ok(());
        }
    }
    if !is_record_only(&ev.event_type) {
        // PSP-level dedup on (transaction, psp_reference, type).
        if let Some(psp) = ev.psp_reference.clone() {
            if let Some(existing) = payment_transactionevent::Entity::find()
                .filter(payment_transactionevent::Column::TransactionId.eq(transaction_id))
                .filter(payment_transactionevent::Column::PspReference.eq(psp.clone()))
                .filter(payment_transactionevent::Column::Type.eq(ev.event_type.clone()))
                .one(txn)
                .await?
            {
                if existing.amount_value == ev.amount {
                    return Ok(());
                }
                let msg = "The transaction with provided `pspReference` and `type` already exists with different amount.";
                record_failure_in(
                    txn,
                    transaction_id,
                    &saleor_rustify_core::payments::failure_event_of(&ev.event_type)
                        .unwrap_or("info")
                        .to_string(),
                    ev.amount,
                    &ev.currency,
                    Some(psp),
                    msg,
                    ev.idempotency_key.clone().map(|k| format!("{k}-mismatch")),
                )
                .await?;
                // The failure record stays in the caller's transaction:
                // accepted callers commit it, rejecting flows roll everything
                // back together (atomicity beats the audit trail there).
                return Err(gateway_err(msg));
            }
        }
        // One authorization success per transaction, any psp.
        if ev.event_type == "authorization_success"
            && payment_transactionevent::Entity::find()
                .filter(payment_transactionevent::Column::TransactionId.eq(transaction_id))
                .filter(
                    payment_transactionevent::Column::Type.eq("authorization_success".to_string()),
                )
                .one(txn)
                .await?
                .is_some()
        {
            let msg = "Event with `AUTHORIZATION_SUCCESS` already reported for the transaction. Use `AUTHORIZATION_ADJUSTMENT` to change the authorization amount.";
            record_failure_in(
                txn,
                transaction_id,
                "authorization_failure",
                ev.amount,
                &ev.currency,
                ev.psp_reference.clone(),
                msg,
                ev.idempotency_key.clone().map(|k| format!("{k}-dup-auth")),
            )
            .await?;
            return Err(gateway_err(msg));
        }
    }
    payment_transactionevent::ActiveModel {
        created_at: Set(Utc::now().into()),
        transaction_id: Set(transaction_id),
        r#type: Set(ev.event_type.clone()),
        amount_value: Set(ev.amount),
        currency: Set(ev.currency.clone()),
        psp_reference: Set(ev.psp_reference.clone()),
        message: Set(Some(ev.message.clone())),
        idempotency_key: Set(ev.idempotency_key.clone()),
        include_in_calculations: Set(ev.include_in_calculations),
        related_granted_refund_id: Set(ev.related_granted_refund_id),
        external_url: Set(ev.external_url.clone()),
        ..Default::default()
    }
    .insert(txn)
    .await?;
    recalc_in(txn, transaction_id).await?;
    Ok(())
}

pub(crate) async fn recalc_in(db: &impl sea_orm::ConnectionTrait, transaction_id: i32) -> Result<()> {
    let events = payment_transactionevent::Entity::find()
        .filter(payment_transactionevent::Column::TransactionId.eq(transaction_id))
        .all(db)
        .await?;
    let calc: Vec<saleor_rustify_core::payments::CalcEvent> = events
        .into_iter()
        .map(|e| saleor_rustify_core::payments::CalcEvent {
            event_type: e.r#type,
            psp_reference: e.psp_reference,
            amount: e.amount_value,
            include_in_calculations: e.include_in_calculations,
            created_at: e.created_at.into(),
            id: e.id,
        })
        .collect();
    let b = saleor_rustify_core::payments::recalculate(&calc);
    let row = payment_transactionitem::Entity::find_by_id(transaction_id)
        .one(db)
        .await?
        .ok_or_else(|| {
            DbError::SeaOrm(sea_orm::DbErr::RecordNotFound(transaction_id.to_string()))
        })?;
    let mut am: payment_transactionitem::ActiveModel = row.into();
    // Django `recalculate_transaction_amounts` clamps these two floors;
    // charged/refunded/canceled are left unclamped upstream too.
    am.authorized_value = Set(b.authorized.max(Decimal::ZERO));
    am.authorize_pending_value = Set(b.authorize_pending.max(Decimal::ZERO));
    am.charged_value = Set(b.charged);
    am.charge_pending_value = Set(b.charge_pending);
    am.refunded_value = Set(b.refunded);
    am.refund_pending_value = Set(b.refund_pending);
    am.canceled_value = Set(b.canceled);
    am.cancel_pending_value = Set(b.cancel_pending);
    am.modified_at = Set(Utc::now().into());
    am.update(db).await?;
    Ok(())
}

/// PSP-level idempotency probe: has this (transaction, psp_reference, type)
/// event been recorded? Backs `transactionEventReport.alreadyProcessed`.
pub async fn has_event(
    db: &impl sea_orm::ConnectionTrait,
    transaction_id: i32,
    psp_reference: &str,
    event_type: &str,
) -> Result<bool> {
    use sea_orm::{ColumnTrait, EntityTrait, QueryFilter};
    Ok(payment_transactionevent::Entity::find()
        .filter(payment_transactionevent::Column::TransactionId.eq(transaction_id))
        .filter(payment_transactionevent::Column::PspReference.eq(psp_reference.to_string()))
        .filter(payment_transactionevent::Column::Type.eq(event_type.to_string()))
        .one(db)
        .await?
        .is_some())
}
