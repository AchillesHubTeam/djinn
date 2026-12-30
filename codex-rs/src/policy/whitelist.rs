use crate::store::db::Db;

pub async fn is_user_whitelisted(db: &Db, guild_id: u64, user_id: u64) -> anyhow::Result<bool> {
    db.is_user_whitelisted(guild_id, user_id).await
}

pub async fn is_role_whitelisted(db: &Db, guild_id: u64, role_ids: &[u64]) -> anyhow::Result<bool> {
    for role_id in role_ids {
        if db.is_role_whitelisted(guild_id, *role_id).await? {
            return Ok(true);
        }
    }
    Ok(false)
}

pub async fn add_whitelist_user(
    db: &Db,
    guild_id: u64,
    user_id: u64,
    added_by: u64,
) -> anyhow::Result<bool> {
    db.add_whitelist_user(guild_id, user_id, Some(added_by))
        .await
}

pub async fn remove_whitelist_user(db: &Db, guild_id: u64, user_id: u64) -> anyhow::Result<bool> {
    db.remove_whitelist_user(guild_id, user_id).await
}

pub async fn list_whitelist_users(db: &Db, guild_id: u64) -> anyhow::Result<Vec<String>> {
    let ids = db.list_whitelisted_users_for_guild(guild_id).await?;
    Ok(ids.into_iter().map(|id| id.to_string()).collect())
}

pub async fn add_whitelist_role(
    db: &Db,
    guild_id: u64,
    role_id: u64,
    added_by: u64,
) -> anyhow::Result<bool> {
    db.add_whitelist_role(guild_id, role_id, added_by).await
}

pub async fn remove_whitelist_role(db: &Db, guild_id: u64, role_id: u64) -> anyhow::Result<bool> {
    db.remove_whitelist_role(guild_id, role_id).await
}

pub async fn list_whitelist_roles(db: &Db, guild_id: u64) -> anyhow::Result<Vec<i64>> {
    db.list_whitelist_roles(guild_id).await
}
