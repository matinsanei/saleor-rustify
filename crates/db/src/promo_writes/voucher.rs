//! Voucher lifecycle, catalogue assignments, and code management.

use chrono::Utc;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, ConnectionTrait, EntityTrait, QueryFilter, Set,
    TransactionTrait,
};
use uuid::Uuid;

use super::common::{fail, ChannelListingInput};
use crate::{
    entities::{
        discount_voucher, discount_voucher_categories, discount_voucher_collections,
        discount_voucher_products, discount_voucher_variants, discount_vouchercode,
        discount_voucherchannellisting,
    },
    DbError, Result,
};

#[derive(Default, Clone)]
pub struct NewVoucher {
    pub name: Option<String>,
    pub voucher_type: String,
    pub discount_value_type: String,
    pub products: Vec<i32>,
    pub variants: Vec<i32>,
    pub categories: Vec<i32>,
    pub collections: Vec<i32>,
    pub min_items: Option<i32>,
    pub countries: Vec<String>,
    pub apply_once_per_order: bool,
    pub apply_once_per_customer: bool,
    pub only_for_staff: bool,
    pub single_use: bool,
    pub usage_limit: Option<i32>,
    pub start: chrono::DateTime<Utc>,
    pub end: Option<chrono::DateTime<Utc>>,
    pub codes: Vec<String>,
    pub listings: Vec<ChannelListingInput>,
    pub external_reference: Option<String>,
}

async fn catalogue_links(
    txn: &impl ConnectionTrait,
    voucher_id: i32,
    products: &[i32],
    variants: &[i32],
    categories: &[i32],
    collections: &[i32],
) -> Result<()> {
    for p in products {
        discount_voucher_products::ActiveModel {
            voucher_id: Set(voucher_id),
            product_id: Set(*p),
            ..Default::default()
        }
        .insert(txn)
        .await
        .map_err(DbError::SeaOrm)?;
    }
    for v in variants {
        discount_voucher_variants::ActiveModel {
            voucher_id: Set(voucher_id),
            productvariant_id: Set(*v),
            ..Default::default()
        }
        .insert(txn)
        .await
        .map_err(DbError::SeaOrm)?;
    }
    for c in categories {
        discount_voucher_categories::ActiveModel {
            voucher_id: Set(voucher_id),
            category_id: Set(*c),
            ..Default::default()
        }
        .insert(txn)
        .await
        .map_err(DbError::SeaOrm)?;
    }
    for c in collections {
        discount_voucher_collections::ActiveModel {
            voucher_id: Set(voucher_id),
            collection_id: Set(*c),
            ..Default::default()
        }
        .insert(txn)
        .await
        .map_err(DbError::SeaOrm)?;
    }
    Ok(())
}

async fn add_codes(
    txn: &impl ConnectionTrait,
    voucher_id: i32,
    codes: &[String],
    _currency: &str,
) -> Result<()> {
    for code in codes {
        let code = code.trim();
        if code.is_empty() {
            continue;
        }
        let exists = discount_vouchercode::Entity::find()
            .filter(discount_vouchercode::Column::Code.eq(code))
            .one(txn)
            .await?
            .is_some();
        if exists {
            return Err(fail(format!("voucher code {code} already exists")));
        }
        discount_vouchercode::ActiveModel {
            id: Set(Uuid::new_v4()),
            code: Set(code.to_string()),
            voucher_id: Set(voucher_id),
            is_active: Set(true),
            used: Set(0),
            created_at: Set(Utc::now().into()),
            ..Default::default()
        }
        .insert(txn)
        .await
        .map_err(DbError::SeaOrm)?;
    }
    Ok(())
}

/// Create a voucher with catalogue, codes and listings (Django `voucherCreate`).
pub async fn create_voucher(
    db: &sea_orm::DatabaseConnection,
    v: &NewVoucher,
    currency: &str,
) -> Result<i32> {
    if v.codes.iter().all(|c| c.trim().is_empty()) {
        return Err(fail("at least one voucher code is required"));
    }
    if let Some(e) = v.end {
        if e < v.start {
            return Err(fail("end date cannot precede start date"));
        }
    }
    let txn = db.begin().await?;
    let row = discount_voucher::ActiveModel {
        r#type: Set(v.voucher_type.clone()),
        name: Set(v.name.clone()),
        usage_limit: Set(v.usage_limit),
        start_date: Set(v.start.into()),
        end_date: Set(v.end.map(|d| d.into())),
        discount_value_type: Set(v.discount_value_type.clone()),
        apply_once_per_order: Set(v.apply_once_per_order),
        countries: Set(v.countries.join(",")),
        min_checkout_items_quantity: Set(v.min_items),
        apply_once_per_customer: Set(v.apply_once_per_customer),
        only_for_staff: Set(v.only_for_staff),
        single_use: Set(v.single_use),
        external_reference: Set(v.external_reference.clone()),
        ..Default::default()
    }
    .insert(&txn)
    .await
    .map_err(DbError::SeaOrm)?;
    catalogue_links(&txn, row.id, &v.products, &v.variants, &v.categories, &v.collections).await?;
    add_codes(&txn, row.id, &v.codes, currency).await?;
    for l in &v.listings {
        discount_voucherchannellisting::ActiveModel {
            discount_value: Set(l.discount_value),
            currency: Set(currency.to_string()),
            min_spent_amount: Set(l.min_spent),
            channel_id: Set(l.channel_id),
            voucher_id: Set(row.id),
            ..Default::default()
        }
        .insert(&txn)
        .await
        .map_err(DbError::SeaOrm)?;
    }
    txn.commit().await?;
    Ok(row.id)
}

#[derive(Default)]
pub struct UpdateVoucher {
    pub name: Option<Option<String>>,
    pub discount_value_type: Option<String>,
    pub usage_limit: Option<Option<i32>>,
    pub start: Option<chrono::DateTime<Utc>>,
    pub end: Option<Option<chrono::DateTime<Utc>>>,
    pub min_items: Option<Option<i32>>,
    pub countries: Option<Vec<String>>,
    pub apply_once_per_order: Option<bool>,
    pub apply_once_per_customer: Option<bool>,
    pub only_for_staff: Option<bool>,
    pub single_use: Option<bool>,
    pub add_codes: Vec<String>,
    pub external_reference: Option<Option<String>>,
}

/// Update voucher header + append codes (Django `voucherUpdate`; catalogue
/// edits ride the catalogues mutations, listings ride channel-listing).
pub async fn update_voucher(
    db: &sea_orm::DatabaseConnection,
    id: i32,
    upd: &UpdateVoucher,
    currency: &str,
) -> Result<()> {
    let txn = db.begin().await?;
    let v = discount_voucher::Entity::find_by_id(id)
        .one(&txn)
        .await?
        .ok_or_else(|| fail(format!("voucher {id} not found")))?;
    let mut am: discount_voucher::ActiveModel = v.into();
    if let Some(n) = upd.name.clone() {
        am.name = Set(n);
    }
    if let Some(t) = upd.discount_value_type.clone() {
        am.discount_value_type = Set(t);
    }
    if let Some(u) = upd.usage_limit {
        am.usage_limit = Set(u);
    }
    if let Some(s) = upd.start {
        am.start_date = Set(s.into());
    }
    if let Some(e) = upd.end {
        am.end_date = Set(e.map(|d| d.into()));
    }
    if let Some(m) = upd.min_items {
        am.min_checkout_items_quantity = Set(m);
    }
    if let Some(c) = upd.countries.clone() {
        am.countries = Set(c.join(","));
    }
    if let Some(x) = upd.apply_once_per_order {
        am.apply_once_per_order = Set(x);
    }
    if let Some(x) = upd.apply_once_per_customer {
        am.apply_once_per_customer = Set(x);
    }
    if let Some(x) = upd.only_for_staff {
        am.only_for_staff = Set(x);
    }
    if let Some(x) = upd.single_use {
        am.single_use = Set(x);
    }
    if let Some(ext) = upd.external_reference.clone() {
        am.external_reference = Set(ext);
    }
    am.update(&txn).await?;
    add_codes(&txn, id, &upd.add_codes, currency).await?;
    txn.commit().await?;
    Ok(())
}

/// Delete a voucher with catalogue, listings and codes (Django `voucherDelete`).
pub async fn delete_voucher(db: &sea_orm::DatabaseConnection, id: i32) -> Result<()> {
    let txn = db.begin().await?;
    if discount_voucher::Entity::find_by_id(id).one(&txn).await?.is_none() {
        return Err(fail(format!("voucher {id} not found")));
    }
    discount_voucher_products::Entity::delete_many()
        .filter(discount_voucher_products::Column::VoucherId.eq(id))
        .exec(&txn)
        .await?;
    discount_voucher_variants::Entity::delete_many()
        .filter(discount_voucher_variants::Column::VoucherId.eq(id))
        .exec(&txn)
        .await?;
    discount_voucher_categories::Entity::delete_many()
        .filter(discount_voucher_categories::Column::VoucherId.eq(id))
        .exec(&txn)
        .await?;
    discount_voucher_collections::Entity::delete_many()
        .filter(discount_voucher_collections::Column::VoucherId.eq(id))
        .exec(&txn)
        .await?;
    discount_voucherchannellisting::Entity::delete_many()
        .filter(discount_voucherchannellisting::Column::VoucherId.eq(id))
        .exec(&txn)
        .await?;
    discount_vouchercode::Entity::delete_many()
        .filter(discount_vouchercode::Column::VoucherId.eq(id))
        .exec(&txn)
        .await?;
    if let Some(v) = discount_voucher::Entity::find_by_id(id).one(&txn).await? {
        let am: discount_voucher::ActiveModel = v.into();
        am.delete(&txn).await?;
    }
    txn.commit().await?;
    Ok(())
}

/// Add/remove catalogue rows (Django `voucherCataloguesAdd/Remove`).
#[allow(clippy::too_many_arguments)]
pub async fn voucher_catalogues(
    db: &sea_orm::DatabaseConnection,
    voucher_id: i32,
    add: bool,
    products: &[i32],
    variants: &[i32],
    categories: &[i32],
    collections: &[i32],
) -> Result<()> {
    let txn = db.begin().await?;
    if discount_voucher::Entity::find_by_id(voucher_id).one(&txn).await?.is_none() {
        return Err(fail(format!("voucher {voucher_id} not found")));
    }
    if add {
        catalogue_links(&txn, voucher_id, products, variants, categories, collections).await?;
    } else {
        if !products.is_empty() {
            discount_voucher_products::Entity::delete_many()
                .filter(discount_voucher_products::Column::VoucherId.eq(voucher_id))
                .filter(discount_voucher_products::Column::ProductId.is_in(products.to_vec()))
                .exec(&txn)
                .await?;
        }
        if !variants.is_empty() {
            discount_voucher_variants::Entity::delete_many()
                .filter(discount_voucher_variants::Column::VoucherId.eq(voucher_id))
                .filter(discount_voucher_variants::Column::ProductvariantId.is_in(variants.to_vec()))
                .exec(&txn)
                .await?;
        }
        if !categories.is_empty() {
            discount_voucher_categories::Entity::delete_many()
                .filter(discount_voucher_categories::Column::VoucherId.eq(voucher_id))
                .filter(discount_voucher_categories::Column::CategoryId.is_in(categories.to_vec()))
                .exec(&txn)
                .await?;
        }
        if !collections.is_empty() {
            discount_voucher_collections::Entity::delete_many()
                .filter(discount_voucher_collections::Column::VoucherId.eq(voucher_id))
                .filter(discount_voucher_collections::Column::CollectionId.is_in(collections.to_vec()))
                .exec(&txn)
                .await?;
        }
    }
    txn.commit().await?;
    Ok(())
}

/// Channel listings add/remove (Django `voucherChannelListingUpdate`).
pub async fn voucher_channel_listings(
    db: &sea_orm::DatabaseConnection,
    voucher_id: i32,
    add: &[ChannelListingInput],
    remove_channel_ids: &[i32],
    currency: &str,
) -> Result<()> {
    let txn = db.begin().await?;
    if discount_voucher::Entity::find_by_id(voucher_id).one(&txn).await?.is_none() {
        return Err(fail(format!("voucher {voucher_id} not found")));
    }
    for l in add {
        let existing = discount_voucherchannellisting::Entity::find()
            .filter(discount_voucherchannellisting::Column::VoucherId.eq(voucher_id))
            .filter(discount_voucherchannellisting::Column::ChannelId.eq(l.channel_id))
            .one(&txn)
            .await?;
        match existing {
            Some(row) => {
                let mut am: discount_voucherchannellisting::ActiveModel = row.into();
                am.discount_value = Set(l.discount_value);
                am.min_spent_amount = Set(l.min_spent);
                am.update(&txn).await?;
            }
            None => {
                discount_voucherchannellisting::ActiveModel {
                    discount_value: Set(l.discount_value),
                    currency: Set(currency.to_string()),
                    min_spent_amount: Set(l.min_spent),
                    channel_id: Set(l.channel_id),
                    voucher_id: Set(voucher_id),
                    ..Default::default()
                }
                .insert(&txn)
                .await?;
            }
        }
    }
    if !remove_channel_ids.is_empty() {
        discount_voucherchannellisting::Entity::delete_many()
            .filter(discount_voucherchannellisting::Column::VoucherId.eq(voucher_id))
            .filter(discount_voucherchannellisting::Column::ChannelId.is_in(remove_channel_ids.to_vec()))
            .exec(&txn)
            .await?;
    }
    txn.commit().await?;
    Ok(())
}

/// Bulk code delete by code-row ids (Django `voucherCodeBulkDelete`).
pub async fn delete_voucher_codes(db: &sea_orm::DatabaseConnection, ids: &[Uuid]) -> Result<i32> {
    let r = discount_vouchercode::Entity::delete_many()
        .filter(discount_vouchercode::Column::Id.is_in(ids.to_vec()))
        .exec(db)
        .await?;
    Ok(r.rows_affected as i32)
}

/// Bulk voucher delete (Django `voucherBulkDelete`): survivors commit.
pub async fn bulk_delete_vouchers(db: &sea_orm::DatabaseConnection, ids: &[i32]) -> Result<i32> {
    let mut n = 0;
    for id in ids {
        if delete_voucher(db, *id).await.is_ok() {
            n += 1;
        }
    }
    Ok(n)
}
