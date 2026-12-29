use crate::util::{json_err, json_ok};
use serde_json::Value;
use serenity::all::{Colour, Context, EditRole, GuildId, RoleId, UserId};

pub async fn create_role(
    ctx: &Context,
    guild_id: u64,
    name: &str,
    color: Option<u32>,
    hoist: Option<bool>,
    mentionable: Option<bool>,
    reason: Option<&str>,
) -> Value {
    let guild_id = GuildId::new(guild_id);
    let mut builder = EditRole::new().name(name);
    if let Some(c) = color {
        builder = builder.colour(Colour::new(c));
    }
    if let Some(h) = hoist {
        builder = builder.hoist(h);
    }
    if let Some(m) = mentionable {
        builder = builder.mentionable(m);
    }

    let res = if let Some(r) = reason {
        guild_id
            .create_role(&ctx.http, builder)
            .await
            .map_err(|e| e.to_string())
            .and_then(|role| {
                let _ = r; // reason is not directly supported by serenity 0.12 create_role builder; audit log reason requires request builder variants
                Ok(role)
            })
    } else {
        guild_id
            .create_role(&ctx.http, builder)
            .await
            .map_err(|e| e.to_string())
    };

    match res {
        Ok(role) => json_ok(serde_json::json!({
            "id": role.id.get(),
            "name": role.name,
            "color": role.colour.0,
            "hoist": role.hoist(),
            "mentionable": role.mentionable(),
            "position": role.position,
        })),
        Err(e) => json_err(format!("create_role failed: {e}")),
    }
}

pub async fn update_role(
    ctx: &Context,
    guild_id: u64,
    role_id: u64,
    name: Option<&str>,
    color: Option<u32>,
    hoist: Option<bool>,
    mentionable: Option<bool>,
    reason: Option<&str>,
) -> Value {
    let guild_id = GuildId::new(guild_id);
    let role_id = RoleId::new(role_id);
    let mut builder = EditRole::new();
    if let Some(n) = name {
        builder = builder.name(n);
    }
    if let Some(c) = color {
        builder = builder.colour(Colour::new(c));
    }
    if let Some(h) = hoist {
        builder = builder.hoist(h);
    }
    if let Some(m) = mentionable {
        builder = builder.mentionable(m);
    }

    let res = if let Some(r) = reason {
        guild_id
            .edit_role(&ctx.http, role_id, builder)
            .audit_log_reason(r)
            .await
    } else {
        guild_id.edit_role(&ctx.http, role_id, builder).await
    };

    match res {
        Ok(role) => json_ok(serde_json::json!({
            "id": role.id.get(),
            "name": role.name,
            "color": role.colour.0,
            "hoist": role.hoist(),
            "mentionable": role.mentionable(),
            "position": role.position,
        })),
        Err(e) => json_err(format!("update_role failed: {e}")),
    }
}

pub async fn delete_role(
    ctx: &Context,
    guild_id: u64,
    role_id: u64,
    reason: Option<&str>,
) -> Value {
    let guild_id = GuildId::new(guild_id);
    let role_id = RoleId::new(role_id);

    let res = if let Some(r) = reason {
        guild_id
            .delete_role(&ctx.http, role_id)
            .audit_log_reason(r)
            .await
    } else {
        guild_id.delete_role(&ctx.http, role_id).await
    };

    match res {
        Ok(()) => json_ok(serde_json::json!({
            "deleted": true,
            "role_id": role_id.get(),
        })),
        Err(e) => json_err(format!("delete_role failed: {e}")),
    }
}

pub async fn assign_role(
    ctx: &Context,
    guild_id: u64,
    user_id: u64,
    role_id: u64,
    reason: Option<&str>,
) -> Value {
    let guild_id = GuildId::new(guild_id);
    let user_id = UserId::new(user_id);
    let role_id = RoleId::new(role_id);

    let res = if let Some(r) = reason {
        ctx.http
            .add_member_role(guild_id, user_id, role_id, Some(r))
            .await
    } else {
        ctx.http
            .add_member_role(guild_id, user_id, role_id, None)
            .await
    };

    match res {
        Ok(()) => json_ok(serde_json::json!({
            "assigned": true,
            "guild_id": guild_id.get(),
            "user_id": user_id.get(),
            "role_id": role_id.get(),
        })),
        Err(e) => json_err(format!("assign_role failed: {e}")),
    }
}

pub async fn remove_role(
    ctx: &Context,
    guild_id: u64,
    user_id: u64,
    role_id: u64,
    reason: Option<&str>,
) -> Value {
    let guild_id = GuildId::new(guild_id);
    let user_id = UserId::new(user_id);
    let role_id = RoleId::new(role_id);

    let res = if let Some(r) = reason {
        ctx.http
            .remove_member_role(guild_id, user_id, role_id, Some(r))
            .await
    } else {
        ctx.http
            .remove_member_role(guild_id, user_id, role_id, None)
            .await
    };

    match res {
        Ok(()) => json_ok(serde_json::json!({
            "removed": true,
            "guild_id": guild_id.get(),
            "user_id": user_id.get(),
            "role_id": role_id.get(),
        })),
        Err(e) => json_err(format!("remove_role failed: {e}")),
    }
}
