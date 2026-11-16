//! Category writes (django-mptt tree management).

use sea_orm::{ConnectionTrait, DatabaseConnection, Statement, TransactionTrait};

use super::common::{exec, plaintext_of, slug_taken};
use crate::{DbError, Result};

/// Insert a category honoring django-mptt positions (child of `parent_id`,
/// or a new root). Returns the new id.
pub async fn create_category(
    db: &DatabaseConnection,
    name: &str,
    slug: &str,
    description: Option<&str>,
    parent_id: Option<i32>,
    external_reference: Option<&str>,
    full_description: Option<&str>,
) -> Result<i32> {
    if slug_taken(db, "product_category", slug, None).await? {
        return Err(DbError::Catalog("slug already exists".into()));
    }
    let txn = db.begin().await.map_err(DbError::SeaOrm)?;
    let (tree_id, lft, rght, level): (i32, i32, i32, i32) = match parent_id {
        Some(pid) => {
            let st = Statement::from_sql_and_values(
                sea_orm::DatabaseBackend::Postgres,
                "SELECT tree_id, lft, rght, level FROM product_category WHERE id = $1",
                [pid.into()],
            );
            let r = txn.query_one(st).await.map_err(DbError::SeaOrm)?.ok_or_else(|| DbError::Catalog("parent category not found".into()))?;
            let (t, _l, pr, pl): (i32, i32, i32, i32) = (
                r.try_get("", "tree_id").map_err(DbError::SeaOrm)?,
                r.try_get("", "lft").map_err(DbError::SeaOrm)?,
                r.try_get("", "rght").map_err(DbError::SeaOrm)?,
                r.try_get("", "level").map_err(DbError::SeaOrm)?,
            );
            exec(&txn, "UPDATE product_category SET lft = lft + 2 WHERE tree_id = $1 AND lft >= $2", vec![t.into(), pr.into()]).await?;
            exec(&txn, "UPDATE product_category SET rght = rght + 2 WHERE tree_id = $1 AND rght >= $2", vec![t.into(), pr.into()]).await?;
            (t, pr, pr + 1, pl + 1)
        }
        None => {
            let st = Statement::from_sql_and_values(
                sea_orm::DatabaseBackend::Postgres,
                "SELECT COALESCE(MAX(tree_id), 0) + 1 AS t FROM product_category",
                [],
            );
            let r = txn.query_one(st).await.map_err(DbError::SeaOrm)?.ok_or_else(|| DbError::Catalog("tree alloc failed".into()))?;
            (r.try_get("", "t").map_err(DbError::SeaOrm)?, 1, 2, 0)
        }
    };
    let desc = description.unwrap_or("");
    let desc_json: serde_json::Value =
        serde_json::from_str(desc).unwrap_or_else(|_| serde_json::Value::String(desc.to_string()));
    let full_desc_json: Option<serde_json::Value> = full_description.map(|d| {
        serde_json::from_str(d).unwrap_or_else(|_| serde_json::Value::String(d.to_string()))
    });
    let st = Statement::from_sql_and_values(
        sea_orm::DatabaseBackend::Postgres,
        "INSERT INTO product_category \
         (name, slug, description, description_plaintext, lft, rght, tree_id, level, \
          parent_id, background_image_alt, metadata, private_metadata, external_reference, full_description) \
         VALUES ($1, $2, $3::jsonb, $4, $5, $6, $7, $8, $9, '', '{}', '{}', $10, $11::jsonb) RETURNING id",
        [
            name.to_string().into(),
            slug.to_string().into(),
            desc_json.to_string().into(),
            plaintext_of(desc).into(),
            lft.into(),
            rght.into(),
            tree_id.into(),
            level.into(),
            parent_id.into(),
            external_reference.map(str::to_string).into(),
            full_desc_json.map(|v| v.to_string()).into(),
        ],
    );
    let row = txn.query_one(st).await.map_err(DbError::SeaOrm)?.ok_or_else(|| DbError::Catalog("category insert failed".into()))?;
    let id: i32 = row.try_get("", "id").map_err(DbError::SeaOrm)?;
    txn.commit().await.map_err(DbError::SeaOrm)?;
    Ok(id)
}

pub struct CategoryPatch {
    pub name: Option<String>,
    pub slug: Option<String>,
    pub description: Option<String>,
    pub seo_title: Option<String>,
    pub seo_description: Option<String>,
    pub external_reference: Option<String>,
    pub full_description: Option<String>,
}

pub async fn update_category(db: &DatabaseConnection, id: i32, p: &CategoryPatch) -> Result<()> {
    if let Some(s) = p.slug.as_deref() {
        if slug_taken(db, "product_category", s, Some(id)).await? {
            return Err(DbError::Catalog("slug already exists".into()));
        }
    }
    let mut params: Vec<sea_orm::Value> = vec![id.into()];
    let mut sets = vec!["updated_at = now()".to_string()];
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
        push("description_plaintext", plaintext_of(v).into());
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
    let n = exec(db, &format!("UPDATE product_category SET {} WHERE id = $1", sets.join(", ")), params).await?;
    if n == 0 {
        return Err(DbError::Catalog("category not found".into()));
    }
    Ok(())
}

/// Delete a category subtree (Django collector deletes descendants):
/// products `SET NULL`, translations + subtree rows removed, MPTT gap closed.
pub async fn delete_category(db: &DatabaseConnection, id: i32) -> Result<()> {
    let txn = db.begin().await.map_err(DbError::SeaOrm)?;
    let st = Statement::from_sql_and_values(
        sea_orm::DatabaseBackend::Postgres,
        "SELECT tree_id, lft, rght FROM product_category WHERE id = $1",
        [id.into()],
    );
    let r = txn.query_one(st).await.map_err(DbError::SeaOrm)?.ok_or_else(|| DbError::Catalog("category not found".into()))?;
    let (t, l, rr): (i32, i32, i32) = (
        r.try_get("", "tree_id").map_err(DbError::SeaOrm)?,
        r.try_get("", "lft").map_err(DbError::SeaOrm)?,
        r.try_get("", "rght").map_err(DbError::SeaOrm)?,
    );
    let width = rr - l + 1;
    exec(&txn, "UPDATE product_product SET category_id = NULL WHERE category_id IN (SELECT id FROM product_category WHERE tree_id = $1 AND lft BETWEEN $2 AND $3)", vec![t.into(), l.into(), rr.into()]).await?;
    exec(&txn, "DELETE FROM product_categorytranslation WHERE category_id IN (SELECT id FROM product_category WHERE tree_id = $1 AND lft BETWEEN $2 AND $3)", vec![t.into(), l.into(), rr.into()]).await?;
    exec(&txn, "DELETE FROM product_category WHERE tree_id = $1 AND lft BETWEEN $2 AND $3", vec![t.into(), l.into(), rr.into()]).await?;
    exec(&txn, "UPDATE product_category SET lft = lft - $2 WHERE tree_id = $1 AND lft > $3", vec![t.into(), width.into(), rr.into()]).await?;
    exec(&txn, "UPDATE product_category SET rght = rght - $2 WHERE tree_id = $1 AND rght > $3", vec![t.into(), width.into(), rr.into()]).await?;
    txn.commit().await.map_err(DbError::SeaOrm)?;
    Ok(())
}

pub async fn bulk_delete_categories(db: &DatabaseConnection, ids: &[i32]) -> Result<i32> {
    let mut n = 0;
    for id in ids {
        if delete_category(db, *id).await.is_ok() {
            n += 1;
        }
    }
    Ok(n)
}
