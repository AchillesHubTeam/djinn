use codex_discord_agent::config::Config;
use codex_discord_agent::policy::engine::{
    can_run_tool, can_use_bot, is_protected_target, AuthzContext, RiskTier,
};
use serenity::model::id::{RoleId, UserId};

fn test_config(owner_id: u64, public_mode: bool) -> Config {
    Config {
        discord_token: "test-token".to_string(),
        owner_id,
        mlp_base_url: "http://localhost".to_string(),
        mlp_api_key: "test-key".to_string(),
        mlp_model: "test-model".to_string(),
        mlp_timeout_ms: 1000,
        mlp_max_tokens: 128,
        mlp_temperature: 0.0,
        agent_max_rounds: 3,
        agent_max_tool_calls: 8,
        public_mode,
        database_url: "sqlite::memory:".to_string(),
    }
}

fn ctx(
    is_owner: bool,
    is_user_whitelisted: bool,
    is_role_whitelisted: bool,
    has_admin: bool,
) -> AuthzContext {
    AuthzContext {
        is_owner,
        is_user_whitelisted,
        is_role_whitelisted,
        has_admin,
    }
}

#[test]
fn can_use_bot_allows_owner() {
    let cfg = test_config(100, false);
    let context = ctx(true, false, false, false);
    assert!(can_use_bot(&cfg, &context));
}

#[test]
fn can_use_bot_allows_whitelisted_user() {
    let cfg = test_config(100, false);
    let context = ctx(false, true, false, false);
    assert!(can_use_bot(&cfg, &context));
}

#[test]
fn can_use_bot_allows_whitelisted_role() {
    let cfg = test_config(100, false);
    let context = ctx(false, false, true, false);
    assert!(can_use_bot(&cfg, &context));
}

#[test]
fn can_use_bot_allows_admin_in_public_mode() {
    let cfg = test_config(100, true);
    let context = ctx(false, false, false, true);
    assert!(can_use_bot(&cfg, &context));
}

#[test]
fn can_use_bot_denies_non_whitelisted_non_admin_when_private() {
    let cfg = test_config(100, false);
    let context = ctx(false, false, false, true);
    assert!(!can_use_bot(&cfg, &context));
}

#[test]
fn can_use_bot_denies_public_mode_without_admin_or_whitelist() {
    let cfg = test_config(100, true);
    let context = ctx(false, false, false, false);
    assert!(!can_use_bot(&cfg, &context));
}

#[test]
fn can_run_tool_owner_can_run_all_tiers() {
    let owner = ctx(true, false, false, false);
    assert!(can_run_tool(&owner, RiskTier::R0Read));
    assert!(can_run_tool(&owner, RiskTier::R1LowWrite));
    assert!(can_run_tool(&owner, RiskTier::R2Mod));
    assert!(can_run_tool(&owner, RiskTier::R3HighRisk));
}

#[test]
fn can_run_tool_whitelisted_user_can_run_up_to_r2() {
    let context = ctx(false, true, false, false);
    assert!(can_run_tool(&context, RiskTier::R0Read));
    assert!(can_run_tool(&context, RiskTier::R1LowWrite));
    assert!(can_run_tool(&context, RiskTier::R2Mod));
    assert!(!can_run_tool(&context, RiskTier::R3HighRisk));
}

#[test]
fn can_run_tool_role_whitelisted_limited_to_r1() {
    let context = ctx(false, false, true, false);
    assert!(can_run_tool(&context, RiskTier::R0Read));
    assert!(can_run_tool(&context, RiskTier::R1LowWrite));
    assert!(!can_run_tool(&context, RiskTier::R2Mod));
    assert!(!can_run_tool(&context, RiskTier::R3HighRisk));
}

#[test]
fn can_run_tool_unprivileged_denied() {
    let context = ctx(false, false, false, true);
    assert!(!can_run_tool(&context, RiskTier::R0Read));
    assert!(!can_run_tool(&context, RiskTier::R1LowWrite));
    assert!(!can_run_tool(&context, RiskTier::R2Mod));
    assert!(!can_run_tool(&context, RiskTier::R3HighRisk));
}

#[test]
fn is_protected_target_blocks_owner_target() {
    let owner_id = UserId::new(1);
    let bot_id = UserId::new(2);
    let actor_id = UserId::new(3);
    let target_id = owner_id;

    let protected = is_protected_target(
        owner_id,
        bot_id,
        actor_id,
        target_id,
        Some(RoleId::new(10)),
        Some(RoleId::new(5)),
        Some(RoleId::new(1)),
        false,
    );

    assert!(protected);
}

#[test]
fn is_protected_target_blocks_bot_target() {
    let owner_id = UserId::new(1);
    let bot_id = UserId::new(2);
    let actor_id = UserId::new(3);
    let target_id = bot_id;

    let protected = is_protected_target(
        owner_id,
        bot_id,
        actor_id,
        target_id,
        Some(RoleId::new(10)),
        Some(RoleId::new(5)),
        Some(RoleId::new(10)),
        false,
    );

    assert!(protected);
}

#[test]
fn is_protected_target_blocks_target_with_equal_or_higher_bot_role() {
    let owner_id = UserId::new(1);
    let bot_id = UserId::new(2);
    let actor_id = UserId::new(3);
    let target_id = UserId::new(4);

    let protected = is_protected_target(
        owner_id,
        bot_id,
        actor_id,
        target_id,
        Some(RoleId::new(10)),
        Some(RoleId::new(5)),
        Some(RoleId::new(10)),
        false,
    );

    assert!(protected);
}

#[test]
fn is_protected_target_blocks_target_with_equal_or_higher_actor_role_for_non_owner() {
    let owner_id = UserId::new(1);
    let bot_id = UserId::new(2);
    let actor_id = UserId::new(3);
    let target_id = UserId::new(4);

    let protected = is_protected_target(
        owner_id,
        bot_id,
        actor_id,
        target_id,
        Some(RoleId::new(5)),
        Some(RoleId::new(10)),
        Some(RoleId::new(5)),
        false,
    );

    assert!(protected);
}

#[test]
fn is_protected_target_allows_owner_actor_to_target_lower_role() {
    let owner_id = UserId::new(1);
    let bot_id = UserId::new(2);
    let actor_id = owner_id;
    let target_id = UserId::new(4);

    let protected = is_protected_target(
        owner_id,
        bot_id,
        actor_id,
        target_id,
        Some(RoleId::new(5)),
        Some(RoleId::new(100)),
        Some(RoleId::new(10)),
        true,
    );

    assert!(!protected);
}

#[test]
fn is_protected_target_allows_safe_target_for_non_owner() {
    let owner_id = UserId::new(1);
    let bot_id = UserId::new(2);
    let actor_id = UserId::new(3);
    let target_id = UserId::new(4);

    let protected = is_protected_target(
        owner_id,
        bot_id,
        actor_id,
        target_id,
        Some(RoleId::new(10)),
        Some(RoleId::new(10)),
        Some(RoleId::new(20)),
        false,
    );

    assert!(!protected);
}
