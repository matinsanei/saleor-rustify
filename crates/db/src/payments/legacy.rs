//! Legacy Payment model actions (paymentCapture/Refund/Void parity).

use rust_decimal::Decimal;
use sea_orm::{
    ActiveModelTrait, DatabaseConnection, EntityTrait, QuerySelect, Set, TransactionTrait,
};

use super::common::gateway_err;
use crate::{entities::payment_payment, Result};

/// Slim legacy-payment view for mutation payloads.
pub struct LegacyView {
    pub id: i32,
    pub gateway: String,
    pub is_active: bool,
    pub currency: String,
    pub total: Decimal,
    pub captured: Decimal,
    pub refunded: Decimal,
    pub charge_status: String,
}

fn legacy_view(m: &payment_payment::Model, refunded: Decimal) -> LegacyView {
    LegacyView {
        id: m.id,
        gateway: m.gateway.clone(),
        is_active: m.is_active,
        currency: m.currency.clone(),
        total: m.total,
        captured: m.captured_amount,
        refunded,
        charge_status: m.charge_status.clone(),
    }
}

/// Cumulative refunds live in `extra_data` (Django keeps them gateway-side;
/// we keep an honest local counter so repeated partial refunds can't exceed
/// what was captured).
fn refunded_so_far(m: &payment_payment::Model) -> Decimal {
    serde_json::from_str::<serde_json::Value>(&m.extra_data)
        .ok()
        .and_then(|v| v.get("refunded").cloned())
        .and_then(|v| v.as_str().unwrap_or("0").parse::<Decimal>().ok())
        .unwrap_or(Decimal::ZERO)
}

fn legacy_status(total: Decimal, captured: Decimal, refunded: Decimal, active: bool) -> String {
    if !active && captured == Decimal::ZERO {
        return "cancelled".to_string();
    }
    if refunded >= captured && captured > Decimal::ZERO {
        return "fully-refunded".to_string();
    }
    if refunded > Decimal::ZERO {
        return "partially-refunded".to_string();
    }
    if captured >= total && total > Decimal::ZERO {
        return "fully-charged".to_string();
    }
    if captured > Decimal::ZERO {
        return "partially-charged".to_string();
    }
    "not-charged".to_string()
}

/// Capture up to the uncaptured remainder (Django `paymentCapture`).
pub async fn capture_legacy_payment(
    db: &DatabaseConnection,
    payment_id: i32,
    amount: Decimal,
) -> Result<LegacyView> {
    if amount <= Decimal::ZERO {
        return Err(gateway_err("capture amount must be > 0"));
    }
    let txn = db.begin().await?;
    let Some(m) = payment_payment::Entity::find_by_id(payment_id)
        .lock(sea_orm::sea_query::LockType::Update)
        .one(&txn)
        .await?
    else {
        txn.rollback().await?;
        return Err(gateway_err("payment not found"));
    };
    if !m.is_active {
        txn.rollback().await?;
        return Err(gateway_err("payment is not active"));
    }
    if m.captured_amount + amount > m.total {
        txn.rollback().await?;
        return Err(gateway_err(
            "cannot capture more than the uncaptured remainder",
        ));
    }
    let refunded = refunded_so_far(&m);
    let mut am: payment_payment::ActiveModel = m.into();
    am.captured_amount = Set(am.captured_amount.clone().unwrap() + amount);
    let captured = am.captured_amount.clone().unwrap();
    let total = am.total.clone().unwrap();
    am.charge_status = Set(legacy_status(total, captured, refunded, true));
    am.modified_at = Set(chrono::Utc::now().into());
    let m2 = am.update(&txn).await?;
    txn.commit().await?;
    Ok(legacy_view(&m2, refunded))
}

/// Refund up to captured-minus-refunded (Django `paymentRefund`).
pub async fn refund_legacy_payment(
    db: &DatabaseConnection,
    payment_id: i32,
    amount: Decimal,
) -> Result<LegacyView> {
    if amount <= Decimal::ZERO {
        return Err(gateway_err("refund amount must be > 0"));
    }
    let txn = db.begin().await?;
    let Some(m) = payment_payment::Entity::find_by_id(payment_id)
        .lock(sea_orm::sea_query::LockType::Update)
        .one(&txn)
        .await?
    else {
        txn.rollback().await?;
        return Err(gateway_err("payment not found"));
    };
    let refunded = refunded_so_far(&m);
    if refunded + amount > m.captured_amount {
        txn.rollback().await?;
        return Err(gateway_err(
            "cannot refund more than captured-minus-refunded",
        ));
    }
    let refunded = refunded + amount;
    let mut extra: serde_json::Value =
        serde_json::from_str(&m.extra_data).unwrap_or(serde_json::Value::Null);
    if !extra.is_object() {
        extra = serde_json::json!({});
    }
    extra["refunded"] = serde_json::Value::String(refunded.to_string());
    let mut am: payment_payment::ActiveModel = m.into();
    am.extra_data = Set(extra.to_string());
    am.charge_status = Set(legacy_status(
        am.total.clone().unwrap(),
        am.captured_amount.clone().unwrap(),
        refunded,
        am.is_active.clone().unwrap(),
    ));
    am.modified_at = Set(chrono::Utc::now().into());
    let m2 = am.update(&txn).await?;
    txn.commit().await?;
    Ok(legacy_view(&m2, refunded))
}

/// Void a pre-auth (Django `paymentVoid`: only before anything captured).
pub async fn void_legacy_payment(db: &DatabaseConnection, payment_id: i32) -> Result<LegacyView> {
    let txn = db.begin().await?;
    let Some(m) = payment_payment::Entity::find_by_id(payment_id)
        .lock(sea_orm::sea_query::LockType::Update)
        .one(&txn)
        .await?
    else {
        txn.rollback().await?;
        return Err(gateway_err("payment not found"));
    };
    if m.captured_amount > Decimal::ZERO {
        txn.rollback().await?;
        return Err(gateway_err(
            "cannot void a captured payment; refund instead",
        ));
    }
    if !m.is_active {
        txn.rollback().await?;
        return Err(gateway_err("payment is not active"));
    }
    let refunded = refunded_so_far(&m);
    let mut am: payment_payment::ActiveModel = m.into();
    am.is_active = Set(false);
    am.charge_status = Set("cancelled".to_string());
    am.modified_at = Set(chrono::Utc::now().into());
    let m2 = am.update(&txn).await?;
    txn.commit().await?;
    Ok(legacy_view(&m2, refunded))
}
