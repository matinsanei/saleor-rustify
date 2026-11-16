//! Media writes (images, video, oEmbed, thumbnails, ordering).

use sea_orm::{
    ActiveModelTrait, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, QueryOrder,
    QuerySelect, Set, TransactionTrait,
};
use serde_json::json;

use crate::{DbError, Result};

/// Create media from a URL (Django `productMediaCreate`; multipart Upload
/// lands via fileUpload — URL/external media is the dashboard's common path).
/// `media_type`: explicit `"IMAGE"`/`"VIDEO"` (Django probes the URL for
/// oembed vs image). Legacy default when `None`: image → IMAGE, else VIDEO.
pub async fn create_media(
    db: &DatabaseConnection,
    product_id: i32,
    alt: &str,
    image_url: Option<String>,
    external_url: Option<String>,
    media_type: Option<&str>,
) -> Result<i32> {
    use crate::entities::{product_product, product_productmedia};
    if product_product::Entity::find_by_id(product_id).one(db).await?.is_none() {
        return Err(DbError::Catalog(format!("product {product_id} not found")));
    }
    if image_url.as_ref().map(|s| s.trim().is_empty()).unwrap_or(true)
        && external_url.as_ref().map(|s| s.trim().is_empty()).unwrap_or(true)
    {
        return Err(DbError::Catalog("image or media_url is required".into()));
    }
    let max: Option<i32> = product_productmedia::Entity::find()
        .select_only()
        .column(product_productmedia::Column::SortOrder)
        .filter(product_productmedia::Column::ProductId.eq(product_id))
        .order_by_desc(product_productmedia::Column::SortOrder)
        .into_tuple()
        .one(db)
        .await?
        .flatten();
    let media_type = match media_type.map(|s| s.to_ascii_uppercase()) {
        Some(t) if t == "VIDEO" => "VIDEO",
        Some(t) if t == "IMAGE" => "IMAGE",
        _ if image_url.is_some() => "IMAGE",
        _ => "VIDEO",
    };
    let row = product_productmedia::ActiveModel {
        sort_order: Set(Some(max.unwrap_or(-1) + 1)),
        image: Set(image_url),
        alt: Set(alt.to_string()),
        r#type: Set(media_type.to_string()),
        external_url: Set(external_url),
        product_id: Set(Some(product_id)),
        oembed_data: Set(json!({})),
        to_remove: Set(false),
        metadata: Set(json!({})),
        private_metadata: Set(json!({})),
        ..Default::default()
    }
    .insert(db)
    .await?;
    Ok(row.id)
}

/// Update media alt (Django `productMediaUpdate`).
pub async fn update_media(db: &DatabaseConnection, id: i32, alt: Option<String>) -> Result<i32> {
    use crate::entities::product_productmedia;
    let m = product_productmedia::Entity::find_by_id(id)
        .one(db)
        .await?
        .ok_or_else(|| DbError::Catalog(format!("media {id} not found")))?;
    let pid = m.product_id.ok_or_else(|| DbError::Catalog("media is not attached to a product".into()))?;
    let mut am: product_productmedia::ActiveModel = m.into();
    if let Some(a) = alt {
        am.alt = Set(a);
    }
    am.update(db).await?;
    Ok(pid)
}

/// Delete media + variant links (Django `productMediaDelete`).
/// Stored `image` paths for purge-AFTER-delete (Django `storage.delete`
/// parity): the GraphQL layer fetches these first, deletes the rows, then
/// best-effort purges the objects. Kept in `db` (not GraphQL) so gRPC and
/// GraphQL share the same path source.
pub async fn media_image_paths(db: &DatabaseConnection, ids: &[i32]) -> Vec<String> {
    use crate::entities::product_productmedia::{Column as MCol, Entity as MEnt};
    if ids.is_empty() {
        return Vec::new();
    }
    MEnt::find()
        .select_only()
        .column(MCol::Image)
        .filter(MCol::Id.is_in(ids.to_vec()))
        .into_tuple::<Option<String>>()
        .all(db)
        .await
        .unwrap_or_default()
        .into_iter()
        .flatten()
        .filter(|s| !s.trim().is_empty())
        .collect()
}

/// Stored `image` paths of ALL media rows attached to a product (purge after
/// `delete_product`, which cascades the rows without touching storage).
pub async fn product_media_image_paths(
    db: &DatabaseConnection,
    product_id: i32,
) -> Vec<String> {
    use crate::entities::product_productmedia::{Column as MCol, Entity as MEnt};
    MEnt::find()
        .select_only()
        .column(MCol::Image)
        .filter(MCol::ProductId.eq(product_id))
        .into_tuple::<Option<String>>()
        .all(db)
        .await
        .unwrap_or_default()
        .into_iter()
        .flatten()
        .filter(|s| !s.trim().is_empty())
        .collect()
}

/// Stored rendition `image` paths for purge-AFTER-delete (same contract as
/// `media_image_paths`, for the cached `Thumbnail` rows).
pub async fn media_thumbnail_paths(db: &DatabaseConnection, ids: &[i32]) -> Vec<String> {
    use crate::entities::thumbnail_thumbnail::{Column as TCol, Entity as TEnt};
    if ids.is_empty() {
        return Vec::new();
    }
    TEnt::find()
        .select_only()
        .column(TCol::Image)
        .filter(TCol::ProductMediaId.is_in(ids.to_vec()))
        .into_tuple::<String>()
        .all(db)
        .await
        .unwrap_or_default()
}

/// Stored rendition paths of ALL media rows attached to a product.
pub async fn product_media_thumbnail_paths(
    db: &DatabaseConnection,
    product_id: i32,
) -> Vec<String> {
    use crate::entities::product_productmedia::{Column as MCol, Entity as MEnt};
    let ids: Vec<i32> = MEnt::find()
        .select_only()
        .column(MCol::Id)
        .filter(MCol::ProductId.eq(product_id))
        .into_tuple()
        .all(db)
        .await
        .unwrap_or_default();
    media_thumbnail_paths(db, &ids).await
}

pub async fn delete_media(db: &DatabaseConnection, id: i32) -> Result<i32> {
    use crate::entities::{product_productmedia, product_variantmedia, thumbnail_thumbnail};
    let txn = db.begin().await?;
    let m = product_productmedia::Entity::find_by_id(id)
        .one(&txn)
        .await?
        .ok_or_else(|| DbError::Catalog(format!("media {id} not found")))?;
    let pid = m.product_id.ok_or_else(|| DbError::Catalog("media is not attached to a product".into()))?;
    product_variantmedia::Entity::delete_many()
        .filter(product_variantmedia::Column::MediaId.eq(id))
        .exec(&txn)
        .await?;
    // Cached renditions (Django collector parity — the FK has no DB-level
    // cascade, so the rows must go before the media row; the objects are
    // purged by the caller via `media_thumbnail_paths`).
    thumbnail_thumbnail::Entity::delete_many()
        .filter(thumbnail_thumbnail::Column::ProductMediaId.eq(id))
        .exec(&txn)
        .await?;
    let am: product_productmedia::ActiveModel = m.into();
    am.delete(&txn).await?;
    txn.commit().await?;
    Ok(pid)
}

/// Reorder media by id list (Django `productMediaReorder`).
pub async fn reorder_media(db: &DatabaseConnection, ordered_ids: &[i32]) -> Result<i32> {
    use crate::entities::product_productmedia;
    let txn = db.begin().await?;
    let mut pid = 0;
    for (i, mid) in ordered_ids.iter().enumerate() {
        if let Some(m) = product_productmedia::Entity::find_by_id(*mid).one(&txn).await? {
            pid = m.product_id.unwrap_or(pid);
            let mut am: product_productmedia::ActiveModel = m.into();
            am.sort_order = Set(Some(i as i32));
            am.update(&txn).await?;
        }
    }
    txn.commit().await?;
    Ok(pid)
}

/// Assign/unassign media to a variant (Django `variantMediaAssign/Unassign`).
pub async fn set_variant_media(db: &DatabaseConnection, variant_id: i32, media_id: i32, assign: bool) -> Result<()> {
    use crate::entities::{product_productmedia, product_productvariant, product_variantmedia};
    let v = product_productvariant::Entity::find_by_id(variant_id)
        .one(db)
        .await?
        .ok_or_else(|| DbError::Catalog(format!("variant {variant_id} not found")))?;
    let m = product_productmedia::Entity::find_by_id(media_id)
        .one(db)
        .await?
        .ok_or_else(|| DbError::Catalog(format!("media {media_id} not found")))?;
    if m.product_id != Some(v.product_id) {
        return Err(DbError::Catalog("media belongs to a different product".into()));
    }
    if assign {
        let exists = product_variantmedia::Entity::find()
            .filter(product_variantmedia::Column::VariantId.eq(variant_id))
            .filter(product_variantmedia::Column::MediaId.eq(media_id))
            .one(db)
            .await?
            .is_some();
        if !exists {
            product_variantmedia::ActiveModel {
                media_id: Set(media_id),
                variant_id: Set(variant_id),
                ..Default::default()
            }
            .insert(db)
            .await?;
        }
    } else {
        product_variantmedia::Entity::delete_many()
            .filter(product_variantmedia::Column::VariantId.eq(variant_id))
            .filter(product_variantmedia::Column::MediaId.eq(media_id))
            .exec(db)
            .await?;
    }
    Ok(())
}

pub async fn bulk_delete_media(db: &DatabaseConnection, ids: &[i32]) -> Result<i32> {
    let mut n = 0;
    for id in ids {
        if delete_media(db, *id).await.is_ok() {
            n += 1;
        }
    }
    Ok(n)
}
