//! Promotion and legacy sale lifecycle operations.

use chrono::Utc;
use rust_decimal::Decimal;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, ConnectionTrait, EntityTrait, QueryFilter, QuerySelect,
    Set, TransactionTrait,
};
use serde_json::{json, Value};
use uuid::Uuid;

use super::common::{catalogue_predicate_json, fail, predicate_ids};
use super::rule::{delete_rule_in, insert_rule, NewRule};
use crate::{
    entities::{discount_promotion, discount_promotionrule, discount_promotionrule_channels},
    DbError, Result,
};

/// Create a promotion with its rules (Django `promotionCreate`).
#[allow(clippy::too_many_arguments)]
pub async fn create_promotion(
    db: &sea_orm::DatabaseConnection,
    name: &str,
    promo_type: &str,
    description: Value,
    start: Option<chrono::DateTime<Utc>>,
    end: Option<chrono::DateTime<Utc>>,
    rules: Vec<NewRule>,
    external_reference: Option<String>,
) -> Result<Uuid> {
    if name.trim().is_empty() {
        return Err(fail("name is required"));
    }
    if let (Some(s), Some(e)) = (start, end) {
        if e < s {
            return Err(fail("end date cannot precede start date"));
        }
    }
    let txn = db.begin().await?;
    let id = Uuid::new_v4();
    let t = Utc::now();
    discount_promotion::ActiveModel {
        id: Set(id),
        name: Set(name.trim().to_string()),
        description: Set(Some(description)),
        start_date: Set(start.map(|d| d.into()).unwrap_or_else(|| t.into())),
        end_date: Set(end.map(|d| d.into())),
        created_at: Set(t.into()),
        updated_at: Set(t.into()),
        r#type: Set(promo_type.to_string()),
        external_reference: Set(external_reference),
        ..Default::default()
    }
    .insert(&txn)
    .await
    .map_err(DbError::SeaOrm)?;
    for r in &rules {
        insert_rule(&txn, id, r).await?;
    }
    txn.commit().await?;
    Ok(id)
}

/// Update promotion header fields (Django `promotionUpdate`).
pub async fn update_promotion(
    db: &sea_orm::DatabaseConnection,
    id: Uuid,
    name: Option<String>,
    description: Option<Value>,
    start: Option<chrono::DateTime<Utc>>,
    end: Option<Option<chrono::DateTime<Utc>>>,
    external_reference: Option<Option<String>>,
) -> Result<()> {
    let txn = db.begin().await?;
    let p = discount_promotion::Entity::find_by_id(id)
        .one(&txn)
        .await?
        .ok_or_else(|| fail(format!("promotion {id} not found")))?;
    let new_start: chrono::DateTime<Utc> = start.unwrap_or_else(|| p.start_date.with_timezone(&Utc));
    let new_end: Option<chrono::DateTime<Utc>> = match end {
        Some(e) => e,
        None => p.end_date.map(|d| d.with_timezone(&Utc)),
    };
    if let Some(e) = new_end {
        if e < new_start {
            return Err(fail("end date cannot precede start date"));
        }
    }
    let mut am: discount_promotion::ActiveModel = p.into();
    if let Some(n) = name {
        if n.trim().is_empty() {
            return Err(fail("name cannot be empty"));
        }
        am.name = Set(n.trim().to_string());
    }
    if let Some(d) = description {
        am.description = Set(Some(d));
    }
    if let Some(s) = start {
        am.start_date = Set(s.into());
    }
    if let Some(e) = end {
        am.end_date = Set(e.map(|d| d.into()));
    }
    if let Some(ext) = external_reference {
        am.external_reference = Set(ext);
    }
    am.updated_at = Set(Utc::now().into());
    am.update(&txn).await?;
    // Date/type edits change rule activity → re-scan links.
    crate::promo_recalc::mark_promotion_rules_dirty(&txn, id).await?;
    txn.commit().await?;
    Ok(())
}

/// Delete a promotion with rules + links (Django `promotionDelete`).
pub async fn delete_promotion(db: &sea_orm::DatabaseConnection, id: Uuid) -> Result<()> {
    let txn = db.begin().await?;
    if discount_promotion::Entity::find_by_id(id).one(&txn).await?.is_none() {
        return Err(fail(format!("promotion {id} not found")));
    }
    let rules: Vec<Uuid> = discount_promotionrule::Entity::find()
        .select_only()
        .column(discount_promotionrule::Column::Id)
        .filter(discount_promotionrule::Column::PromotionId.eq(id))
        .into_tuple()
        .all(&txn)
        .await?;
    // Mark BEFORE the M2M rows vanish below (product set is M2M-sourced).
    crate::promo_recalc::mark_promotion_products_dirty(&txn, id).await?;
    for r in rules {
        delete_rule_in(&txn, r).await?;
    }
    if let Some(p) = discount_promotion::Entity::find_by_id(id).one(&txn).await? {
        let am: discount_promotion::ActiveModel = p.into();
        am.delete(&txn).await?;
    }
    txn.commit().await?;
    Ok(())
}

/// Bulk promotion delete (Django `promotionBulkDelete`): survivors commit.
pub async fn bulk_delete_promotions(db: &sea_orm::DatabaseConnection, ids: &[Uuid]) -> Result<i32> {
    let mut n = 0;
    for id in ids {
        if delete_promotion(db, *id).await.is_ok() {
            n += 1;
        }
    }
    Ok(n)
}

/// Legacy-sale bridge: a `sale*` call becomes one promotion + one rule
/// (Saleor ≥3.9 stores legacy sales as promotions; the `Sale` node resolves
/// from the promotion row, tagged `legacy_sale` so the sales list only
/// shows legacy-origin rows like Django's `Sale` manager).
#[allow(clippy::too_many_arguments)]
pub async fn create_sale_as_promotion(
    db: &sea_orm::DatabaseConnection,
    name: Option<String>,
    discount_type: &str,
    value: Decimal,
    products: Vec<i32>,
    variants: Vec<i32>,
    categories: Vec<i32>,
    collections: Vec<i32>,
    start: Option<chrono::DateTime<Utc>>,
    channel_ids: Vec<i32>,
) -> Result<Uuid> {
    let pred = catalogue_predicate_json(&products, &variants, &categories, &collections);
    let vt = if discount_type.eq_ignore_ascii_case("percentage") { "percentage" } else { "fixed" };
    let pid = create_promotion(
        db,
        &name.unwrap_or_else(|| "Sale".to_string()),
        "catalogue",
        json!({}),
        start,
        None,
        vec![NewRule {
            name: None,
            description: json!({}),
            catalogue_predicate: pred,
            order_predicate: json!({}),
            reward_value_type: Some(vt.to_string()),
            reward_value: Some(value),
            reward_type: Some("subtotal_discount".to_string()),
            channel_ids,
            gift_variant_ids: vec![],
        }],
        None,
    )
    .await?;
    // Legacy-origin tag for the sales list.
    if let Some(p) = discount_promotion::Entity::find_by_id(pid).one(db).await? {
        let mut am: discount_promotion::ActiveModel = p.into();
        am.metadata = Set(json!({"legacy_sale": true}));
        am.update(db).await?;
    }
    Ok(pid)
}

/// First rule id of a promotion (legacy sales own exactly one).
pub async fn sale_rule_id(db: &impl ConnectionTrait, promotion_id: Uuid) -> Result<Uuid> {
    let id: Option<Uuid> = discount_promotionrule::Entity::find()
        .select_only()
        .column(discount_promotionrule::Column::Id)
        .filter(discount_promotionrule::Column::PromotionId.eq(promotion_id))
        .into_tuple()
        .one(db)
        .await?
        .unwrap_or(None);
    id.ok_or_else(|| fail("sale has no rule"))
}

/// Merge catalogue rows into/out of a sale's rule predicate (Django
/// `saleCataloguesAdd/Remove`).
#[allow(clippy::too_many_arguments)]
pub async fn sale_catalogues(
    db: &sea_orm::DatabaseConnection,
    promotion_id: Uuid,
    add: bool,
    products: &[i32],
    variants: &[i32],
    categories: &[i32],
    collections: &[i32],
) -> Result<()> {
    let txn = db.begin().await?;
    let rid = sale_rule_id(&txn, promotion_id).await?;
    let rule = discount_promotionrule::Entity::find_by_id(rid)
        .one(&txn)
        .await?
        .ok_or_else(|| fail("sale rule not found"))?;
    let (mut p, mut v, mut c, mut co) = predicate_ids(&rule.catalogue_predicate);
    let merge = |cur: &mut Vec<i32>, delta: &[i32]| {
        if add {
            cur.extend(delta.iter().copied());
            cur.sort_unstable();
            cur.dedup();
        } else {
            cur.retain(|x| !delta.contains(x));
        }
    };
    merge(&mut p, products);
    merge(&mut v, variants);
    merge(&mut c, categories);
    merge(&mut co, collections);
    let mut am: discount_promotionrule::ActiveModel = rule.into();
    am.catalogue_predicate = Set(catalogue_predicate_json(&p, &v, &c, &co));
    am.update(&txn).await?;
    txn.commit().await?;
    Ok(())
}

/// Sale channel listings (Django `saleChannelListingUpdate`): links are
/// authoritative; the reward follows iff exactly one distinct value is
/// given (the rule holds a single shared reward — documented boundary).
pub async fn sale_channel_listing(
    db: &sea_orm::DatabaseConnection,
    promotion_id: Uuid,
    add: &[(i32, Decimal)],
    remove: &[i32],
) -> Result<()> {
    let txn = db.begin().await?;
    let rid = sale_rule_id(&txn, promotion_id).await?;
    for (ch, _) in add {
        let exists = discount_promotionrule_channels::Entity::find()
            .filter(discount_promotionrule_channels::Column::PromotionruleId.eq(rid))
            .filter(discount_promotionrule_channels::Column::ChannelId.eq(*ch))
            .one(&txn)
            .await?
            .is_some();
        if !exists {
            discount_promotionrule_channels::ActiveModel {
                promotionrule_id: Set(rid),
                channel_id: Set(*ch),
                ..Default::default()
            }
            .insert(&txn)
            .await?;
        }
    }
    if !remove.is_empty() {
        discount_promotionrule_channels::Entity::delete_many()
            .filter(discount_promotionrule_channels::Column::PromotionruleId.eq(rid))
            .filter(discount_promotionrule_channels::Column::ChannelId.is_in(remove.to_vec()))
            .exec(&txn)
            .await?;
    }
    let mut distinct: Vec<Decimal> = add.iter().map(|(_, v)| *v).collect();
    distinct.sort();
    distinct.dedup();
    if let [only] = distinct.as_slice() {
        if let Some(rule) = discount_promotionrule::Entity::find_by_id(rid).one(&txn).await? {
            let mut am: discount_promotionrule::ActiveModel = rule.into();
            am.reward_value = Set(Some(*only));
            am.update(&txn).await?;
        }
    }
    txn.commit().await?;
    Ok(())
}
