//! Customer address management, deduplication, and defaults.

use sea_orm::{
    ActiveModelTrait, ColumnTrait, ConnectionTrait, EntityTrait, QueryFilter, QuerySelect, Set,
};
use serde_json::json;

use super::common::fail;
use crate::{
    entities::{account_address, account_user, account_user_addresses},
    Result,
};

pub const MAX_USER_ADDRESSES: i64 = 100;

pub struct AddressInput {
    pub first_name: String,
    pub last_name: String,
    pub company_name: Option<String>,
    pub street_1: String,
    pub street_2: Option<String>,
    pub city: String,
    pub postal_code: String,
    pub country: String,
    pub country_area: Option<String>,
    pub city_area: Option<String>,
    pub phone: Option<String>,
}

fn addr_data(a: &account_address::Model) -> serde_json::Value {
    json!({
        "first_name": a.first_name, "last_name": a.last_name, "company_name": a.company_name,
        "street_address_1": a.street_address_1, "street_address_2": a.street_address_2,
        "city": a.city, "postal_code": a.postal_code, "country": a.country,
        "country_area": a.country_area, "city_area": a.city_area, "phone": a.phone,
    })
}

/// Create + link an address (Django `store_address_in_user_addresses`:
/// MAX 100 evict-oldest-non-default, dedupe by content).
pub async fn create_address(
    db: &impl ConnectionTrait,
    user_id: i32,
    input: &AddressInput,
) -> Result<i32> {
    if input.first_name.trim().is_empty() || input.street_1.trim().is_empty() || input.city.trim().is_empty() {
        return Err(fail("first name, street and city are required"));
    }
    let count: u64 = account_user_addresses::Entity::find()
        .select_only()
        .column(account_user_addresses::Column::AddressId)
        .filter(account_user_addresses::Column::UserId.eq(user_id))
        .into_tuple::<i32>()
        .all(db)
        .await?
        .len() as u64;
    if count >= MAX_USER_ADDRESSES as u64 {
        // Evict the oldest non-default address (Django `MAX_USER_ADDRESSES`).
        let rows: Vec<(i32,)> = db
            .query_all(sea_orm::Statement::from_sql_and_values(
                sea_orm::DatabaseBackend::Postgres,
                "SELECT ua.address_id FROM account_user_addresses ua \
                 JOIN account_address a ON a.id = ua.address_id \
                 WHERE ua.user_id = $1 AND NOT EXISTS \
                   (SELECT 1 FROM account_user u WHERE u.id = $1 \
                    AND (u.default_billing_address_id = ua.address_id \
                      OR u.default_shipping_address_id = ua.address_id)) \
                 ORDER BY ua.address_id LIMIT 1",
                [user_id.into()],
            ))
            .await?
            .iter()
            .map(|r| r.try_get::<i32>("", "address_id").map(|a| (a,)))
            .collect::<std::result::Result<_, _>>()?;
        if let Some((evict,)) = rows.first() {
            delete_address(db, user_id, *evict).await?;
        } else {
            return Err(fail("address book is full"));
        }
    }
    let id = account_address::ActiveModel {
        first_name: Set(input.first_name.clone()),
        last_name: Set(input.last_name.clone()),
        company_name: Set(input.company_name.clone().unwrap_or_default()),
        street_address_1: Set(input.street_1.clone()),
        street_address_2: Set(input.street_2.clone().unwrap_or_default()),
        city: Set(input.city.clone()),
        postal_code: Set(input.postal_code.clone()),
        country: Set(input.country.clone()),
        country_area: Set(input.country_area.clone().unwrap_or_default()),
        city_area: Set(input.city_area.clone().unwrap_or_default()),
        phone: Set(input.phone.clone().unwrap_or_default()),
        metadata: Set(json!({})),
        private_metadata: Set(json!({})),
        validation_skipped: Set(false),
        ..Default::default()
    }
    .insert(db)
    .await?
    .id;
    // Dedupe: link only if no identical address already linked.
    let data = addr_data(
        &account_address::Entity::find_by_id(id).one(db).await?.ok_or_else(|| fail("address vanished"))?,
    );
    let linked: Vec<i32> = account_user_addresses::Entity::find()
        .select_only()
        .column(account_user_addresses::Column::AddressId)
        .filter(account_user_addresses::Column::UserId.eq(user_id))
        .into_tuple::<i32>()
        .all(db)
        .await?;
    for aid in linked {
        if let Some(a) = account_address::Entity::find_by_id(aid).one(db).await? {
            if addr_data(&a) == data {
                account_address::Entity::delete_by_id(id).exec(db).await?;
                return Ok(aid);
            }
        }
    }
    account_user_addresses::ActiveModel {
        user_id: Set(user_id),
        address_id: Set(id),
        ..Default::default()
    }
    .insert(db)
    .await?;
    Ok(id)
}

async fn user_owns(db: &impl ConnectionTrait, user_id: i32, addr_id: i32) -> Result<bool> {
    Ok(account_user_addresses::Entity::find()
        .select_only()
        .column(account_user_addresses::Column::AddressId)
        .filter(account_user_addresses::Column::UserId.eq(user_id))
        .filter(account_user_addresses::Column::AddressId.eq(addr_id))
        .into_tuple::<i32>()
        .one(db)
        .await?
        .is_some())
}

#[derive(Debug, Default)]
pub struct AddressPatch {
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub company_name: Option<String>,
    pub street_1: Option<String>,
    pub street_2: Option<String>,
    pub city: Option<String>,
    pub postal_code: Option<String>,
    pub country: Option<String>,
    pub country_area: Option<String>,
    pub city_area: Option<String>,
    pub phone: Option<String>,
}

pub async fn update_address(
    db: &impl ConnectionTrait,
    user_id: i32,
    addr_id: i32,
    patch: &AddressPatch,
) -> Result<()> {
    if !user_owns(db, user_id, addr_id).await? {
        return Err(fail("address does not belong to this user"));
    }
    let Some(m) = account_address::Entity::find_by_id(addr_id).one(db).await? else {
        return Err(fail("address not found"));
    };
    let mut am: account_address::ActiveModel = m.into();
    macro_rules! opt {
        ($f:ident, $v:expr) => {
            if let Some(v) = $v {
                am.$f = Set(v.clone());
            }
        };
    }
    opt!(first_name, patch.first_name.as_ref());
    opt!(last_name, patch.last_name.as_ref());
    opt!(company_name, patch.company_name.as_ref());
    opt!(street_address_1, patch.street_1.as_ref());
    opt!(street_address_2, patch.street_2.as_ref());
    opt!(city, patch.city.as_ref());
    opt!(postal_code, patch.postal_code.as_ref());
    opt!(country, patch.country.as_ref());
    opt!(country_area, patch.country_area.as_ref());
    opt!(city_area, patch.city_area.as_ref());
    opt!(phone, patch.phone.as_ref());
    am.update(db).await?;
    Ok(())
}

/// Unlink (+ clear defaults, delete if orphaned).
pub async fn delete_address(db: &impl ConnectionTrait, user_id: i32, addr_id: i32) -> Result<()> {
    if !user_owns(db, user_id, addr_id).await? {
        return Err(fail("address does not belong to this user"));
    }
    account_user_addresses::Entity::delete_many()
        .filter(account_user_addresses::Column::UserId.eq(user_id))
        .filter(account_user_addresses::Column::AddressId.eq(addr_id))
        .exec(db)
        .await?;
    if let Some(u) = account_user::Entity::find_by_id(user_id).one(db).await? {
        let mut am: account_user::ActiveModel = u.into();
        let mut touched = false;
        if am.default_billing_address_id.clone().unwrap() == Some(addr_id) {
            am.default_billing_address_id = Set(None);
            touched = true;
        }
        if am.default_shipping_address_id.clone().unwrap() == Some(addr_id) {
            am.default_shipping_address_id = Set(None);
            touched = true;
        }
        if touched {
            am.update(db).await?;
        }
    }
    let others: Option<i32> = account_user_addresses::Entity::find()
        .select_only()
        .column(account_user_addresses::Column::UserId)
        .filter(account_user_addresses::Column::AddressId.eq(addr_id))
        .into_tuple::<i32>()
        .one(db)
        .await?;
    if others.is_none() {
        account_address::Entity::delete_by_id(addr_id).exec(db).await?;
    }
    Ok(())
}

#[derive(Debug, Clone, Copy)]
pub enum DefaultKind {
    Shipping,
    Billing,
}

pub async fn set_default_address(
    db: &impl ConnectionTrait,
    user_id: i32,
    kind: DefaultKind,
    addr_id: i32,
) -> Result<()> {
    if !user_owns(db, user_id, addr_id).await? {
        return Err(fail("address does not belong to this user"));
    }
    let Some(u) = account_user::Entity::find_by_id(user_id).one(db).await? else {
        return Err(fail("user not found"));
    };
    let mut am: account_user::ActiveModel = u.into();
    match kind {
        DefaultKind::Shipping => am.default_shipping_address_id = Set(Some(addr_id)),
        DefaultKind::Billing => am.default_billing_address_id = Set(Some(addr_id)),
    }
    am.update(db).await?;
    Ok(())
}
