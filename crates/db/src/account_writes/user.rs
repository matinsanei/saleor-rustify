//! Staff and customer user CRUD, activation, passwords, and lifecycles.

use chrono::Utc;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, ConnectionTrait, DatabaseConnection, EntityTrait,
    QueryFilter, QuerySelect, Set, TransactionTrait,
};
use serde_json::json;
use uuid::Uuid;

use super::common::{
    email_taken, fail, identity, in_scope, manageable_after_removal, new_token_key, set_grants,
};
use super::event::log_event;
use crate::{
    entities::{
        account_address, account_customerevent, account_user, account_user_addresses,
    },
    Result,
};

pub struct NewUser {
    pub email: String,
    pub first_name: String,
    pub last_name: String,
    pub is_active: bool,
    pub note: Option<String>,
    pub language_code: Option<String>,
    pub group_ids: Vec<i32>,
    pub permissions: Vec<String>,
    pub metadata: Option<serde_json::Value>,
    pub private_metadata: Option<serde_json::Value>,
    pub external_reference: Option<String>,
    pub customer_type_id: Option<i32>,
    pub is_confirmed: bool,
}

/// Merge incoming metadata keys over the stored object (Django
/// `update_metadata`: key-wise merge, never a wipe).
fn merge_meta(cur: &serde_json::Value, upd: &Option<serde_json::Value>) -> Option<serde_json::Value> {
    let upd = upd.as_ref()?;
    let mut base = cur.as_object().cloned().unwrap_or_default();
    if let Some(u) = upd.as_object() {
        for (k, v) in u {
            base.insert(k.clone(), v.clone());
        }
    }
    Some(serde_json::Value::Object(base))
}

/// Create a staff user (Django `StaffCreate`: forces `is_staff`, random
/// unusable password — login only after `setPassword`; out-of-scope users
/// rejected for non-superusers).
pub async fn create_staff(
    db: &DatabaseConnection,
    req_id: i32,
    input: &NewUser,
) -> Result<i32> {
    let email = input.email.trim().to_lowercase();
    if email.is_empty() || !email.contains('@') {
        return Err(fail("valid email is required"));
    }
    if email_taken(db, &email, None).await? {
        return Err(fail("a user with this email already exists"));
    }
    let txn = db.begin().await?;
    // Unusable password marker (Django `set_unusable_password`): the hash
    // can never verify, so the account is login-dead until setPassword.
    let unusable = format!("!{}", Uuid::new_v4());
    let id = account_user::ActiveModel {
        email: Set(email.clone()),
        first_name: Set(input.first_name.clone()),
        last_name: Set(input.last_name.clone()),
        is_staff: Set(true),
        is_active: Set(input.is_active),
        is_confirmed: Set(input.is_confirmed),
        is_superuser: Set(false),
        password: Set(unusable),
        note: Set(input.note.clone()),
        language_code: Set(input.language_code.clone().unwrap_or_else(|| "en".into())),
        jwt_token_key: Set(new_token_key()),
        uuid: Set(Uuid::new_v4()),
        date_joined: Set(Utc::now().into()),
        updated_at: Set(Utc::now().into()),
        // search_document is Django-FTS maintained (our search is pg_trgm);
        // empty is the honest default, never a fake index.
        search_document: Set(String::new()),
        metadata: Set(input.metadata.clone().unwrap_or(json!({}))),
        private_metadata: Set(input.private_metadata.clone().unwrap_or(json!({}))),
        external_reference: Set(input.external_reference.clone()),
        customer_type_id: Set(input.customer_type_id),
        ..Default::default()
    }
    .insert(&txn)
    .await?
    .id;
    set_grants(&txn, id, &input.group_ids, &input.permissions).await?;
    if !in_scope(&txn, req_id, id).await? {
        txn.rollback().await?;
        return Err(fail("you cannot manage users with out-of-scope permissions"));
    }
    log_event(&txn, id, "account_created", None, json!({})).await?;
    txn.commit().await?;
    Ok(id)
}

/// Create a customer (Django `CustomerCreate`: `is_staff=False`, callers
/// with MANAGE_USERS only — enforced at GraphQL).
pub async fn create_customer(
    db: &DatabaseConnection,
    input: &NewUser,
) -> Result<i32> {
    let email = input.email.trim().to_lowercase();
    if email.is_empty() || !email.contains('@') {
        return Err(fail("valid email is required"));
    }
    if email_taken(db, &email, None).await? {
        return Err(fail("a user with this email already exists"));
    }
    let txn = db.begin().await?;
    let unusable = format!("!{}", Uuid::new_v4());
    let id = account_user::ActiveModel {
        email: Set(email),
        first_name: Set(input.first_name.clone()),
        last_name: Set(input.last_name.clone()),
        is_staff: Set(false),
        is_active: Set(input.is_active),
        is_confirmed: Set(input.is_confirmed),
        is_superuser: Set(false),
        password: Set(unusable),
        note: Set(input.note.clone()),
        language_code: Set(input.language_code.clone().unwrap_or_else(|| "en".into())),
        jwt_token_key: Set(new_token_key()),
        uuid: Set(Uuid::new_v4()),
        date_joined: Set(Utc::now().into()),
        updated_at: Set(Utc::now().into()),
        // search_document is Django-FTS maintained (our search is pg_trgm);
        // empty is the honest default, never a fake index.
        search_document: Set(String::new()),
        metadata: Set(input.metadata.clone().unwrap_or(json!({}))),
        private_metadata: Set(input.private_metadata.clone().unwrap_or(json!({}))),
        external_reference: Set(input.external_reference.clone()),
        customer_type_id: Set(input.customer_type_id),
        ..Default::default()
    }
    .insert(&txn)
    .await?
    .id;
    set_grants(&txn, id, &input.group_ids, &input.permissions).await?;
    log_event(&txn, id, "account_created", None, json!({})).await?;
    txn.commit().await?;
    Ok(id)
}

#[derive(Debug, Default)]
pub struct UserPatch {
    pub email: Option<String>,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub is_active: Option<bool>,
    pub note: Option<String>,
    pub language_code: Option<String>,
    pub group_ids: Option<Vec<i32>>,
    pub permissions: Option<Vec<String>>,
    pub metadata: Option<serde_json::Value>,
    pub private_metadata: Option<serde_json::Value>,
    pub external_reference: Option<String>,
    pub customer_type_id: Option<i32>,
    pub is_confirmed: Option<bool>,
}

/// Update a user with Django's guards. `staff_scope` selects the mutation
/// family: staff updates refuse non-staff targets and vice versa.
pub async fn update_user(
    db: &DatabaseConnection,
    req_id: i32,
    target_id: i32,
    staff_scope: bool,
    patch: &UserPatch,
) -> Result<()> {
    let txn = db.begin().await?;
    let tgt = identity(&txn, target_id).await?.ok_or_else(|| fail("user not found"))?;
    if tgt.is_staff != staff_scope {
        txn.rollback().await?;
        return Err(fail(if staff_scope {
            "cannot manage a non-staff user here"
        } else {
            "cannot manage a staff account here"
        }));
    }
    if let Some(false) = patch.is_active {
        if target_id == req_id {
            txn.rollback().await?;
            return Err(fail("you cannot deactivate your own account"));
        }
        if tgt.is_superuser {
            txn.rollback().await?;
            return Err(fail("you cannot deactivate a superuser account"));
        }
        if !manageable_after_removal(&txn, Some(target_id)).await? {
            txn.rollback().await?;
            return Err(fail("at least one active staff member with manage_staff must remain"));
        }
    }
    let m = account_user::Entity::find_by_id(target_id).one(&txn).await?.ok_or_else(|| fail("user not found"))?;
    // Capture metadata BEFORE the move into ActiveModel (merge below).
    let cur_md = serde_json::to_value(&m.metadata).unwrap_or(json!({}));
    let cur_pmd = serde_json::to_value(&m.private_metadata).unwrap_or(json!({}));
    {
        let mut am: account_user::ActiveModel = m.into();
        if let Some(e) = patch.email.as_ref() {
            let email = e.trim().to_lowercase();
            if email_taken(&txn, &email, Some(target_id)).await? {
                txn.rollback().await?;
                return Err(fail("a user with this email already exists"));
            }
            am.email = Set(email);
        }
        if let Some(v) = patch.first_name.as_ref() {
            am.first_name = Set(v.clone());
        }
        if let Some(v) = patch.last_name.as_ref() {
            am.last_name = Set(v.clone());
        }
        if let Some(v) = patch.is_active {
            am.is_active = Set(v);
        }
        if patch.note.is_some() {
            am.note = Set(patch.note.clone());
        }
        if let Some(v) = patch.language_code.as_ref() {
            am.language_code = Set(v.clone());
        }
        if patch.external_reference.is_some() {
            am.external_reference = Set(patch.external_reference.clone());
        }
        if patch.customer_type_id.is_some() {
            am.customer_type_id = Set(patch.customer_type_id);
        }
        if let Some(v) = patch.is_confirmed {
            am.is_confirmed = Set(v);
        }
        if patch.metadata.is_some() || patch.private_metadata.is_some() {
            if let Some(merged) = merge_meta(&cur_md, &patch.metadata) {
                am.metadata = Set(merged);
            }
            if let Some(merged) = merge_meta(&cur_pmd, &patch.private_metadata) {
                am.private_metadata = Set(merged);
            }
        }
        am.updated_at = Set(Utc::now().into());
        am.update(&txn).await?;
    }
    if patch.group_ids.is_some() || patch.permissions.is_some() {
        set_grants(
            &txn,
            target_id,
            patch.group_ids.as_deref().unwrap_or(&[]),
            patch.permissions.as_deref().unwrap_or(&[]),
        )
        .await?;
        if !in_scope(&txn, req_id, target_id).await? {
            txn.rollback().await?;
            return Err(fail("you cannot manage users with out-of-scope permissions"));
        }
        if !manageable_after_removal(&txn, None).await? {
            txn.rollback().await?;
            return Err(fail("at least one active staff member with manage_staff must remain"));
        }
    }
    txn.commit().await?;
    Ok(())
}

/// Hard-delete a user (Django collector order): customer events → address
/// links (+ orphan addresses) → group/permission links → gift-card guard →
/// the row. Gift cards assigned to the user PROTECT the delete (Django
/// `deactivate_assigned_gift_cards` requirement surfaces as an error).
pub async fn delete_user(
    db: &DatabaseConnection,
    req_id: i32,
    target_id: i32,
    staff_scope: bool,
) -> Result<()> {
    let txn = db.begin().await?;
    let tgt = identity(&txn, target_id).await?.ok_or_else(|| fail("user not found"))?;
    if target_id == req_id {
        txn.rollback().await?;
        return Err(fail("you cannot delete your own account"));
    }
    if tgt.is_superuser {
        txn.rollback().await?;
        return Err(fail("you cannot delete a superuser account"));
    }
    if tgt.is_staff != staff_scope {
        txn.rollback().await?;
        return Err(fail(if staff_scope {
            "cannot delete a non-staff user here"
        } else {
            "cannot delete a staff account here"
        }));
    }
    if !manageable_after_removal(&txn, Some(target_id)).await? {
        txn.rollback().await?;
        return Err(fail("at least one active staff member with manage_staff must remain"));
    }
    // Gift-card PROTECT (Django raises before the collector runs).
    let guarded: Vec<String> = crate::entities::giftcard_giftcard::Entity::find()
        .select_only()
        .column(crate::entities::giftcard_giftcard::Column::Code)
        .filter(crate::entities::giftcard_giftcard::Column::AssignedToId.eq(target_id))
        .into_tuple::<String>()
        .all(&txn)
        .await?;
    if !guarded.is_empty() {
        txn.rollback().await?;
        return Err(fail(format!(
            "user has assigned gift cards ({}) — unassign them first",
            guarded.join(", ")
        )));
    }
    account_customerevent::Entity::delete_many()
        .filter(account_customerevent::Column::UserId.eq(target_id))
        .exec(&txn)
        .await?;
    hard_delete_collector(&txn, target_id).await?;
    txn.commit().await?;
    Ok(())
}

/// Django collector order shared by staff/customer/own deletes: address
/// links (+ orphan addresses) → group/permission links → the row.
async fn hard_delete_collector(db: &impl ConnectionTrait, target_id: i32) -> Result<()> {
    let addr_ids: Vec<i32> = account_user_addresses::Entity::find()
        .select_only()
        .column(account_user_addresses::Column::AddressId)
        .filter(account_user_addresses::Column::UserId.eq(target_id))
        .into_tuple::<i32>()
        .all(db)
        .await?;
    account_user_addresses::Entity::delete_many()
        .filter(account_user_addresses::Column::UserId.eq(target_id))
        .exec(db)
        .await?;
    for aid in addr_ids {
        let others: Option<i32> = account_user_addresses::Entity::find()
            .select_only()
            .column(account_user_addresses::Column::UserId)
            .filter(account_user_addresses::Column::AddressId.eq(aid))
            .into_tuple::<i32>()
            .one(db)
            .await?;
        if others.is_none() {
            account_address::Entity::delete_by_id(aid).exec(db).await?;
        }
    }
    use crate::entities::{account_user_groups, account_user_user_permissions};
    account_user_groups::Entity::delete_many()
        .filter(account_user_groups::Column::UserId.eq(target_id))
        .exec(db)
        .await?;
    account_user_user_permissions::Entity::delete_many()
        .filter(account_user_user_permissions::Column::UserId.eq(target_id))
        .exec(db)
        .await?;
    account_user::Entity::delete_by_id(target_id).exec(db).await?;
    Ok(())
}

/// Self-service account deletion (Django `AccountDelete`): own non-staff
/// accounts only, same gift-card PROTECT + collector as staff deletes.
pub async fn delete_own_account(db: &DatabaseConnection, user_id: i32) -> Result<()> {
    let txn = db.begin().await?;
    let tgt = identity(&txn, user_id).await?.ok_or_else(|| fail("user not found"))?;
    if tgt.is_staff || tgt.is_superuser {
        txn.rollback().await?;
        return Err(fail("staff accounts cannot be deleted here"));
    }
    let guarded: Vec<String> = crate::entities::giftcard_giftcard::Entity::find()
        .select_only()
        .column(crate::entities::giftcard_giftcard::Column::Code)
        .filter(crate::entities::giftcard_giftcard::Column::AssignedToId.eq(user_id))
        .into_tuple::<String>()
        .all(&txn)
        .await?;
    if !guarded.is_empty() {
        txn.rollback().await?;
        return Err(fail("unassign your gift cards before deleting the account"));
    }
    account_customerevent::Entity::delete_many()
        .filter(account_customerevent::Column::UserId.eq(user_id))
        .exec(&txn)
        .await?;
    hard_delete_collector(&txn, user_id).await?;
    txn.commit().await?;
    Ok(())
}

/// Bulk delete with per-row guards (Django collects per-object errors; a
/// guarded row never aborts the survivors). Returns deleted count.
pub async fn bulk_delete_users(
    db: &DatabaseConnection,
    req_id: i32,
    ids: &[i32],
    staff_scope: bool,
) -> Result<u64> {
    let mut n = 0;
    for id in ids {
        if delete_user(db, req_id, *id, staff_scope).await.is_ok() {
            n += 1;
        }
    }
    Ok(n)
}

/// Bulk activate/deactivate (Django `UserBulkSetActive` guards).
pub async fn bulk_set_active(
    db: &DatabaseConnection,
    req_id: i32,
    ids: &[i32],
    is_active: bool,
) -> Result<u64> {
    let mut n = 0;
    for id in ids {
        // Scope follows the target (staff rows via staff guards, the rest
        // via customer guards) — one guarded path per row, never mixed.
        let scope = identity(db, *id).await?.map(|i| i.is_staff);
        let Some(staff_scope) = scope else { continue };
        let patch = UserPatch { is_active: Some(is_active), ..Default::default() };
        if update_user(db, req_id, *id, staff_scope, &patch).await.is_ok() {
            n += 1;
        }
    }
    Ok(n)
}

/// Set a password + rotate `jwt_token_key` (kills access+refresh everywhere,
/// including leaked sessions — Django `set_password` + key rotation).
pub async fn set_password(db: &impl ConnectionTrait, user_id: i32, raw: &str) -> Result<()> {
    if raw.len() < 8 {
        return Err(fail("password must be at least 8 characters"));
    }
    let hash = saleor_rustify_core::auth::hash_password(raw);
    let Some(u) = account_user::Entity::find_by_id(user_id).one(db).await? else {
        return Err(fail("user not found"));
    };
    let mut am: account_user::ActiveModel = u.into();
    am.password = Set(hash);
    am.jwt_token_key = Set(new_token_key());
    am.updated_at = Set(Utc::now().into());
    am.update(db).await?;
    Ok(())
}

/// Rotate `jwt_token_key` (Django `tokensDeactivateAll`).
pub async fn rotate_key(db: &impl ConnectionTrait, user_id: i32) -> Result<()> {
    let Some(u) = account_user::Entity::find_by_id(user_id).one(db).await? else {
        return Err(fail("user not found"));
    };
    let mut am: account_user::ActiveModel = u.into();
    am.jwt_token_key = Set(new_token_key());
    am.update(db).await?;
    Ok(())
}

/// Confirm + activate (Django `confirmAccount`).
pub async fn confirm_user(db: &impl ConnectionTrait, user_id: i32) -> Result<()> {
    let Some(u) = account_user::Entity::find_by_id(user_id).one(db).await? else {
        return Err(fail("user not found"));
    };
    let mut am: account_user::ActiveModel = u.into();
    am.is_confirmed = Set(true);
    am.is_active = Set(true);
    am.update(db).await?;
    log_event(db, user_id, "account_activated", None, json!({})).await?;
    Ok(())
}

pub async fn bump_last_login(db: &impl ConnectionTrait, user_id: i32) -> Result<()> {
    if let Some(u) = account_user::Entity::find_by_id(user_id).one(db).await? {
        let mut am: account_user::ActiveModel = u.into();
        am.last_login = Set(Some(Utc::now().into()));
        am.update(db).await?;
    }
    Ok(())
}

/// Self-service email change (post token verification): uniqueness-checked
/// direct row update (staff-scope guards don't apply to one's own email).
pub async fn set_own_email(db: &impl ConnectionTrait, user_id: i32, new_email: &str) -> Result<()> {
    let email = new_email.trim().to_lowercase();
    if email.is_empty() || !email.contains('@') {
        return Err(fail("valid email is required"));
    }
    if email_taken(db, &email, Some(user_id)).await? {
        return Err(fail("a user with this email already exists"));
    }
    let Some(u) = account_user::Entity::find_by_id(user_id).one(db).await? else {
        return Err(fail("user not found"));
    };
    let mut am: account_user::ActiveModel = u.into();
    am.email = Set(email);
    am.updated_at = Set(Utc::now().into());
    am.update(db).await?;
    Ok(())
}
