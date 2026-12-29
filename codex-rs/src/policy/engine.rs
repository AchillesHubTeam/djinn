use crate::{config::Config, store::db::Db};
use serenity::model::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RiskTier {
    R0Read,
    R1LowWrite,
    R2Mod,
    R3HighRisk,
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
    let is_user_whitelisted = db.is_user_whitelisted(user_id).await?;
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
