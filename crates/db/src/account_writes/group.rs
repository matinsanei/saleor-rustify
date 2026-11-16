//! Permission group management, membership, channel scoping, and guards.

use sea_orm::{
    ActiveModelTrait, ColumnTrait, ConnectionTrait, DatabaseConnection, EntityTrait,
    QueryFilter, QuerySelect, Set, TransactionTrait,
};

use super::common::{fail, identity, in_scope, manageable_after_removal, perm_id};
use crate::{
    auth,
    entities::{account_group, account_user_groups},
    Result,
};

pub struct GroupInput {
    pub name: String,
    pub permission_codenames: Vec<String>,
    pub user_ids: Vec<i32>,
    pub channel_ids: Vec<i32>,
    pub restricted_access_to_channels: bool,
}

pub async fn user_groups(db: &impl ConnectionTrait, uid: i32) -> Result<Vec<i32>> {
    Ok(account_user_groups::Entity::find()
        .select_only()
        .column(account_user_groups::Column::GroupId)
        .filter(account_user_groups::Column::UserId.eq(uid))
        .into_tuple::<i32>()
        .all(db)
        .await?)
}

/// Added permissions must be in the requester's scope (Django
/// `get_out_of_scope_permissions`); superusers skip.
async fn scope_perms_ok(db: &impl ConnectionTrait, req_id: i32, codes: &[String]) -> Result<bool> {
    let req_super = identity(db, req_id).await?.map(|i| i.is_superuser).unwrap_or(false);
    if req_super {
        return Ok(true);
    }
    for c in codes {
        if !auth::has_permission(db, req_id, c).await.unwrap_or(false) {
            return Ok(false);
        }
    }
    Ok(true)
}

pub async fn create_group_full(
    db: &DatabaseConnection,
    req_id: i32,
    input: &GroupInput,
) -> Result<i32> {
    if input.name.trim().is_empty() {
        return Err(fail("group name is required"));
    }
    if !scope_perms_ok(db, req_id, &input.permission_codenames).await? {
        return Err(fail("you cannot grant out-of-scope permissions"));
    }
    let txn = db.begin().await?;
    let gid = account_group::ActiveModel {
        name: Set(input.name.trim().to_string()),
        restricted_access_to_channels: Set(input.restricted_access_to_channels),
        ..Default::default()
    }
    .insert(&txn)
    .await
    .map_err(|_| fail("a group with this name already exists"))?
    .id;
    apply_group_members(&txn, gid, &input.user_ids, true).await?;
    apply_group_perms(&txn, gid, &input.permission_codenames, true).await?;
    apply_group_channels(&txn, gid, &input.channel_ids, true).await?;
    txn.commit().await?;
    Ok(gid)
}

async fn apply_group_members(
    db: &impl ConnectionTrait,
    gid: i32,
    user_ids: &[i32],
    add: bool,
) -> Result<()> {
    for uid in user_ids {
        if identity(db, *uid).await?.is_none() {
            return Err(fail(format!("user {uid} not found")));
        }
        if add {
            account_user_groups::ActiveModel {
                user_id: Set(*uid),
                group_id: Set(gid),
                ..Default::default()
            }
            .insert(db)
            .await
            .map_err(|_| fail(format!("user {uid} is already in this group")))?;
        } else {
            account_user_groups::Entity::delete_many()
                .filter(account_user_groups::Column::GroupId.eq(gid))
                .filter(account_user_groups::Column::UserId.eq(*uid))
                .exec(db)
                .await?;
        }
    }
    Ok(())
}

async fn apply_group_perms(
    db: &impl ConnectionTrait,
    gid: i32,
    codes: &[String],
    add: bool,
) -> Result<()> {
    use crate::entities::account_group_permissions;
    for code in codes {
        let Some(pid) = perm_id(db, code).await? else {
            return Err(fail(format!("unknown permission {code}")));
        };
        if add {
            account_group_permissions::ActiveModel {
                group_id: Set(gid),
                permission_id: Set(pid),
                ..Default::default()
            }
            .insert(db)
            .await
            .map_err(|_| fail(format!("permission {code} is already granted")))?;
        } else {
            account_group_permissions::Entity::delete_many()
                .filter(account_group_permissions::Column::GroupId.eq(gid))
                .filter(account_group_permissions::Column::PermissionId.eq(pid))
                .exec(db)
                .await?;
        }
    }
    Ok(())
}

async fn apply_group_channels(
    db: &impl ConnectionTrait,
    gid: i32,
    channel_ids: &[i32],
    add: bool,
) -> Result<()> {
    use crate::entities::account_group_channels;
    for cid in channel_ids {
        if add {
            let ok = crate::entities::channel_channel::Entity::find_by_id(*cid)
                .select_only()
                .column(crate::entities::channel_channel::Column::Id)
                .into_tuple::<i32>()
                .one(db)
                .await?
                .is_some();
            if !ok {
                return Err(fail(format!("channel {cid} not found")));
            }
            account_group_channels::ActiveModel {
                group_id: Set(gid),
                channel_id: Set(*cid),
                ..Default::default()
            }
            .insert(db)
            .await
            .map_err(|_| fail(format!("channel {cid} is already linked")))?;
        } else {
            account_group_channels::Entity::delete_many()
                .filter(account_group_channels::Column::GroupId.eq(gid))
                .filter(account_group_channels::Column::ChannelId.eq(*cid))
                .exec(db)
                .await?;
        }
    }
    Ok(())
}

#[derive(Debug, Default)]
pub struct GroupPatch {
    pub name: Option<String>,
    pub add_permissions: Vec<String>,
    pub remove_permissions: Vec<String>,
    pub add_users: Vec<i32>,
    pub remove_users: Vec<i32>,
    pub add_channels: Vec<i32>,
    pub remove_channels: Vec<i32>,
    pub restricted_access_to_channels: Option<bool>,
}

pub async fn update_group_full(
    db: &DatabaseConnection,
    req_id: i32,
    gid: i32,
    patch: &GroupPatch,
) -> Result<()> {
    let txn = db.begin().await?;
    let Some(g) = account_group::Entity::find_by_id(gid).one(&txn).await? else {
        txn.rollback().await?;
        return Err(fail("permission group not found"));
    };
    if !scope_perms_ok(&txn, req_id, &patch.add_permissions).await? {
        txn.rollback().await?;
        return Err(fail("you cannot grant out-of-scope permissions"));
    }
    // CANNOT_REMOVE_FROM_LAST_GROUP (Django `permission_group_update`).
    if patch.remove_users.contains(&req_id) {
        let mine = user_groups(&txn, req_id).await?;
        if mine.len() <= 1 && mine.contains(&gid) {
            txn.rollback().await?;
            return Err(fail("you cannot remove yourself from your last group"));
        }
    }
    {
        let mut am: account_group::ActiveModel = g.into();
        if let Some(n) = patch.name.as_ref() {
            if n.trim().is_empty() {
                txn.rollback().await?;
                return Err(fail("group name is required"));
            }
            am.name = Set(n.trim().to_string());
        }
        if let Some(r) = patch.restricted_access_to_channels {
            am.restricted_access_to_channels = Set(r);
        }
        am.update(&txn).await.map_err(|_| fail("a group with this name already exists"))?;
    }
    apply_group_members(&txn, gid, &patch.add_users, true).await?;
    for uid in &patch.add_users {
        if !in_scope(&txn, req_id, *uid).await? {
            txn.rollback().await?;
            return Err(fail("you cannot manage out-of-scope users"));
        }
    }
    apply_group_members(&txn, gid, &patch.remove_users, false).await?;
    apply_group_perms(&txn, gid, &patch.add_permissions, true).await?;
    apply_group_perms(&txn, gid, &patch.remove_permissions, false).await?;
    apply_group_channels(&txn, gid, &patch.add_channels, true).await?;
    apply_group_channels(&txn, gid, &patch.remove_channels, false).await?;
    // Last-manageable AFTER the edit (Django `..._after_removing_perms_from_group`).
    if !manageable_after_removal(&txn, None).await? {
        txn.rollback().await?;
        return Err(fail("this change would leave no manageable staff — at least one active manage_staff holder must remain"));
    }
    txn.commit().await?;
    Ok(())
}

pub async fn delete_group_full(db: &DatabaseConnection, req_id: i32, gid: i32) -> Result<()> {
    let txn = db.begin().await?;
    if account_group::Entity::find_by_id(gid).one(&txn).await?.is_none() {
        txn.rollback().await?;
        return Err(fail("permission group not found"));
    }
    let mine = user_groups(&txn, req_id).await?;
    if mine.len() <= 1 && mine.contains(&gid) {
        txn.rollback().await?;
        return Err(fail("you cannot delete your last group"));
    }
    use crate::entities::{account_group_channels, account_group_permissions};
    account_user_groups::Entity::delete_many()
        .filter(account_user_groups::Column::GroupId.eq(gid))
        .exec(&txn)
        .await?;
    account_group_permissions::Entity::delete_many()
        .filter(account_group_permissions::Column::GroupId.eq(gid))
        .exec(&txn)
        .await?;
    account_group_channels::Entity::delete_many()
        .filter(account_group_channels::Column::GroupId.eq(gid))
        .exec(&txn)
        .await?;
    account_group::Entity::delete_by_id(gid).exec(&txn).await?;
    if !manageable_after_removal(&txn, None).await? {
        txn.rollback().await?;
        return Err(fail("deleting this group would leave no manageable staff"));
    }
    txn.commit().await?;
    Ok(())
}
