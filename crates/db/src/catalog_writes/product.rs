//! Product writes, bulk creation, and channel listings.

use sea_orm::{
    ActiveModelTrait, ColumnTrait, ConnectionTrait, DatabaseConnection, EntityTrait,
    QueryFilter, QuerySelect, Set, Statement, TransactionTrait,
};

use super::common::{exec, now, plaintext_of, slug_taken};
use super::variant::{
    create_variant, delete_variants_tx, set_variant_stock, update_variant,
    upsert_variant_listing, VariantPatch,
};
use crate::{DbError, Result};

/// Identity-field patch for `productUpdate` (dashboard `ProductInput`).
/// `attributes` are accepted-ignored (attribute-write parity is its own
/// milestone); everything else persists.
pub struct ProductPatch {
    pub name: Option<String>,
    pub slug: Option<String>,
    pub description: Option<String>,
    pub category_id: Option<Option<i32>>,
    pub seo_title: Option<String>,
    pub seo_description: Option<String>,
    pub rating: Option<f64>,
    pub tax_class_id: Option<Option<i32>>,
    pub charge_taxes: Option<bool>,
    pub collections: Option<Vec<i32>>,
    pub metadata: Option<serde_json::Value>,
    pub private_metadata: Option<serde_json::Value>,
}

pub async fn update_product(db: &DatabaseConnection, id: i32, p: &ProductPatch) -> Result<()> {
    let txn = db.begin().await.map_err(DbError::SeaOrm)?;
    if let Some(slug) = p.slug.as_deref() {
        if slug_taken(&txn, "product_product", slug, Some(id)).await? {
            return Err(DbError::Catalog("slug already exists".into()));
        }
    }
    let mut sets: Vec<String> = vec!["updated_at = now()".into(), "search_index_dirty = TRUE".into()];
    let mut params: Vec<sea_orm::Value> = vec![];
    let mut push = |col: &str, v: sea_orm::Value| {
        params.push(v);
        sets.push(format!("{col} = ${}", params.len() + 1));
    };
    if let Some(v) = p.name.as_deref() {
        push("name", v.to_string().into());
    }
    if let Some(v) = p.slug.as_deref() {
        push("slug", v.to_string().into());
    }
    if let Some(v) = p.description.as_deref() {
        let json: serde_json::Value =
            serde_json::from_str(v).unwrap_or_else(|_| serde_json::Value::String(v.to_string()));
        push("description", json.to_string().into());
        push("description_plaintext", plaintext_of(v).into());
    }
    if let Some(v) = p.category_id {
        push("category_id", v.into());
    }
    if let Some(v) = p.seo_title.as_deref() {
        push("seo_title", v.to_string().into());
    }
    if let Some(v) = p.seo_description.as_deref() {
        push("seo_description", v.to_string().into());
    }
    if let Some(v) = p.rating {
        push("rating", v.into());
    }
    if let Some(v) = p.tax_class_id {
        push("tax_class_id", v.into());
    }
    if let Some(v) = p.charge_taxes {
        push("charge_taxes", v.into());
    }
    if let Some(v) = p.metadata.as_ref() {
        push("metadata", v.to_string().into());
    }
    if let Some(v) = p.private_metadata.as_ref() {
        push("private_metadata", v.to_string().into());
    }
    // $1 is the id; value placeholders start at $2 (params pushed after id).
    let mut all: Vec<sea_orm::Value> = vec![id.into()];
    all.extend(params);
    exec(
        &txn,
        &format!("UPDATE product_product SET {} WHERE id = $1", sets.join(", ")),
        all,
    )
    .await?;
    if let Some(colls) = p.collections.as_ref() {
        exec(&txn, "DELETE FROM product_collectionproduct WHERE product_id = $1", vec![id.into()]).await?;
        for c in colls {
            exec(
                &txn,
                "INSERT INTO product_collectionproduct (collection_id, product_id) VALUES ($1, $2) ON CONFLICT DO NOTHING",
                vec![(*c).into(), id.into()],
            )
            .await?;
        }
    }
    txn.commit().await.map_err(DbError::SeaOrm)?;
    Ok(())
}

/// `productDelete` in Django-collector order. Order history survives with
/// `variant_id` nulled (`SET_NULL`); checkout lines cascade (deleted).
pub async fn delete_product(db: &DatabaseConnection, id: i32) -> Result<()> {
    let txn = db.begin().await.map_err(DbError::SeaOrm)?;
    let st = Statement::from_sql_and_values(
        sea_orm::DatabaseBackend::Postgres,
        "SELECT id FROM product_productvariant WHERE product_id = $1",
        [id.into()],
    );
    let vids: Vec<i32> = txn
        .query_all(st)
        .await
        .map_err(DbError::SeaOrm)?
        .into_iter()
        .filter_map(|r| r.try_get::<i32>("", "id").ok())
        .collect();
    delete_variants_tx(&txn, &vids).await?;
    exec(&txn, "UPDATE product_product SET default_variant_id = NULL WHERE id = $1", vec![id.into()]).await?;
    // Cached renditions first (FK has no DB-level cascade; same reason as
    // in `delete_media`).
    exec(&txn, "DELETE FROM thumbnail_thumbnail WHERE product_media_id IN (SELECT id FROM product_productmedia WHERE product_id = $1)", vec![id.into()]).await?;
    for (table, col) in [
        ("product_producttranslation", "product_id"),
        ("product_productchannellisting", "product_id"),
        ("product_productmedia", "product_id"),
        ("product_collectionproduct", "product_id"),
        ("attribute_assignedproductattributevalue", "product_id"),
    ] {
        exec(&txn, &format!("DELETE FROM {table} WHERE {col} = $1"), vec![id.into()]).await?;
    }
    let n = exec(&txn, "DELETE FROM product_product WHERE id = $1", vec![id.into()]).await?;
    if n == 0 {
        return Err(DbError::Catalog("product not found".into()));
    }
    txn.commit().await.map_err(DbError::SeaOrm)?;
    Ok(())
}

/// Upsert a product-level channel listing (dashboard publish switches).
/// `None` fields leave the column untouched on update; inserts default to
/// unpublished unless told otherwise (Saleor creates listings unpublished).
pub async fn upsert_product_listing(
    db: &DatabaseConnection,
    product_id: i32,
    channel_id: i32,
    is_published: Option<bool>,
    published_at: Option<chrono::DateTime<chrono::Utc>>,
    visible_in_listings: Option<bool>,
    available_for_purchase_at: Option<chrono::DateTime<chrono::Utc>>,
) -> Result<()> {
    let txn = db.begin().await.map_err(DbError::SeaOrm)?;
    let sel = Statement::from_sql_and_values(
        sea_orm::DatabaseBackend::Postgres,
        "SELECT id FROM product_productchannellisting WHERE product_id = $1 AND channel_id = $2",
        [product_id.into(), channel_id.into()],
    );
    let existing: Option<i32> = txn
        .query_one(sel)
        .await
        .map_err(DbError::SeaOrm)?
        .and_then(|r| r.try_get::<i32>("", "id").ok());
    // Listing currency always mirrors its channel (Saleor invariant).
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
            if let Some(v) = is_published {
                push("is_published", v.into());
            }
            if let Some(v) = published_at {
                push("published_at", v.into());
            }
            if let Some(v) = visible_in_listings {
                push("visible_in_listings", v.into());
            }
            if let Some(v) = available_for_purchase_at {
                push("available_for_purchase_at", v.into());
            }
            if !sets.is_empty() {
                exec(&txn, &format!("UPDATE product_productchannellisting SET {} WHERE id = $1", sets.join(", ")), params).await?;
            }
        }
        None => {
            exec(
                &txn,
                "INSERT INTO product_productchannellisting \
                 (product_id, channel_id, currency, is_published, published_at, \
                  visible_in_listings, available_for_purchase_at) \
                 VALUES ($1, $2, $3, $4, $5, TRUE, $6)",
                vec![
                    product_id.into(),
                    channel_id.into(),
                    currency.into(),
                    is_published.unwrap_or(false).into(),
                    published_at.into(),
                    available_for_purchase_at.into(),
                ],
            )
            .await?;
        }
    }
    txn.commit().await.map_err(DbError::SeaOrm)?;
    Ok(())
}

pub async fn delete_product_listing(db: &DatabaseConnection, product_id: i32, channel_id: i32) -> Result<()> {
    exec(db, "DELETE FROM product_productchannellisting WHERE product_id = $1 AND channel_id = $2",
        vec![product_id.into(), channel_id.into()]).await?;
    Ok(())
}

/// Bulk publish/unpublish across ALL channel listings of a product
/// (admin-vip `productBulkPublish`, which exists on NEITHER backend upstream
/// — semantics mirror `ProductChannelListingUpdate`: publishing stamps
/// `published_at=now` where null; unpublishing flips the flag only).
/// Returns listings updated. Missing product → Err (caller skips or errors).
pub async fn set_product_published_all_channels(
    db: &DatabaseConnection,
    product_id: i32,
    published: bool,
) -> Result<u64> {
    use crate::entities::product_product::Entity as PEnt;
    if PEnt::find_by_id(product_id).one(db).await?.is_none() {
        return Err(DbError::Catalog(
            format!("product {product_id} not found"),
        ));
    }
    let rows = if published {
        exec(
            db,
            "UPDATE product_productchannellisting SET is_published = TRUE, published_at = COALESCE(published_at, now()) WHERE product_id = $1",
            vec![product_id.into()],
        )
        .await?
    } else {
        exec(
            db,
            "UPDATE product_productchannellisting SET is_published = FALSE WHERE product_id = $1",
            vec![product_id.into()],
        )
        .await?
    };
    Ok(rows)
}

pub async fn bulk_delete_products(db: &DatabaseConnection, ids: &[i32]) -> Result<i32> {
    let mut n = 0;
    for id in ids {
        if delete_product(db, *id).await.is_ok() {
            n += 1;
        }
    }
    Ok(n)
}

// --------------------------------------------------------- bulk create --

/// Bulk product input (Django `ProductBulkCreateInput` subset: media and
/// preorder accepted-ignored with an honest per-row note).
pub struct NewBulkProduct {
    pub name: String,
    pub slug: String,
    pub product_type_id: i32,
    pub category_id: Option<i32>,
    pub description: Option<serde_json::Value>,
    pub seo_title: Option<String>,
    pub seo_description: Option<String>,
    pub rating: Option<f64>,
    pub weight_kg: Option<f64>,
    pub tax_class_id: Option<i32>,
    pub metadata: serde_json::Value,
    pub private_metadata: serde_json::Value,
    pub collection_ids: Vec<i32>,
    pub attributes: Vec<(i32, Vec<String>)>,
    pub channel_listings: Vec<(i32, bool)>,
    pub variants: Vec<NewBulkVariant>,
}

pub struct NewBulkVariant {
    pub sku: Option<String>,
    pub name: Option<String>,
    pub track_inventory: bool,
    pub quantity_limit: Option<i32>,
    pub external_reference: Option<String>,
    pub metadata: serde_json::Value,
    pub private_metadata: serde_json::Value,
    pub stocks: Vec<(uuid::Uuid, i32)>,
    pub listings: Vec<(i32, rust_decimal::Decimal, Option<rust_decimal::Decimal>, Option<rust_decimal::Decimal>)>,
}

/// Assign plain-text attribute values to a product (resolve-or-create by
/// slug, replace per attribute — same contract as pages).
pub async fn set_product_attributes(
    txn: &impl ConnectionTrait,
    product_id: i32,
    attrs: &[(i32, Vec<String>)],
) -> Result<()> {
    use crate::entities::{attribute_assignedproductattributevalue, attribute_attribute, attribute_attributevalue};
    for (aid, values) in attrs {
        if attribute_attribute::Entity::find_by_id(*aid).one(txn).await?.is_none() {
            return Err(DbError::Catalog(format!("attribute {aid} not found")));
        }
        // Clear this attribute's rows first.
        let old: Vec<i32> = attribute_assignedproductattributevalue::Entity::find()
            .select_only()
            .column(attribute_assignedproductattributevalue::Column::Id)
            .filter(attribute_assignedproductattributevalue::Column::ProductId.eq(product_id))
            .into_tuple()
            .all(txn)
            .await?;
        for oid in old {
            if let Some(row) = attribute_assignedproductattributevalue::Entity::find_by_id(oid).one(txn).await? {
                if let Some(v) = attribute_attributevalue::Entity::find_by_id(row.value_id).one(txn).await? {
                    if v.attribute_id == *aid {
                        let dam: attribute_assignedproductattributevalue::ActiveModel = row.into();
                        dam.delete(txn).await?;
                    }
                }
            }
        }
        for (i, text) in values.iter().enumerate() {
            let slug = crate::attribute_writes::slugify(text);
            let vid = match attribute_attributevalue::Entity::find()
                .filter(attribute_attributevalue::Column::AttributeId.eq(*aid))
                .filter(attribute_attributevalue::Column::Slug.eq(&slug))
                .one(txn)
                .await?
            {
                Some(v) => v.id,
                None => attribute_attributevalue::ActiveModel {
                    name: Set(text.clone()),
                    attribute_id: Set(*aid),
                    slug: Set(slug),
                    value: Set(text.clone()),
                    ..Default::default()
                }
                .insert(txn)
                .await?
                .id,
            };
            attribute_assignedproductattributevalue::ActiveModel {
                sort_order: Set(Some(i as i32)),
                value_id: Set(vid),
                product_id: Set(product_id),
                ..Default::default()
            }
            .insert(txn)
            .await?;
        }
    }
    Ok(())
}

/// Create one bulk product with listings, attributes, collections and
/// variants (stocks + channel prices). Steps autocommit; on failure the
/// partial row is collected via `delete_product` (Django collector style).
/// Callers pre-validate for REJECT_EVERYTHING all-or-nothing.
pub async fn create_bulk_product(db: &DatabaseConnection, p: &NewBulkProduct) -> Result<i32> {
    use crate::entities::{product_collectionproduct, product_product};
    let t = now();
    let row = product_product::ActiveModel {
        name: Set(p.name.clone()),
        slug: Set(p.slug.clone()),
        product_type_id: Set(p.product_type_id),
        category_id: Set(p.category_id),
        description: Set(p.description.clone()),
        updated_at: Set(t),
        created_at: Set(t),
        seo_description: Set(p.seo_description.clone()),
        seo_title: Set(p.seo_title.clone()),
        weight: Set(p.weight_kg),
        metadata: Set(p.metadata.clone()),
        private_metadata: Set(p.private_metadata.clone()),
        description_plaintext: Set(String::new()),
        rating: Set(p.rating),
        tax_class_id: Set(p.tax_class_id),
        search_document: Set(String::new()),
        search_index_dirty: Set(true),
        ..Default::default()
    }
    .insert(db)
    .await
    .map_err(DbError::SeaOrm)?;
    let pid = row.id;
    let run = async {
        set_product_attributes(db, pid, &p.attributes).await?;
        for cid in &p.collection_ids {
            product_collectionproduct::ActiveModel {
                product_id: Set(pid),
                collection_id: Set(*cid),
                ..Default::default()
            }
            .insert(db)
            .await
            .map_err(DbError::SeaOrm)?;
        }
        for (ch, published) in &p.channel_listings {
            upsert_product_listing(db, pid, *ch, Some(*published), None, None, None).await?;
        }
        for v in &p.variants {
            let vid = create_variant(
                db,
                pid,
                v.sku.clone(),
                v.name.clone(),
                v.track_inventory,
                v.quantity_limit,
                v.external_reference.clone(),
            )
            .await?;
            update_variant(
                db,
                vid,
                &VariantPatch {
                    sku: None,
                    name: None,
                    track_inventory: None,
                    quantity_limit_per_customer: None,
                    external_reference: None,
                    metadata: Some(v.metadata.clone()),
                    private_metadata: Some(v.private_metadata.clone()),
                },
            )
            .await?;
            for (wid, qty) in &v.stocks {
                set_variant_stock(db, vid, *wid, *qty).await?;
            }
            for (ch, price, cost, prior) in &v.listings {
                upsert_variant_listing(db, vid, *ch, *price, *cost, *prior, None).await?;
            }
        }
        Ok::<(), DbError>(())
    }
    .await;
    if let Err(e) = run {
        let _ = delete_product(db, pid).await;
        return Err(e);
    }
    Ok(pid)
}
