//! Product variant, stock, and channel listing writes.

use rust_decimal::Decimal;
use sea_orm::{
    ActiveModelTrait, ConnectionTrait, DatabaseConnection, EntityTrait, Set, Statement,
    TransactionTrait,
};
use uuid::Uuid;

use super::common::{exec, now};
use crate::{DbError, Result};

pub async fn delete_variants_tx(db: &impl ConnectionTrait, vids: &[i32]) -> Result<()> {
    if vids.is_empty() {
        return Ok(());
    }
    let params: Vec<sea_orm::Value> = vids.iter().map(|v| (*v).into()).collect();
    let list = (1..=vids.len()).map(|i| format!("${i}")).collect::<Vec<_>>().join(", ");
    // Order history survives, detached (Django SET_NULL).
    exec(db, &format!("UPDATE order_orderline SET variant_id = NULL WHERE variant_id IN ({list})"), params.clone()).await?;
    for (table, col) in [
        ("checkout_checkoutline", "variant_id"),
        ("product_productvariantchannellisting", "variant_id"),
        ("warehouse_stock", "product_variant_id"),
        ("product_variantmedia", "variant_id"),
        ("product_productvarianttranslation", "product_variant_id"),
        ("discount_promotionrule_gifts", "productvariant_id"),
        ("discount_promotionrule_variants", "productvariant_id"),
        ("attribute_assignedvariantattributevalue", "variant_id"),
        ("attribute_assignedvariantattribute", "variant_id"),
    ] {
        exec(db, &format!("DELETE FROM {table} WHERE {col} IN ({list})"), params.clone()).await?;
    }
    exec(db, &format!("DELETE FROM product_productvariant WHERE id IN ({list})"), params).await?;
    Ok(())
}

pub async fn create_variant(
    db: &DatabaseConnection,
    product_id: i32,
    sku: Option<String>,
    name: Option<String>,
    track_inventory: bool,
    quantity_limit: Option<i32>,
    external_reference: Option<String>,
) -> Result<i32> {
    if let Some(s) = sku.as_deref() {
        if !s.is_empty() {
            let st = Statement::from_sql_and_values(
                sea_orm::DatabaseBackend::Postgres,
                "SELECT 1 FROM product_productvariant WHERE sku = $1 LIMIT 1",
                [s.to_string().into()],
            );
            if db.query_one(st).await.map_err(DbError::SeaOrm)?.is_some() {
                return Err(DbError::Catalog("sku already exists".into()));
            }
        }
    }
    let t = now();
    let st = Statement::from_sql_and_values(
        sea_orm::DatabaseBackend::Postgres,
        "INSERT INTO product_productvariant \
         (sku, name, product_id, track_inventory, quantity_limit_per_customer, \
          external_reference, metadata, private_metadata, is_preorder, \
          created_at, updated_at) \
         VALUES ($1, $2, $3, $4, $5, $6, '{}', '{}', FALSE, $7, $7) RETURNING id",
        [
            sku.unwrap_or_default().into(),
            name.unwrap_or_default().into(),
            product_id.into(),
            track_inventory.into(),
            quantity_limit.into(),
            external_reference.into(),
            t.into(),
        ],
    );
    let row = db.query_one(st).await.map_err(DbError::SeaOrm)?.ok_or_else(|| DbError::Catalog("variant insert failed".into()))?;
    Ok(row.try_get::<i32>("", "id").map_err(DbError::SeaOrm)?)
}

/// Identity-field patch for `productVariantUpdate`.
pub struct VariantPatch {
    pub sku: Option<Option<String>>,
    pub name: Option<String>,
    pub track_inventory: Option<bool>,
    pub quantity_limit_per_customer: Option<Option<i32>>,
    pub external_reference: Option<Option<String>>,
    pub metadata: Option<serde_json::Value>,
    pub private_metadata: Option<serde_json::Value>,
}

pub async fn update_variant(db: &DatabaseConnection, id: i32, p: &VariantPatch) -> Result<()> {
    if let Some(Some(s)) = p.sku.as_ref() {
        if !s.is_empty() {
            let st = Statement::from_sql_and_values(
                sea_orm::DatabaseBackend::Postgres,
                "SELECT 1 FROM product_productvariant WHERE sku = $1 AND id <> $2 LIMIT 1",
                [s.clone().into(), id.into()],
            );
            if db.query_one(st).await.map_err(DbError::SeaOrm)?.is_some() {
                return Err(DbError::Catalog("sku already exists".into()));
            }
        }
    }
    let mut params: Vec<sea_orm::Value> = vec![id.into()];
    let mut sets = vec!["updated_at = now()".to_string()];
    let mut push = |col: &str, v: sea_orm::Value| {
        params.push(v);
        sets.push(format!("{col} = ${}", params.len()));
    };
    if let Some(v) = p.sku.as_ref() {
        push("sku", v.clone().into());
    }
    if let Some(v) = p.name.as_deref() {
        push("name", v.to_string().into());
    }
    if let Some(v) = p.track_inventory {
        push("track_inventory", v.into());
    }
    if let Some(v) = p.quantity_limit_per_customer {
        push("quantity_limit_per_customer", v.into());
    }
    if let Some(v) = p.external_reference.as_ref() {
        push("external_reference", v.clone().into());
    }
    if let Some(v) = p.metadata.as_ref() {
        push("metadata", v.to_string().into());
    }
    if let Some(v) = p.private_metadata.as_ref() {
        push("private_metadata", v.to_string().into());
    }
    let n = exec(
        db,
        &format!("UPDATE product_productvariant SET {} WHERE id = $1", sets.join(", ")),
        params,
    )
    .await?;
    if n == 0 {
        return Err(DbError::Catalog("variant not found".into()));
    }
    Ok(())
}

pub async fn delete_variant(db: &DatabaseConnection, id: i32) -> Result<()> {
    let txn = db.begin().await.map_err(DbError::SeaOrm)?;
    delete_variants_tx(&txn, &[id]).await?;
    txn.commit().await.map_err(DbError::SeaOrm)?;
    Ok(())
}

/// Upsert a variant channel listing (dashboard
/// `productVariantChannelListingUpdate`: create + update paths).
pub async fn upsert_variant_listing(
    db: &DatabaseConnection,
    variant_id: i32,
    channel_id: i32,
    price: Decimal,
    cost: Option<Decimal>,
    prior: Option<Decimal>,
    is_available_for_purchase: Option<bool>,
) -> Result<()> {
    let txn = db.begin().await.map_err(DbError::SeaOrm)?;
    let sel = Statement::from_sql_and_values(
        sea_orm::DatabaseBackend::Postgres,
        "SELECT id FROM product_productvariantchannellisting WHERE variant_id = $1 AND channel_id = $2",
        [variant_id.into(), channel_id.into()],
    );
    let existing: Option<i32> = txn
        .query_one(sel)
        .await
        .map_err(DbError::SeaOrm)?
        .and_then(|r| r.try_get::<i32>("", "id").ok());
    // Saleor stores currency on the listing; channel currency is canonical.
    let cur: Option<String> = {
        let st = Statement::from_sql_and_values(
            sea_orm::DatabaseBackend::Postgres,
            "SELECT currency_code FROM channel_channel WHERE id = $1",
            [channel_id.into()],
        );
        txn.query_one(st)
            .await
            .map_err(DbError::SeaOrm)?
            .and_then(|r| r.try_get::<String>("", "currency_code").ok())
    };
    let currency = cur.unwrap_or_else(|| "USD".into());
    match existing {
        Some(lid) => {
            let mut params: Vec<sea_orm::Value> = vec![lid.into()];
            let mut sets = vec![];
            let mut push = |col: &str, v: sea_orm::Value| {
                params.push(v);
                sets.push(format!("{col} = ${}", params.len()));
            };
            push("price_amount", price.into());
            push("currency", currency.into());
            if cost.is_some() {
                push("cost_price_amount", cost.into());
            }
            if prior.is_some() {
                push("prior_price_amount", prior.into());
            }
            if let Some(avail) = is_available_for_purchase {
                push("is_available_for_purchase", avail.into());
            }
            // Keep the denormalized discounted price in step (promotions
            // recompute it async in Saleor; dashboard reads this column).
            push("discounted_price_amount", price.into());
            exec(&txn, &format!("UPDATE product_productvariantchannellisting SET {} WHERE id = $1", sets.join(", ")), params).await?;
        }
        None => {
            let avail = is_available_for_purchase.unwrap_or(true);
            exec(
                &txn,
                "INSERT INTO product_productvariantchannellisting \
                 (variant_id, channel_id, currency, price_amount, cost_price_amount, \
                  prior_price_amount, discounted_price_amount, is_available_for_purchase) \
                 VALUES ($1, $2, $3, $4, $5, $6, $4, $7)",
                vec![variant_id.into(), channel_id.into(), currency.into(), price.into(), cost.into(), prior.into(), avail.into()],
            )
            .await?;
        }
    }
    txn.commit().await.map_err(DbError::SeaOrm)?;
    Ok(())
}

pub async fn delete_variant_listing(db: &DatabaseConnection, listing_id: i32) -> Result<()> {
    exec(db, "DELETE FROM product_productvariantchannellisting WHERE id = $1", vec![listing_id.into()]).await?;
    Ok(())
}

/// Upsert `warehouse_stock` (dashboard `productVariantStocksCreate/Update`).
pub async fn set_variant_stock(
    db: &DatabaseConnection,
    variant_id: i32,
    warehouse_id: Uuid,
    quantity: i32,
) -> Result<()> {
    let txn = db.begin().await.map_err(DbError::SeaOrm)?;
    let sel = Statement::from_sql_and_values(
        sea_orm::DatabaseBackend::Postgres,
        "SELECT id FROM warehouse_stock WHERE product_variant_id = $1 AND warehouse_id = $2::uuid",
        [variant_id.into(), warehouse_id.to_string().into()],
    );
    let existing: Option<i32> = txn
        .query_one(sel)
        .await
        .map_err(DbError::SeaOrm)?
        .and_then(|r| r.try_get::<i32>("", "id").ok());
    match existing {
        Some(sid) => {
            exec(&txn, "UPDATE warehouse_stock SET quantity = $2 WHERE id = $1", vec![sid.into(), quantity.into()]).await?;
        }
        None => {
            exec(
                &txn,
                "INSERT INTO warehouse_stock (product_variant_id, warehouse_id, quantity, quantity_allocated) \
                 VALUES ($1, $2::uuid, $3, 0)",
                vec![variant_id.into(), warehouse_id.to_string().into(), quantity.into()],
            )
            .await?;
        }
    }
    txn.commit().await.map_err(DbError::SeaOrm)?;
    Ok(())
}

/// Set an absolute stock quantity by stock row id (dashboard stock editor).
pub async fn update_stock_qty(db: &DatabaseConnection, stock_id: i32, quantity: i32) -> Result<()> {
    let n = exec(db, "UPDATE warehouse_stock SET quantity = $2 WHERE id = $1",
        vec![stock_id.into(), quantity.into()]).await?;
    if n == 0 {
        return Err(DbError::Catalog("stock not found".into()));
    }
    Ok(())
}

/// Remove a variant's stock in one warehouse (dashboard stocks remove).
pub async fn delete_variant_stock(db: &DatabaseConnection, variant_id: i32, warehouse_id: Uuid) -> Result<()> {
    exec(db, "DELETE FROM warehouse_stock WHERE product_variant_id = $1 AND warehouse_id = $2::uuid",
        vec![variant_id.into(), warehouse_id.to_string().into()]).await?;
    Ok(())
}

/// Reorder a product's variants (Django `productVariantReorder`).
pub async fn reorder_variants(db: &DatabaseConnection, product_id: i32, moves: &[(i32, i32)]) -> Result<()> {
    use crate::entities::product_productvariant;
    let txn = db.begin().await?;
    for (vid, sort) in moves {
        if let Some(v) = product_productvariant::Entity::find_by_id(*vid).one(&txn).await? {
            if v.product_id != product_id {
                continue;
            }
            let mut am: product_productvariant::ActiveModel = v.into();
            am.sort_order = Set(Some(*sort));
            am.update(&txn).await?;
        }
    }
    txn.commit().await?;
    Ok(())
}

/// Set the default variant (Django `productVariantSetDefault`).
pub async fn set_default_variant(db: &DatabaseConnection, product_id: i32, variant_id: i32) -> Result<()> {
    use crate::entities::{product_product, product_productvariant};
    let txn = db.begin().await?;
    let v = product_productvariant::Entity::find_by_id(variant_id)
        .one(&txn)
        .await?
        .ok_or_else(|| DbError::Catalog(format!("variant {variant_id} not found")))?;
    if v.product_id != product_id {
        return Err(DbError::Catalog("variant does not belong to this product".into()));
    }
    let p = product_product::Entity::find_by_id(product_id)
        .one(&txn)
        .await?
        .ok_or_else(|| DbError::Catalog(format!("product {product_id} not found")))?;
    let mut am: product_product::ActiveModel = p.into();
    am.default_variant_id = Set(Some(variant_id));
    am.update(&txn).await?;
    txn.commit().await?;
    Ok(())
}

/// End preordering on a variant (Django `productVariantPreorderDeactivate`).
pub async fn deactivate_preorder(db: &DatabaseConnection, variant_id: i32) -> Result<()> {
    use crate::entities::product_productvariant;
    let txn = db.begin().await.map_err(DbError::SeaOrm)?;
    let v = product_productvariant::Entity::find_by_id(variant_id)
        .one(&txn)
        .await?
        .ok_or_else(|| DbError::Catalog(format!("variant {variant_id} not found")))?;
    let mut am: product_productvariant::ActiveModel = v.into();
    am.is_preorder = Set(false);
    am.preorder_end_date = Set(None);
    am.preorder_global_threshold = Set(None);
    am.update(&txn).await?;
    txn.commit().await.map_err(DbError::SeaOrm)?;
    Ok(())
}
