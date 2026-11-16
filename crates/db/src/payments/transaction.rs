//! Payment transaction item lifecycle, views, scalars, and session initialization.

use chrono::Utc;
use rust_decimal::Decimal;
use saleor_rustify_core::psp::PspAction;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, QuerySelect, Set,
};
use serde_json::json;
use uuid::Uuid;

use super::{
    common::{gateway_err, merge_json},
    events::{report_event, NewEvent},
};
use crate::{
    entities::{payment_transactionevent, payment_transactionitem},
    DbError, Result,
};

pub struct NewTransaction {
    pub checkout_id: Option<Uuid>,
    pub order_id: Option<Uuid>,
    pub currency: String,
    pub name: String,
    pub app_identifier: Option<String>,
    pub idempotency_key: Option<String>,
    pub available_actions: Vec<String>,
}

pub struct TxnView {
    pub id: i32,
    pub token: Uuid,
    pub currency: String,
    pub order_id: Option<Uuid>,
    pub authorized: Decimal,
    pub charged: Decimal,
    pub refunded: Decimal,
    pub canceled: Decimal,
    pub authorize_pending: Decimal,
    pub charge_pending: Decimal,
    pub refund_pending: Decimal,
    pub cancel_pending: Decimal,
    pub available_actions: Vec<String>,
    pub psp_reference: Option<String>,
}

impl std::fmt::Debug for TxnView {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TxnView")
            .field("id", &self.id)
            .field("authorized", &self.authorized)
            .field("charged", &self.charged)
            .field("refunded", &self.refunded)
            .field("canceled", &self.canceled)
            .field("pending", &self.pending_total())
            .finish()
    }
}

impl TxnView {
    fn pending_total(&self) -> Decimal {
        self.authorize_pending + self.charge_pending + self.refund_pending + self.cancel_pending
    }
}

/// Idempotent create: same (app_identifier, idempotency_key) returns the
/// existing row instead of duplicating (Django constraint honored).
///
/// R3 guard (stricter than Django): one checkout can't open a second
/// transaction while another one still has money in flight (any pending
/// bucket > 0). The double-Pay-button then fails fast with
/// `ALREADY_IN_PROGRESS` instead of double-charging; retry after failure
/// or settle is unaffected (failed/settled transactions hold no pending).
pub async fn create_transaction(db: &DatabaseConnection, new: &NewTransaction) -> Result<TxnView> {
    use sea_orm::TransactionTrait;
    let txn = db.begin().await?;
    if let (Some(app), Some(key)) = (new.app_identifier.clone(), new.idempotency_key.clone()) {
        if let Some(existing) = payment_transactionitem::Entity::find()
            .filter(payment_transactionitem::Column::AppIdentifier.eq(app))
            .filter(payment_transactionitem::Column::IdempotencyKey.eq(key))
            .one(&txn)
            .await?
        {
            let v = view(&txn, existing.id).await?;
            txn.commit().await?;
            return Ok(v);
        }
    }
    if let Some(checkout) = new.checkout_id {
        let open = payment_transactionitem::Entity::find()
            .filter(payment_transactionitem::Column::CheckoutId.eq(checkout))
            .all(&txn)
            .await?;
        let inflight = open.iter().any(|t| {
            t.authorize_pending_value
                + t.charge_pending_value
                + t.refund_pending_value
                + t.cancel_pending_value
                > Decimal::ZERO
        });
        if inflight {
            return Err(gateway_err(
                "checkout has a transaction with money in flight; wait for its callback (ALREADY_IN_PROGRESS)",
            ));
        }
    }
    let t = Utc::now();
    let row = payment_transactionitem::ActiveModel {
        token: Set(Uuid::new_v4()),
        created_at: Set(t.into()),
        modified_at: Set(t.into()),
        currency: Set(new.currency.clone()),
        name: Set(Some(new.name.clone())),
        message: Set(Some(String::new())),
        checkout_id: Set(new.checkout_id),
        order_id: Set(new.order_id),
        app_identifier: Set(new.app_identifier.clone()),
        idempotency_key: Set(new.idempotency_key.clone()),
        available_actions: Set(new.available_actions.clone()),
        charged_value: Set(Decimal::ZERO),
        authorized_value: Set(Decimal::ZERO),
        refunded_value: Set(Decimal::ZERO),
        canceled_value: Set(Decimal::ZERO),
        refund_pending_value: Set(Decimal::ZERO),
        charge_pending_value: Set(Decimal::ZERO),
        authorize_pending_value: Set(Decimal::ZERO),
        cancel_pending_value: Set(Decimal::ZERO),
        last_refund_success: Set(true),
        use_old_id: Set(false),
        metadata: Set(json!({})),
        private_metadata: Set(json!({})),
        ..Default::default()
    }
    .insert(&txn)
    .await?;
    let id = row.id;
    txn.commit().await?;
    view(db, id).await
}

pub async fn view(db: &impl sea_orm::ConnectionTrait, transaction_id: i32) -> Result<TxnView> {
    let row = payment_transactionitem::Entity::find_by_id(transaction_id)
        .one(db)
        .await?
        .ok_or_else(|| {
            DbError::SeaOrm(sea_orm::DbErr::RecordNotFound(transaction_id.to_string()))
        })?;
    Ok(TxnView {
        id: row.id,
        token: row.token,
        currency: row.currency,
        order_id: row.order_id,
        authorized: row.authorized_value,
        charged: row.charged_value,
        refunded: row.refunded_value,
        canceled: row.canceled_value,
        authorize_pending: row.authorize_pending_value,
        charge_pending: row.charge_pending_value,
        refund_pending: row.refund_pending_value,
        cancel_pending: row.cancel_pending_value,
        available_actions: row.available_actions,
        psp_reference: row.psp_reference,
    })
}

/// Django `transactionUpdate` money path (`create_manual_adjustment_events`
/// parity): increases land as SUCCESS delta events, authorization moves
/// absolutely via AUTHORIZATION_ADJUSTMENT (cutoff semantics in recalc).
/// Decreases are rejected — money moves down only through the refund/void
/// flows, exactly like Django's validation.
/// All amounts must match the item currency (INCORRECT_CURRENCY otherwise).
#[derive(Debug, Default)]
pub struct AmountTargets {
    pub authorized: Option<Decimal>,
    pub charged: Option<Decimal>,
    pub refunded: Option<Decimal>,
    pub canceled: Option<Decimal>,
}

pub async fn apply_amount_targets(
    db: &DatabaseConnection,
    transaction_id: i32,
    targets: &AmountTargets,
    currency: &str,
    idempotency_key: &str,
) -> Result<TxnView> {
    let cur = view(db, transaction_id).await?;
    if cur.currency != currency {
        return Err(gateway_err("incorrect currency"));
    }
    let tag = |s: &str| format!("{idempotency_key}-{s}");
    if let Some(t) = targets.authorized {
        if t != cur.authorized {
            if t < Decimal::ZERO {
                return Err(gateway_err("authorized amount must be >= 0"));
            }
            // First authorization is a SUCCESS; later moves are absolute
            // ADJUSTMENTs (Django switches on prior SUCCESS existence).
            let has_success: bool = payment_transactionevent::Entity::find()
                .filter(payment_transactionevent::Column::TransactionId.eq(transaction_id))
                .filter(
                    payment_transactionevent::Column::Type.eq("authorization_success".to_string()),
                )
                .one(db)
                .await?
                .is_some();
            let (ty, amt) = if has_success {
                ("authorization_adjustment", t)
            } else {
                ("authorization_success", t)
            };
            report_event(
                db,
                transaction_id,
                &NewEvent {
                    event_type: ty.into(),
                    amount: amt,
                    currency: cur.currency.clone(),
                    psp_reference: None,
                    message: "manual adjustment".into(),
                    idempotency_key: Some(tag("auth")),
                    include_in_calculations: true,
                    related_granted_refund_id: None,
                    external_url: None,
                },
            )
            .await?;
        }
    }
    // Additive families: deltas as SUCCESS events; shrinkage rejected.
    for (family, target, current) in [
        (
            "charge",
            targets.charged,
            view(db, transaction_id).await?.charged,
        ),
        (
            "refund",
            targets.refunded,
            view(db, transaction_id).await?.refunded,
        ),
        (
            "cancel",
            targets.canceled,
            view(db, transaction_id).await?.canceled,
        ),
    ] {
        let Some(t) = target else { continue };
        if t < Decimal::ZERO {
            return Err(gateway_err(format!("{family} amount must be >= 0")));
        }
        if t < current {
            return Err(gateway_err(format!(
                "{family} cannot be reduced via update; use the refund/void flows"
            )));
        }
        if t > current {
            report_event(
                db,
                transaction_id,
                &NewEvent {
                    event_type: format!("{family}_success"),
                    amount: t - current,
                    currency: cur.currency.clone(),
                    psp_reference: None,
                    message: "manual adjustment".into(),
                    idempotency_key: Some(tag(family)),
                    include_in_calculations: true,
                    related_granted_refund_id: None,
                    external_url: None,
                },
            )
            .await?;
        }
    }
    view(db, transaction_id).await
}

/// Scalar patch for `transactionUpdate` (Django `construct_instance` subset
/// that is safe without app context): name/message/pspReference (globally
/// unique, like Django's UNIQUE check), available actions (deduped),
/// metadata merge.
#[derive(Debug, Default)]
pub struct ItemPatch {
    pub name: Option<String>,
    pub message: Option<String>,
    pub psp_reference: Option<String>,
    pub available_actions: Option<Vec<String>>,
    pub metadata: Option<serde_json::Value>,
    pub private_metadata: Option<serde_json::Value>,
}

pub async fn update_transaction_scalars(
    db: &impl sea_orm::ConnectionTrait,
    transaction_id: i32,
    patch: &ItemPatch,
) -> Result<()> {
    if let Some(r) = patch.psp_reference.as_ref() {
        let clash = payment_transactionitem::Entity::find()
            .filter(payment_transactionitem::Column::PspReference.eq(r.clone()))
            .filter(payment_transactionitem::Column::Id.ne(transaction_id))
            .one(db)
            .await?
            .is_some();
        if clash {
            return Err(gateway_err(
                "transaction with provided pspReference already exists",
            ));
        }
    }
    let Some(m) = payment_transactionitem::Entity::find_by_id(transaction_id)
        .one(db)
        .await?
    else {
        return Err(DbError::SeaOrm(sea_orm::DbErr::RecordNotFound(
            transaction_id.to_string(),
        )));
    };
    let cur_md = serde_json::to_value(&m.metadata).unwrap_or(serde_json::Value::Null);
    let cur_pmd = serde_json::to_value(&m.private_metadata).unwrap_or(serde_json::Value::Null);
    let mut am: payment_transactionitem::ActiveModel = m.into();
    if let Some(v) = patch.name.as_ref() {
        am.name = Set(Some(v.clone()));
    }
    if let Some(v) = patch.message.as_ref() {
        am.message = Set(Some(v.clone()));
    }
    if patch.psp_reference.is_some() {
        am.psp_reference = Set(patch.psp_reference.clone());
    }
    if let Some(v) = patch.available_actions.as_ref() {
        let mut ded: Vec<String> = v.clone();
        ded.sort();
        ded.dedup();
        am.available_actions = Set(ded);
    }
    if let Some(u) = patch.metadata.as_ref() {
        am.metadata = Set(merge_json(&cur_md, u));
    }
    if let Some(u) = patch.private_metadata.as_ref() {
        am.private_metadata = Set(merge_json(&cur_pmd, u));
    }
    am.update(db).await?;
    Ok(())
}

/// Initialize a transaction session (Django `transactionInitialize`):
/// creates the item on a checkout or order plus a *_REQUEST event, so the
/// ledger starts honest (request events never move buckets).
pub struct InitSpec {
    pub checkout_id: Option<Uuid>,
    pub order_id: Option<Uuid>,
    pub currency: String,
    pub name: String,
    pub app_identifier: Option<String>,
    pub idempotency_key: Option<String>,
    pub available_actions: Vec<String>,
    /// AUTHORIZATION or CHARGE flow (drives the request event family).
    pub charge_flow: bool,
}

pub async fn initialize_transaction(
    db: &DatabaseConnection,
    spec: &InitSpec,
    amount: Decimal,
) -> Result<TxnView> {
    let t = create_transaction(
        db,
        &NewTransaction {
            checkout_id: spec.checkout_id,
            order_id: spec.order_id,
            currency: spec.currency.clone(),
            name: spec.name.clone(),
            app_identifier: spec.app_identifier.clone(),
            idempotency_key: spec.idempotency_key.clone(),
            available_actions: spec.available_actions.clone(),
        },
    )
    .await?;
    let ty = if spec.charge_flow {
        "charge_request"
    } else {
        "authorization_request"
    };
    report_event(
        db,
        t.id,
        &NewEvent {
            event_type: ty.into(),
            amount,
            currency: spec.currency.clone(),
            psp_reference: None,
            message: "initialize".into(),
            idempotency_key: spec.idempotency_key.clone().map(|k| format!("{k}-req")),
            include_in_calculations: false,
            related_granted_refund_id: None,
            external_url: None,
        },
    )
    .await
}

/// Outstanding amount + next action for `transactionProcess`: the linked
/// checkout/order total minus what is already charged. Nothing authorized
/// yet → AUTHORIZE the outstanding; authorized remainder → CHARGE it.
pub async fn outstanding(
    db: &impl sea_orm::ConnectionTrait,
    transaction_id: i32,
) -> Result<(Decimal, PspAction, String)> {
    let item = payment_transactionitem::Entity::find_by_id(transaction_id)
        .one(db)
        .await?
        .ok_or_else(|| gateway_err("transaction not found"))?;
    let total: Option<Decimal> = if let Some(tok) = item.checkout_id {
        crate::entities::checkout_checkout::Entity::find_by_id(tok)
            .select_only()
            .column(crate::entities::checkout_checkout::Column::TotalGrossAmount)
            .into_tuple::<Decimal>()
            .one(db)
            .await?
    } else if let Some(oid) = item.order_id {
        crate::entities::order_order::Entity::find_by_id(oid)
            .select_only()
            .column(crate::entities::order_order::Column::TotalGrossAmount)
            .into_tuple::<Decimal>()
            .one(db)
            .await?
    } else {
        None
    };
    let Some(total) = total else {
        return Err(gateway_err(
            "transaction is not linked to a checkout or order",
        ));
    };
    let rest = (total - item.charged_value).max(Decimal::ZERO);
    if rest <= Decimal::ZERO {
        return Err(gateway_err("transaction is already fully processed"));
    }
    let next = if item.authorized_value <= Decimal::ZERO {
        PspAction::Authorize
    } else {
        PspAction::Charge
    };
    Ok((rest, next, item.currency.clone()))
}
