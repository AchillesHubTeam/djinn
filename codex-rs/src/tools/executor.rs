use crate::config::Config;
use crate::policy::engine::{authorize, can_run_tool, is_protected_target};
use crate::policy::model::ActorContext;
use crate::store::db::Db;
use crate::tools::{channels, discord_read, moderation, registry, roles};
use anyhow::Context as _;
use serde_json::{json, Value};
use serenity::all::{ChannelId, Context, GuildId, Member, Message, RoleId, UserId};

fn err(code: &str, message: impl Into<String>) -> Value {
    json!({"ok": false, "error": {"code": code, "message": message.into()}})
}

fn s(args: &Value, key: &str) -> Option<String> {
    args.get(key)
        .and_then(|v| v.as_str())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}
fn u64_arg(args: &Value, key: &str) -> Option<u64> {
    args.get(key).and_then(|v| {
        v.as_u64()
            .or_else(|| v.as_str().and_then(|s| s.parse().ok()))
    })
}
fn bool_arg(args: &Value, key: &str) -> Option<bool> {
    args.get(key).and_then(|v| v.as_bool())
}

fn require_confirm(args: &Value) -> std::result::Result<(), Value> {
    match args.get("confirm").and_then(|v| v.as_bool()) {
        Some(true) => Ok(()),
        _ => Err(err(
            "MISSING_CONFIRM",
            "Destructive action requires confirm:true with evidence.",
        )),
    }
}

fn require_evidence(args: &Value, min: usize) -> std::result::Result<(), Value> {
    let n = args
        .get("evidence")
        .and_then(|v| v.as_array())
        .map(|a| a.len())
        .unwrap_or(0);
    if n < min {
        return Err(err(
            "MISSING_EVIDENCE",
            format!("Need at least {} evidence item(s).", min),
        ));
    }
    Ok(())
}

async fn actor_member(ctx: &Context, guild_id: GuildId, user_id: UserId) -> Option<Member> {
    guild_id.member(&ctx.http, user_id).await.ok()
}

async fn target_role_position(ctx: &Context, guild_id: GuildId, user_id: UserId) -> Option<i64> {
    let guild = guild_id.to_partial_guild(&ctx.http).await.ok()?;
    let member = guild_id.member(&ctx.http, user_id).await.ok()?;
    member
        .roles
        .iter()
        .filter_map(|rid| guild.roles.get(rid).map(|r| r.position as i64))
        .max()
}

async fn target_is_bot_managed(ctx: &Context, guild_id: GuildId, user_id: UserId) -> bool {
    guild_id
        .member(&ctx.http, user_id)
        .await
        .ok()
        .and_then(|m| m.user.bot)
        .unwrap_or(false)
}

pub async fn execute_tool(
    ctx: &Context,
    cfg: &Config,
    db: &Db,
    msg: &Message,
    name: &str,
    args: &Value,
) -> Value {
    let guild_id = match msg.guild_id {
        Some(g) => g,
        None => return err("NO_GUILD", "Guild context required."),
    };
    let actor_id = msg.author.id;
    let Some(actor) = actor_member(ctx, guild_id, actor_id).await else {
        return err("ACTOR_NOT_FOUND", "Cannot resolve actor member.");
    };

    let is_owner = actor_id.get() == cfg.owner_id;
    let is_whitelisted = db
        .is_user_whitelisted(guild_id.get(), actor_id.get())
        .await
        .unwrap_or(false);
    let mut is_role_whitelisted = false;
    for rid in &actor.roles {
        if db
            .is_role_whitelisted(guild_id.get(), rid.get())
            .await
            .unwrap_or(false)
        {
            is_role_whitelisted = true;
            break;
        }
    }
    let actor_roles: Vec<u64> = actor.roles.iter().map(|r| r.get()).collect();
    let actor_ctx = ActorContext {
        user_id: actor_id.get(),
        is_owner,
        is_whitelisted,
        is_role_whitelisted,
        roles: actor_roles,
        has_admin: actor
            .permissions(&ctx.cache)
            .map(|p| p.administrator())
            .unwrap_or(false),
    };

    let decision = authorize(&actor_ctx, name);
    if !decision.allowed {
        return err("DENIED", decision.reason);
    }
    let risk = registry::risk_for(name);
    if !can_run_tool(risk, &decision) {
        return err("RISK_BLOCKED", "Tool risk exceeds actor tier.");
    }
    if risk.requires_confirmation() {
        if let Err(e) = require_confirm(args) {
            return e;
        }
    }
    if risk.requires_evidence() {
        if let Err(e) = require_evidence(args, 1) {
            return e;
        }
    }

    // protected target checks for member/role operations
    if let Some(target_user) = u64_arg(args, "user_id") {
        let guild = guild_id.to_partial_guild(&ctx.http).await.ok();
        let bot_member = guild_id
            .member(&ctx.http, ctx.cache.current_user().id)
            .await
            .ok();
        let bot_top = bot_member
            .as_ref()
            .and_then(|m| {
                guild.as_ref().map(|g| {
                    m.highest_role_info(&ctx.cache)
                        .map(|(r, _)| r.get() as i64)
                        .unwrap_or(0)
                })
            })
            .unwrap_or(0);
        let actor_top = guild
            .as_ref()
            .and_then(|g| {
                actor
                    .highest_role_info(&ctx.cache)
                    .map(|(r, _)| r.get() as i64)
            })
            .unwrap_or(0);
        let target_top = target_role_position(ctx, guild_id, UserId::new(target_user)).await;
        let is_bot_managed = target_is_bot_managed(ctx, guild_id, UserId::new(target_user)).await;
        let owner = Some(target_user) == guild.as_ref().map(|g| g.owner_id.get());
        if is_protected_target(
            is_owner,
            bot_top,
            actor_top,
            target_top,
            owner,
            is_bot_managed,
        ) {
            return err(
                "PROTECTED_TARGET",
                "Target is protected (owner/bot-managed/role hierarchy).",
            );
        }
    }

    let out: Value = match name {
        "get_guild_info" => match discord_read::get_guild_info(ctx, guild_id).await {
            Ok(v) => v,
            Err(e) => err("TOOL_ERROR", e.to_string()),
        },
        "list_channels" => {
            let limit = u64_arg(args, "limit").unwrap_or(50) as usize;
            match discord_read::list_channels(ctx, guild_id, limit).await {
                Ok(v) => v,
                Err(e) => err("TOOL_ERROR", e.to_string()),
            }
        }
        "get_channel" => {
            let Some(cid) = u64_arg(args, "channel_id") else {
                return err("BAD_ARGS", "missing channel_id");
            };
            match discord_read::get_channel(ctx, ChannelId::new(cid)).await {
                Ok(v) => v,
                Err(e) => err("TOOL_ERROR", e.to_string()),
            }
        }
        "get_recent_messages" => {
            let Some(cid) = u64_arg(args, "channel_id") else {
                return err("BAD_ARGS", "missing channel_id");
            };
            let limit = u64_arg(args, "limit").unwrap_or(20).clamp(1, 50) as u8;
            match discord_read::get_recent_messages(ctx, ChannelId::new(cid), limit).await {
                Ok(v) => v,
                Err(e) => err("TOOL_ERROR", e.to_string()),
            }
        }
        "get_member" => {
            let Some(uid) = u64_arg(args, "user_id") else {
                return err("BAD_ARGS", "missing user_id");
            };
            match discord_read::get_member(ctx, guild_id, UserId::new(uid)).await {
                Ok(v) => v,
                Err(e) => err("TOOL_ERROR", e.to_string()),
            }
        }
        "list_roles" => match discord_read::list_roles(ctx, guild_id).await {
            Ok(v) => v,
            Err(e) => err("TOOL_ERROR", e.to_string()),
        },
        "timeout_member" => match moderation::timeout_member(&ctx.http, args).await {
            Ok(v) => v,
            Err(e) => err("TOOL_ERROR", e.to_string()),
        },
        "kick_member" => match moderation::kick_member(&ctx.http, args).await {
            Ok(v) => v,
            Err(e) => err("TOOL_ERROR", e.to_string()),
        },
        "ban_member" => match moderation::ban_member(&ctx.http, args).await {
            Ok(v) => v,
            Err(e) => err("TOOL_ERROR", e.to_string()),
        },
        "purge_messages" => match moderation::purge_messages(&ctx.http, args).await {
            Ok(v) => v,
            Err(e) => err("TOOL_ERROR", e.to_string()),
        },
        "set_slowmode" => match moderation::set_slowmode(&ctx.http, args).await {
            Ok(v) => v,
            Err(e) => err("TOOL_ERROR", e.to_string()),
        },
        "create_role" => {
            let name = s(args, "name").unwrap_or_default();
            if name.is_empty() {
                return err("BAD_ARGS", "missing name");
            }
            let color = u64_arg(args, "color").map(|v| v as u32);
            let hoist = bool_arg(args, "hoist");
            let mentionable = bool_arg(args, "mentionable");
            let reason = s(args, "reason");
            roles::create_role(
                ctx,
                guild_id.get(),
                &name,
                color,
                hoist,
                mentionable,
                reason.as_deref(),
            )
            .await
        }
        "update_role" => {
            let Some(role_id) = u64_arg(args, "role_id") else {
                return err("BAD_ARGS", "missing role_id");
            };
            let name = s(args, "name");
            let color = u64_arg(args, "color").map(|v| v as u32);
            let hoist = bool_arg(args, "hoist");
            let mentionable = bool_arg(args, "mentionable");
            let reason = s(args, "reason");
            roles::update_role(
                ctx,
                guild_id.get(),
                role_id,
                name.as_deref(),
                color,
                hoist,
                mentionable,
                reason.as_deref(),
            )
            .await
        }
        "delete_role" => {
            let Some(role_id) = u64_arg(args, "role_id") else {
                return err("BAD_ARGS", "missing role_id");
            };
            let reason = s(args, "reason");
            roles::delete_role(ctx, guild_id.get(), role_id, reason.as_deref()).await
        }
        "assign_role" => {
            let Some(user_id) = u64_arg(args, "user_id") else {
                return err("BAD_ARGS", "missing user_id");
            };
            let Some(role_id) = u64_arg(args, "role_id") else {
                return err("BAD_ARGS", "missing role_id");
            };
            let reason = s(args, "reason");
            roles::assign_role(ctx, guild_id.get(), user_id, role_id, reason.as_deref()).await
        }
        "remove_role" => {
            let Some(user_id) = u64_arg(args, "user_id") else {
                return err("BAD_ARGS", "missing user_id");
            };
            let Some(role_id) = u64_arg(args, "role_id") else {
                return err("BAD_ARGS", "missing role_id");
            };
            let reason = s(args, "reason");
            roles::remove_role(ctx, guild_id.get(), user_id, role_id, reason.as_deref()).await
        }
        "create_channel" => {
            let name = s(args, "name").unwrap_or_default();
            let kind = s(args, "kind").unwrap_or_else(|| "text".to_string());
            if name.is_empty() {
                return err("BAD_ARGS", "missing name");
            }
            let reason = s(args, "reason");
            channels::create_channel(ctx, guild_id.get(), &name, &kind, reason.as_deref()).await
        }
        "update_channel" => {
            let Some(channel_id) = u64_arg(args, "channel_id") else {
                return err("BAD_ARGS", "missing channel_id");
            };
            let name = s(args, "name");
            let topic = s(args, "topic");
            let reason = s(args, "reason");
            channels::update_channel(
                ctx,
                channel_id,
                name.as_deref(),
                topic.as_deref(),
                reason.as_deref(),
            )
            .await
        }
        "delete_channel" => {
            let Some(channel_id) = u64_arg(args, "channel_id") else {
                return err("BAD_ARGS", "missing channel_id");
            };
            let reason = s(args, "reason");
            channels::delete_channel(ctx, channel_id, reason.as_deref()).await
        }
        _ => return err("UNKNOWN_TOOL", format!("Unknown tool: {name}")),
    };

    let ok = out.get("ok").and_then(|v| v.as_bool()).unwrap_or(false);
    let _ = db
        .log_action(
            guild_id.get() as i64,
            msg.channel_id.get() as i64,
            actor_id.get() as i64,
            name,
            if risk.requires_confirmation() {
                "confirmed"
            } else {
                "normal"
            },
            if ok { "ok" } else { "error" },
            Some(&args.to_string()),
            Some(&out.to_string()),
        )
        .await;

    out
}
