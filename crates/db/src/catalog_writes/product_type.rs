//! Product type writes and attribute bindings.

use sea_orm::{
    ActiveModelTrait, ColumnTrait, DatabaseConnection, EntityTrait, PaginatorTrait, QueryFilter,
    Set, TransactionTrait,
};
use serde_json::json;

use crate::{DbError, Result};

/// Create a product type with attribute links (Django `productTypeCreate`).
#[allow(clippy::too_many_arguments)]
pub async fn create_product_type(
    db: &DatabaseConnection,
    name: Option<String>,
    slug: Option<String>,
    kind: &str,
    has_variants: bool,
    is_shipping_required: bool,
    is_digital: bool,
    weight_kg: Option<f64>,
    product_attributes: &[i32],
    variant_attributes: &[i32],
) -> Result<i32> {
    use crate::entities::{
        attribute_attributeproduct, attribute_attributevariant, product_producttype,
    };
    let name = name.map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).ok_or_else(|| DbError::Catalog("name is required".into()))?;
    let slug = slug.map(|s| crate::attribute_writes::slugify(&s)).filter(|s| !s.is_empty()).unwrap_or_else(|| crate::attribute_writes::slugify(&name));
    if kind != "normal" && kind != "gift_card" {
        return Err(DbError::Catalog("kind must be normal or gift_card".into()));
    }
    let txn = db.begin().await?;
    if product_producttype::Entity::find()
        .filter(product_producttype::Column::Slug.eq(&slug))
        .one(&txn)
        .await?
        .is_some()
    {
        return Err(DbError::Catalog("product type with this slug already exists".into()));
    }
    let row = product_producttype::ActiveModel {
        name: Set(name),
        has_variants: Set(has_variants),
        is_shipping_required: Set(is_shipping_required),
        weight: Set(weight_kg.unwrap_or(0.0)),
        is_digital: Set(is_digital),
        slug: Set(slug),
        kind: Set(kind.to_string()),
        metadata: Set(json!({})),
        private_metadata: Set(json!({})),
        ..Default::default()
    }
    .insert(&txn)
    .await?;
    for (i, aid) in product_attributes.iter().enumerate() {
        attribute_attributeproduct::ActiveModel {
            sort_order: Set(Some(i as i32)),
            attribute_id: Set(*aid),
            product_type_id: Set(row.id),
            ..Default::default()
        }
        .insert(&txn)
        .await?;
    }
    for (i, aid) in variant_attributes.iter().enumerate() {
        attribute_attributevariant::ActiveModel {
            sort_order: Set(Some(i as i32)),
            attribute_id: Set(*aid),
            product_type_id: Set(row.id),
            variant_selection: Set(false),
            ..Default::default()
        }
        .insert(&txn)
        .await?;
    }
    txn.commit().await?;
    Ok(row.id)
}

/// Update a product type incl. attribute links (Django `productTypeUpdate`).
#[allow(clippy::too_many_arguments)]
pub async fn update_product_type(
    db: &DatabaseConnection,
    id: i32,
    name: Option<String>,
    slug: Option<String>,
    is_shipping_required: Option<bool>,
    is_digital: Option<bool>,
    weight_kg: Option<f64>,
    product_attributes: Option<Vec<i32>>,
    variant_attributes: Option<Vec<i32>>,
) -> Result<()> {
    use crate::entities::{
        attribute_attributeproduct, attribute_attributevariant, product_producttype,
    };
    let txn = db.begin().await?;
    let pt = product_producttype::Entity::find_by_id(id)
        .one(&txn)
        .await?
        .ok_or_else(|| DbError::Catalog(format!("product type {id} not found")))?;
    let mut am: product_producttype::ActiveModel = pt.into();
    if let Some(n) = name {
        if n.trim().is_empty() {
            return Err(DbError::Catalog("name cannot be empty".into()));
        }
        am.name = Set(n.trim().to_string());
    }
    if let Some(s) = slug {
        let s = crate::attribute_writes::slugify(&s);
        if s.is_empty() {
            return Err(DbError::Catalog("slug cannot be empty".into()));
        }
        am.slug = Set(s);
    }
    if let Some(x) = is_shipping_required {
        am.is_shipping_required = Set(x);
    }
    if let Some(x) = is_digital {
        am.is_digital = Set(x);
    }
    if let Some(w) = weight_kg {
        am.weight = Set(w);
    }
    am.update(&txn).await?;
    if let Some(attrs) = product_attributes {
        attribute_attributeproduct::Entity::delete_many()
            .filter(attribute_attributeproduct::Column::ProductTypeId.eq(id))
            .exec(&txn)
            .await?;
        for (i, aid) in attrs.iter().enumerate() {
            attribute_attributeproduct::ActiveModel {
                sort_order: Set(Some(i as i32)),
                attribute_id: Set(*aid),
                product_type_id: Set(id),
                ..Default::default()
            }
            .insert(&txn)
            .await?;
        }
    }
    if let Some(attrs) = variant_attributes {
        attribute_attributevariant::Entity::delete_many()
            .filter(attribute_attributevariant::Column::ProductTypeId.eq(id))
            .exec(&txn)
            .await?;
        for (i, aid) in attrs.iter().enumerate() {
            attribute_attributevariant::ActiveModel {
                sort_order: Set(Some(i as i32)),
                attribute_id: Set(*aid),
                product_type_id: Set(id),
                variant_selection: Set(false),
                ..Default::default()
            }
            .insert(&txn)
            .await?;
        }
    }
    txn.commit().await?;
    Ok(())
}

/// Delete a product type (Django `productTypeDelete`): products block.
pub async fn delete_product_type(db: &DatabaseConnection, id: i32) -> Result<()> {
    use crate::entities::{
        attribute_attributeproduct, attribute_attributevariant, product_product,
        product_producttype,
    };
    let txn = db.begin().await?;
    if product_producttype::Entity::find_by_id(id).one(&txn).await?.is_none() {
        return Err(DbError::Catalog(format!("product type {id} not found")));
    }
    let n = product_product::Entity::find()
        .filter(product_product::Column::ProductTypeId.eq(id))
        .count(&txn)
        .await?;
    if n > 0 {
        return Err(DbError::Catalog("product type with products cannot be deleted".into()));
    }
    attribute_attributeproduct::Entity::delete_many()
        .filter(attribute_attributeproduct::Column::ProductTypeId.eq(id))
        .exec(&txn)
        .await?;
    attribute_attributevariant::Entity::delete_many()
        .filter(attribute_attributevariant::Column::ProductTypeId.eq(id))
        .exec(&txn)
        .await?;
    if let Some(pt) = product_producttype::Entity::find_by_id(id).one(&txn).await? {
        let am: product_producttype::ActiveModel = pt.into();
        am.delete(&txn).await?;
    }
    txn.commit().await?;
    Ok(())
}

/// Reorder a type's attributes (Django `productTypeReorderAttributes`).
pub async fn reorder_type_attributes(
    db: &DatabaseConnection,
    product_type_id: i32,
    variant_scope: bool,
    moves: &[(i32, i32)],
) -> Result<()> {
    use crate::entities::{attribute_attributeproduct, attribute_attributevariant};
    let txn = db.begin().await?;
    for (attr_id, sort) in moves {
        if variant_scope {
            if let Some(link) = attribute_attributevariant::Entity::find()
                .filter(attribute_attributevariant::Column::ProductTypeId.eq(product_type_id))
                .filter(attribute_attributevariant::Column::AttributeId.eq(*attr_id))
                .one(&txn)
                .await?
            {
                let mut am: attribute_attributevariant::ActiveModel = link.into();
                am.sort_order = Set(Some(*sort));
                am.update(&txn).await?;
            }
        } else if let Some(link) = attribute_attributeproduct::Entity::find()
            .filter(attribute_attributeproduct::Column::ProductTypeId.eq(product_type_id))
            .filter(attribute_attributeproduct::Column::AttributeId.eq(*attr_id))
            .one(&txn)
            .await?
        {
            let mut am: attribute_attributeproduct::ActiveModel = link.into();
            am.sort_order = Set(Some(*sort));
            am.update(&txn).await?;
        }
    }
    txn.commit().await?;
    Ok(())
}

pub async fn bulk_delete_product_types(db: &DatabaseConnection, ids: &[i32]) -> Result<i32> {
    let mut n = 0;
    for id in ids {
        if delete_product_type(db, *id).await.is_ok() {
            n += 1;
        }
    }
    Ok(n)
}
