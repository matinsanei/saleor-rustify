//! Promotion rule CRUD operations.

use rust_decimal::Decimal;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, ConnectionTrait, EntityTrait, QueryFilter, Set,
    TransactionTrait,
};
use serde_json::Value;
use uuid::Uuid;

use super::common::fail;
use crate::{
    entities::{
        discount_promotion, discount_promotionrule, discount_promotionrule_channels,
        discount_promotionrule_gifts, discount_promotionrule_variants,
    },
    DbError, Result,
};

#[derive(Default, Clone)]
pub struct NewRule {
    pub name: Option<String>,
    pub description: Value,
    pub catalogue_predicate: Value,
    pub order_predicate: Value,
    pub reward_value_type: Option<String>,
    pub reward_value: Option<Decimal>,
    pub reward_type: Option<String>,
    pub channel_ids: Vec<i32>,
    pub gift_variant_ids: Vec<i32>,
}

pub(crate) async fn insert_rule(
    txn: &impl ConnectionTrait,
    promotion_id: Uuid,
    r: &NewRule,
) -> Result<Uuid> {
    if let Some(v) = r.reward_value {
        if v <= Decimal::ZERO {
            return Err(fail("reward value must be positive"));
        }
    }
    let id = Uuid::new_v4();
    discount_promotionrule::ActiveModel {
        id: Set(id),
        name: Set(r.name.clone()),
        description: Set(Some(r.description.clone())),
        catalogue_predicate: Set(r.catalogue_predicate.clone()),
        order_predicate: Set(r.order_predicate.clone()),
        reward_value_type: Set(r.reward_value_type.clone()),
        reward_value: Set(r.reward_value),
        promotion_id: Set(promotion_id),
        reward_type: Set(r.reward_type.clone()),
        // New rules must be link-scanned by the beat pass (Django's
        // `post_save` marks them dirty the same way).
        variants_dirty: Set(Some(true)),
        ..Default::default()
    }
    .insert(txn)
    .await
    .map_err(DbError::SeaOrm)?;
    for ch in &r.channel_ids {
        discount_promotionrule_channels::ActiveModel {
            promotionrule_id: Set(id),
            channel_id: Set(*ch),
            ..Default::default()
        }
        .insert(txn)
        .await
        .map_err(DbError::SeaOrm)?;
    }
    for gv in &r.gift_variant_ids {
        discount_promotionrule_gifts::ActiveModel {
            promotionrule_id: Set(id),
            productvariant_id: Set(*gv),
            ..Default::default()
        }
        .insert(txn)
        .await
        .map_err(DbError::SeaOrm)?;
    }
    Ok(id)
}

pub(crate) async fn delete_rule_in(txn: &impl ConnectionTrait, id: Uuid) -> Result<()> {
    // Products leaving the rule keep stale promo prices unless dirtied now
    // (their M2M rows disappear below).
    crate::promo_recalc::mark_rule_products_dirty(txn, id).await?;
    discount_promotionrule_channels::Entity::delete_many()
        .filter(discount_promotionrule_channels::Column::PromotionruleId.eq(id))
        .exec(txn)
        .await?;
    discount_promotionrule_gifts::Entity::delete_many()
        .filter(discount_promotionrule_gifts::Column::PromotionruleId.eq(id))
        .exec(txn)
        .await?;
    // Listing↔rule denormalization rows (no DB cascade; Django's collector
    // removes these with the rule).
    crate::entities::product_variantchannellistingpromotionrule::Entity::delete_many()
        .filter(
            crate::entities::product_variantchannellistingpromotionrule::Column::PromotionRuleId
                .eq(id),
        )
        .exec(txn)
        .await?;
    discount_promotionrule_variants::Entity::delete_many()
        .filter(discount_promotionrule_variants::Column::PromotionruleId.eq(id))
        .exec(txn)
        .await?;
    if let Some(r) = discount_promotionrule::Entity::find_by_id(id).one(txn).await? {
        let am: discount_promotionrule::ActiveModel = r.into();
        am.delete(txn).await?;
    }
    Ok(())
}

/// Create one rule on a promotion (Django `promotionRuleCreate`).
pub async fn create_rule(
    db: &sea_orm::DatabaseConnection,
    promotion_id: Uuid,
    rule: &NewRule,
) -> Result<Uuid> {
    if discount_promotion::Entity::find_by_id(promotion_id).one(db).await?.is_none() {
        return Err(fail(format!("promotion {promotion_id} not found")));
    }
    let txn = db.begin().await?;
    let id = insert_rule(&txn, promotion_id, rule).await?;
    txn.commit().await?;
    Ok(id)
}

#[derive(Default)]
pub struct UpdateRule {
    pub name: Option<String>,
    pub description: Option<Value>,
    pub catalogue_predicate: Option<Value>,
    pub order_predicate: Option<Value>,
    pub reward_value_type: Option<Option<String>>,
    pub reward_value: Option<Option<Decimal>>,
    pub reward_type: Option<Option<String>>,
    pub add_channels: Vec<i32>,
    pub remove_channels: Vec<i32>,
    pub add_gifts: Vec<i32>,
    pub remove_gifts: Vec<i32>,
}

/// Update a rule (Django `promotionRuleUpdate`): header + channel/gift links.
pub async fn update_rule(
    db: &sea_orm::DatabaseConnection,
    id: Uuid,
    upd: &UpdateRule,
) -> Result<()> {
    let txn = db.begin().await?;
    let r = discount_promotionrule::Entity::find_by_id(id)
        .one(&txn)
        .await?
        .ok_or_else(|| fail(format!("promotion rule {id} not found")))?;
    let mut am: discount_promotionrule::ActiveModel = r.into();
    if let Some(n) = upd.name.clone() {
        am.name = Set(Some(n));
    }
    if let Some(d) = upd.description.clone() {
        am.description = Set(Some(d));
    }
    if let Some(p) = upd.catalogue_predicate.clone() {
        am.catalogue_predicate = Set(p);
    }
    if let Some(p) = upd.order_predicate.clone() {
        am.order_predicate = Set(p);
    }
    if let Some(v) = upd.reward_value_type.clone() {
        am.reward_value_type = Set(v);
    }
    if let Some(v) = upd.reward_value {
        if let Some(x) = v {
            if x <= Decimal::ZERO {
                return Err(fail("reward value must be positive"));
            }
        }
        am.reward_value = Set(v);
    }
    if let Some(v) = upd.reward_type.clone() {
        am.reward_type = Set(v);
    }
    // Any rule edit invalidates its variant links (Django `post_save`).
    am.variants_dirty = Set(Some(true));
    am.update(&txn).await?;
    for ch in &upd.add_channels {
        let exists = discount_promotionrule_channels::Entity::find()
            .filter(discount_promotionrule_channels::Column::PromotionruleId.eq(id))
            .filter(discount_promotionrule_channels::Column::ChannelId.eq(*ch))
            .one(&txn)
            .await?
            .is_some();
        if !exists {
            discount_promotionrule_channels::ActiveModel {
                promotionrule_id: Set(id),
                channel_id: Set(*ch),
                ..Default::default()
            }
            .insert(&txn)
            .await?;
        }
    }
    if !upd.remove_channels.is_empty() {
        discount_promotionrule_channels::Entity::delete_many()
            .filter(discount_promotionrule_channels::Column::PromotionruleId.eq(id))
            .filter(discount_promotionrule_channels::Column::ChannelId.is_in(upd.remove_channels.clone()))
            .exec(&txn)
            .await?;
    }
    for gv in &upd.add_gifts {
        let exists = discount_promotionrule_gifts::Entity::find()
            .filter(discount_promotionrule_gifts::Column::PromotionruleId.eq(id))
            .filter(discount_promotionrule_gifts::Column::ProductvariantId.eq(*gv))
            .one(&txn)
            .await?
            .is_some();
        if !exists {
            discount_promotionrule_gifts::ActiveModel {
                promotionrule_id: Set(id),
                productvariant_id: Set(*gv),
                ..Default::default()
            }
            .insert(&txn)
            .await?;
        }
    }
    if !upd.remove_gifts.is_empty() {
        discount_promotionrule_gifts::Entity::delete_many()
            .filter(discount_promotionrule_gifts::Column::PromotionruleId.eq(id))
            .filter(discount_promotionrule_gifts::Column::ProductvariantId.is_in(upd.remove_gifts.clone()))
            .exec(&txn)
            .await?;
    }
    txn.commit().await?;
    Ok(())
}

/// Delete one rule (Django `promotionRuleDelete`).
pub async fn delete_rule(db: &sea_orm::DatabaseConnection, id: Uuid) -> Result<()> {
    let txn = db.begin().await?;
    if discount_promotionrule::Entity::find_by_id(id).one(&txn).await?.is_none() {
        return Err(fail(format!("promotion rule {id} not found")));
    }
    delete_rule_in(&txn, id).await?;
    txn.commit().await?;
    Ok(())
}
