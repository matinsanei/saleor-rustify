//! Common guards and helpers for account writes.

use sea_orm::{
    ActiveModelTrait, ColumnTrait, ConnectionTrait, EntityTrait, QueryFilter, QuerySelect, Set,
};

use crate::{
    auth,
    entities::{account_group, account_user, account_user_groups, permission_permission},
    DbError, Result,
};

pub fn fail(msg: impl Into<String>) -> DbError {
    DbError::App(format!("account: {}", msg.into()))
}

/// Django `get_random_string(12)` for `jwt_token_key` (varchar(12)).
pub fn new_token_key() -> String {
    use rand::Rng;
    const ALPHABET: &[u8] = b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
    let mut rng = rand::thread_rng();
    (0..12).map(|_| ALPHABET[rng.gen_range(0..ALPHABET.len())] as char).collect()
}

/// Slim user identity for guards (never touches search_document).
pub struct Identity {
    pub is_staff: bool,
    pub is_superuser: bool,
}

pub async fn identity(db: &impl ConnectionTrait, uid: i32) -> Result<Option<Identity>> {
    Ok(account_user::Entity::find_by_id(uid)
        .select_only()
        .column(account_user::Column::IsStaff)
        .column(account_user::Column::IsSuperuser)
        .into_tuple::<(bool, bool)>()
        .one(db)
        .await?
        .map(|(is_staff, is_superuser)| Identity { is_staff, is_superuser }))
}

pub async fn email_taken(db: &impl ConnectionTrait, email: &str, except: Option<i32>) -> Result<bool> {
    let mut q = account_user::Entity::find()
        .select_only()
        .column(account_user::Column::Id)
        .filter(account_user::Column::Email.eq(email.to_lowercase()));
    if let Some(id) = except {
        q = q.filter(account_user::Column::Id.ne(id));
    }
    Ok(q.into_tuple::<i32>().one(db).await?.is_some())
}

/// Last-manageable guard: after removing `exclude` (deactivation, deletion,
/// or permission loss), is there still ≥1 active staffer with manage_staff?
/// Django: `get_not_manageable_permissions_when_deactivate_or_remove_users`.
pub async fn manageable_after_removal(
    db: &impl ConnectionTrait,
    exclude_user_id: Option<i32>,
) -> Result<bool> {
    let mut q = account_user::Entity::find()
        .select_only()
        .column(account_user::Column::Id)
        .filter(account_user::Column::IsStaff.eq(true))
        .filter(account_user::Column::IsActive.eq(true));
    if let Some(id) = exclude_user_id {
        q = q.filter(account_user::Column::Id.ne(id));
    }
    let ids: Vec<i32> = q.into_tuple::<i32>().all(db).await?;
    for id in ids {
        if auth::has_permission(db, id, "manage_staff").await.unwrap_or(false) {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Out-of-scope guard for non-superusers (Django `get_out_of_scope_users`):
/// a staffer can only manage users whose permissions ⊆ their own.
pub async fn in_scope(db: &impl ConnectionTrait, req_id: i32, target_id: i32) -> Result<bool> {
    let req = identity(db, req_id).await?.ok_or_else(|| fail("requester not found"))?;
    if req.is_superuser {
        return Ok(true);
    }
    let want = user_perm_codes(db, target_id).await?;
    for code in want {
        if !auth::has_permission(db, req_id, &code).await.unwrap_or(false) {
            return Ok(false);
        }
    }
    Ok(true)
}

pub async fn user_perm_codes(db: &impl ConnectionTrait, uid: i32) -> Result<Vec<String>> {
    use crate::entities::{account_group_permissions, account_user_user_permissions};
    let mut pids: Vec<i32> = account_user_user_permissions::Entity::find()
        .select_only()
        .column(account_user_user_permissions::Column::PermissionId)
        .filter(account_user_user_permissions::Column::UserId.eq(uid))
        .into_tuple::<i32>()
        .all(db)
        .await?;
    let gids: Vec<i32> = account_user_groups::Entity::find()
        .select_only()
        .column(account_user_groups::Column::GroupId)
        .filter(account_user_groups::Column::UserId.eq(uid))
        .into_tuple::<i32>()
        .all(db)
        .await?;
    if !gids.is_empty() {
        let mut gp: Vec<i32> = account_group_permissions::Entity::find()
            .select_only()
            .column(account_group_permissions::Column::PermissionId)
            .filter(account_group_permissions::Column::GroupId.is_in(gids))
            .into_tuple::<i32>()
            .all(db)
            .await?;
        pids.append(&mut gp);
    }
    pids.sort();
    pids.dedup();
    let mut codes = vec![];
    for pid in pids {
        if let Some(p) = permission_permission::Entity::find_by_id(pid).one(db).await? {
            codes.push(p.codename);
        }
    }
    Ok(codes)
}

pub async fn perm_id(db: &impl ConnectionTrait, codename: &str) -> Result<Option<i32>> {
    Ok(permission_permission::Entity::find()
        .select_only()
        .column(permission_permission::Column::Id)
        .filter(permission_permission::Column::Codename.eq(codename))
        .into_tuple::<i32>()
        .one(db)
        .await?)
}

/// Replace a user's direct permissions + group memberships (staff/customer
/// create/update carry both, like Django's `UserInput`).
pub async fn set_grants(
    db: &impl ConnectionTrait,
    user_id: i32,
    group_ids: &[i32],
    perm_codenames: &[String],
) -> Result<()> {
    use crate::entities::{account_user_groups, account_user_user_permissions};
    // Groups must exist (Django validates).
    for gid in group_ids {
        let ok = account_group::Entity::find_by_id(*gid)
            .select_only()
            .column(account_group::Column::Id)
            .into_tuple::<i32>()
            .one(db)
            .await?
            .is_some();
        if !ok {
            return Err(fail(format!("permission group {gid} not found")));
        }
    }
    let mut pids = vec![];
    for code in perm_codenames {
        let Some(pid) = perm_id(db, code).await? else {
            return Err(fail(format!("unknown permission {code}")));
        };
        pids.push(pid);
    }
    account_user_groups::Entity::delete_many()
        .filter(account_user_groups::Column::UserId.eq(user_id))
        .exec(db)
        .await?;
    for gid in group_ids {
        account_user_groups::ActiveModel {
            user_id: Set(user_id),
            group_id: Set(*gid),
            ..Default::default()
        }
        .insert(db)
        .await?;
    }
    account_user_user_permissions::Entity::delete_many()
        .filter(account_user_user_permissions::Column::UserId.eq(user_id))
        .exec(db)
        .await?;
    for pid in pids {
        account_user_user_permissions::ActiveModel {
            user_id: Set(user_id),
            permission_id: Set(pid),
            ..Default::default()
        }
        .insert(db)
        .await?;
    }
    Ok(())
}
