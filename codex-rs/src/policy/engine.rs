use crate::{config::Config, store::db::Db};
use serenity::model::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RiskTier {
    R0Read,
    R1LowWrite,
    R2Mod,
    R3HighRisk,
}

impl RiskTier {
    pub fn requires_confirmation(self) -> bool {
        matches!(self, Self::R3HighRisk)
    }
}

#[derive(Clone, Debug)]
pub struct AuthzContext {
    pub is_owner: bool,
    pub is_user_whitelisted: bool,
    pub is_role_whitelisted: bool,
    pub has_admin: bool,
}

pub async fn authorize(
    cfg: &Config,
    db: &Db,
    guild_id: Option<GuildId>,
    member: &Member,
) -> anyhow::Result<AuthzContext> {
    let user_id = member.user.id.get();
    let is_owner = user_id == cfg.owner_id;
    let is_user_whitelisted = if let Some(gid) = guild_id {
        db.is_user_whitelisted(gid.get(), user_id).await?
    } else {
        false
    };
    let mut is_role_whitelisted = false;
    if let Some(gid) = guild_id {
        for rid in &member.roles {
            if db.is_role_whitelisted(gid.get(), rid.get()).await? {
                is_role_whitelisted = true;
                break;
            }
        }
    }
    let has_admin = member
        .permissions
        .map(|p| p.administrator())
        .unwrap_or(false);
    Ok(AuthzContext {
        is_owner,
        is_user_whitelisted,
        is_role_whitelisted,
        has_admin,
    })
}

pub fn can_use_bot(cfg: &Config, ctx: &AuthzContext) -> bool {
    ctx.is_owner
        || ctx.is_user_whitelisted
        || ctx.is_role_whitelisted
        || (cfg.public_mode && ctx.has_admin)
}

pub fn can_run_tool(ctx: &AuthzContext, risk: RiskTier) -> bool {
    if ctx.is_owner {
        return true;
    }
    match risk {
        RiskTier::R0Read => ctx.is_user_whitelisted || ctx.is_role_whitelisted,
        RiskTier::R1LowWrite => ctx.is_user_whitelisted || ctx.is_role_whitelisted,
        RiskTier::R2Mod => ctx.is_user_whitelisted, // role-whitelist needs stricter flow (evidence/approval) - deny by default in v1
        RiskTier::R3HighRisk => false,
    }
}

pub fn risk_for_tool(name: &str) -> RiskTier {
    match name {
        "get_guild_info"
        | "list_channels"
        | "get_channel"
        | "get_recent_messages"
        | "get_member"
        | "list_roles" => RiskTier::R0Read,
        "create_role" | "update_role" | "assign_role" | "remove_role" | "create_channel"
        | "update_channel" | "set_slowmode" => RiskTier::R1LowWrite,
        "timeout_member" | "kick_member" | "bulk_delete_messages" | "lock_channel" => {
            RiskTier::R2Mod
        }
        "ban_member" | "delete_role" | "delete_channel" => RiskTier::R3HighRisk,
        _ => RiskTier::R3HighRisk,
    }
}

pub fn is_protected_target(
    actor_is_owner: bool,
    actor_top_role: Option<u64>,
    bot_top_role: Option<u64>,
    target_is_owner: bool,
    target_is_bot: bool,
    target_top_role: Option<u64>,
) -> bool {
    if target_is_owner || target_is_bot {
        return true;
    }
    if let (Some(bot), Some(target)) = (bot_top_role, target_top_role) {
        if target >= bot {
            return true;
        }
    }
    if !actor_is_owner {
        if let (Some(actor), Some(target)) = (actor_top_role, target_top_role) {
            if target >= actor {
                return true;
            }
        }
    }
    false
}
