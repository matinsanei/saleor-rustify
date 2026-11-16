//! Collection writes and listings.

use sea_orm::{
    ActiveModelTrait, ColumnTrait, ConnectionTrait, DatabaseConnection, EntityTrait,
    QueryFilter, Set, Statement, TransactionTrait,
};

use super::common::{exec, slug_taken};
use crate::{DbError, Result};

/// Collection publication lives on the per-channel listing (3.x), not the
/// collection row. Mirror the dashboard intent onto the deployment default
/// channel (centralized fallback, never a literal).
pub async fn set_collection_published(db: &impl ConnectionTrait, collection_id: i32, published: bool) -> Result<()> {
    let slug = crate::catalog::fallback_channel_slug();
    let ch = Statement::from_sql_and_values(
        sea_orm::DatabaseBackend::Postgres,
        "SELECT id FROM channel_channel WHERE slug = $1 LIMIT 1",
        [slug.into()],
    );
    let ch_id: Option<i32> = db
        .query_one(ch)
        .await
        .map_err(DbError::SeaOrm)?
        .and_then(|r| r.try_get::<i32>("", "id").ok());
    let Some(ch_id) = ch_id else { return Ok(()) };
    let n = exec(
        db,
        "UPDATE product_collectionchannellisting SET is_published = $3 WHERE collection_id = $1 AND channel_id = $2",
        vec![collection_id.into(), ch_id.into(), published.into()],
    )
    .await?;
    if n == 0 && published {
        exec(
            db,
            "INSERT INTO product_collectionchannellisting (collection_id, channel_id, is_published) VALUES ($1, $2, TRUE)",
            vec![collection_id.into(), ch_id.into()],
        )
        .await?;
    }
    Ok(())
}

pub async fn create_collection(
    db: &DatabaseConnection,
    name: &str,
    slug: &str,
    description: Option<&str>,
    is_published: bool,
    products: &[i32],
    external_reference: Option<&str>,
    full_description: Option<&str>,
) -> Result<i32> {
    if slug_taken(db, "product_collection", slug, None).await? {
        return Err(DbError::Catalog("slug already exists".into()));
    }
    let txn = db.begin().await.map_err(DbError::SeaOrm)?;
    let desc = description.unwrap_or("");
    let desc_json: serde_json::Value =
        serde_json::from_str(desc).unwrap_or_else(|_| serde_json::Value::String(desc.to_string()));
    let full_desc_json: Option<serde_json::Value> = full_description.map(|d| {
        serde_json::from_str(d).unwrap_or_else(|_| serde_json::Value::String(d.to_string()))
    });
    let st = Statement::from_sql_and_values(
        sea_orm::DatabaseBackend::Postgres,
        "INSERT INTO product_collection \
         (name, slug, description, background_image_alt, metadata, private_metadata, external_reference, full_description) \
         VALUES ($1, $2, $3::jsonb, '', '{}', '{}', $4, $5::jsonb) RETURNING id",
        [
            name.to_string().into(),
            slug.to_string().into(),
            desc_json.to_string().into(),
            external_reference.map(str::to_string).into(),
            full_desc_json.map(|v| v.to_string()).into(),
        ],
    );
    let row = txn.query_one(st).await.map_err(DbError::SeaOrm)?.ok_or_else(|| DbError::Catalog("collection insert failed".into()))?;
    let id: i32 = row.try_get("", "id").map_err(DbError::SeaOrm)?;
    set_collection_published(&txn, id, is_published).await?;
    for p in products {
        exec(&txn, "INSERT INTO product_collectionproduct (collection_id, product_id) VALUES ($1, $2) ON CONFLICT DO NOTHING", vec![id.into(), (*p).into()]).await?;
    }
    txn.commit().await.map_err(DbError::SeaOrm)?;
    Ok(id)
}

pub struct CollectionPatch {
    pub name: Option<String>,
    pub slug: Option<String>,
    pub description: Option<String>,
    pub is_published: Option<bool>,
    pub seo_title: Option<String>,
    pub seo_description: Option<String>,
    pub products: Option<Vec<i32>>,
    pub external_reference: Option<String>,
    pub full_description: Option<String>,
}

pub async fn update_collection(db: &DatabaseConnection, id: i32, p: &CollectionPatch) -> Result<()> {
    if let Some(s) = p.slug.as_deref() {
        if slug_taken(db, "product_collection", s, Some(id)).await? {
            return Err(DbError::Catalog("slug already exists".into()));
        }
    }
    let txn = db.begin().await.map_err(DbError::SeaOrm)?;
    let mut params: Vec<sea_orm::Value> = vec![id.into()];
    let mut sets: Vec<String> = vec![];
    let mut push = |col: &str, v: sea_orm::Value| {
        params.push(v);
        sets.push(format!("{col} = ${}", params.len()));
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
    }
    if let Some(v) = p.seo_title.as_deref() {
        push("seo_title", v.to_string().into());
    }
    if let Some(v) = p.seo_description.as_deref() {
        push("seo_description", v.to_string().into());
    }
    if let Some(v) = p.external_reference.as_deref() {
        push("external_reference", v.to_string().into());
    }
    if let Some(v) = p.full_description.as_deref() {
        let json: serde_json::Value =
            serde_json::from_str(v).unwrap_or_else(|_| serde_json::Value::String(v.to_string()));
        push("full_description", json.to_string().into());
    }
    if !sets.is_empty() {
        exec(&txn, &format!("UPDATE product_collection SET {} WHERE id = $1", sets.join(", ")), params).await?;
    }
    if let Some(pub_) = p.is_published {
        set_collection_published(&txn, id, pub_).await?;
    }
    if let Some(prods) = p.products.as_ref() {
        exec(&txn, "DELETE FROM product_collectionproduct WHERE collection_id = $1", vec![id.into()]).await?;
        for x in prods {
            exec(&txn, "INSERT INTO product_collectionproduct (collection_id, product_id) VALUES ($1, $2) ON CONFLICT DO NOTHING", vec![id.into(), (*x).into()]).await?;
        }
    }
    txn.commit().await.map_err(DbError::SeaOrm)?;
    Ok(())
}

pub async fn delete_collection(db: &DatabaseConnection, id: i32) -> Result<()> {
    let txn = db.begin().await.map_err(DbError::SeaOrm)?;
    for (table, col) in [
        ("product_collectionproduct", "collection_id"),
        ("product_collectionchannellisting", "collection_id"),
        ("product_collectiontranslation", "collection_id"),
    ] {
        exec(&txn, &format!("DELETE FROM {table} WHERE {col} = $1"), vec![id.into()]).await?;
    }
    let n = exec(&txn, "DELETE FROM product_collection WHERE id = $1", vec![id.into()]).await?;
    if n == 0 {
        return Err(DbError::Catalog("collection not found".into()));
    }
    txn.commit().await.map_err(DbError::SeaOrm)?;
    Ok(())
}

pub async fn collection_add_products(db: &DatabaseConnection, collection_id: i32, product_ids: &[i32]) -> Result<()> {
    for p in product_ids {
        exec(db, "INSERT INTO product_collectionproduct (collection_id, product_id) VALUES ($1, $2) ON CONFLICT DO NOTHING", vec![collection_id.into(), (*p).into()]).await?;
    }
    Ok(())
}

pub async fn collection_remove_products(db: &DatabaseConnection, collection_id: i32, product_ids: &[i32]) -> Result<()> {
    if product_ids.is_empty() {
        return Ok(());
    }
    let mut params: Vec<sea_orm::Value> = vec![collection_id.into()];
    for p in product_ids {
        params.push((*p).into());
    }
    let list = (2..=params.len()).map(|i| format!("${i}")).collect::<Vec<_>>().join(", ");
    exec(db, &format!("DELETE FROM product_collectionproduct WHERE collection_id = $1 AND product_id IN ({list})"), params).await?;
    Ok(())
}

/// Collection channel listings (Django `collectionChannelListingUpdate`).
pub async fn update_collection_listings(
    db: &DatabaseConnection,
    collection_id: i32,
    publish: &[(i32, bool)],
    unpublish: &[i32],
) -> Result<()> {
    use crate::entities::product_collectionchannellisting;
    let txn = db.begin().await?;
    for (ch, pub_) in publish {
        let existing = product_collectionchannellisting::Entity::find()
            .filter(product_collectionchannellisting::Column::CollectionId.eq(collection_id))
            .filter(product_collectionchannellisting::Column::ChannelId.eq(*ch))
            .one(&txn)
            .await?;
        match existing {
            Some(row) => {
                let mut am: product_collectionchannellisting::ActiveModel = row.into();
                am.is_published = Set(*pub_);
                am.update(&txn).await?;
            }
            None => {
                product_collectionchannellisting::ActiveModel {
                    is_published: Set(*pub_),
                    channel_id: Set(*ch),
                    collection_id: Set(collection_id),
                    ..Default::default()
                }
                .insert(&txn)
                .await?;
            }
        }
    }
    for ch in unpublish {
        product_collectionchannellisting::Entity::delete_many()
            .filter(product_collectionchannellisting::Column::CollectionId.eq(collection_id))
            .filter(product_collectionchannellisting::Column::ChannelId.eq(*ch))
            .exec(&txn)
            .await?;
    }
    txn.commit().await?;
    Ok(())
}

pub async fn bulk_delete_collections(db: &DatabaseConnection, ids: &[i32]) -> Result<i32> {
    let mut n = 0;
    for id in ids {
        if delete_collection(db, *id).await.is_ok() {
            n += 1;
        }
    }
    Ok(n)
}
