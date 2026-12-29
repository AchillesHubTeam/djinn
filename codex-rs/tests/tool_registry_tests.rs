use codex_discord_agent::policy::engine::RiskTier;
use codex_discord_agent::tools::registry;

#[test]
fn registry_contains_expected_tools() {
    let names: Vec<&str> = registry::specs().into_iter().map(|s| s.name).collect();

    let expected = [
        "get_guild_info",
        "list_channels",
        "list_roles",
        "list_members",
        "get_member",
        "search_messages",
        "get_message",
        "send_message",
        "reply_message",
        "edit_message",
        "delete_message",
        "bulk_delete_messages",
        "create_role",
        "edit_role",
        "delete_role",
        "assign_role",
        "remove_role",
        "create_channel",
        "edit_channel",
        "delete_channel",
        "set_channel_permissions",
        "set_slowmode",
        "timeout_member",
        "kick_member",
        "ban_member",
        "unban_member",
        "audit_log_query",
        "fetch_audit_entries",
        "config_get",
        "config_set",
    ];

    for name in expected {
        assert!(
            names.contains(&name),
            "expected tool '{}' to be registered; got {:?}",
            name,
            names
        );
    }

    assert_eq!(
        names.len(),
        expected.len(),
        "registry tool count changed; update expected tool list if intentional"
    );
}

#[test]
fn openai_tools_match_registered_specs() {
    let specs = registry::specs();
    let tools = registry::openai_tools();

    assert_eq!(tools.len(), specs.len());

    for (spec, tool) in specs.iter().zip(tools.iter()) {
        assert_eq!(tool["type"], "function");
        assert_eq!(tool["function"]["name"], spec.name);
        assert_eq!(tool["function"]["description"], spec.description);
        assert_eq!(tool["function"]["parameters"], spec.parameters);
    }
}

#[test]
fn risk_mapping_includes_expected_tiers() {
    assert_eq!(registry::risk_for("get_guild_info"), RiskTier::R0Read);
    assert_eq!(registry::risk_for("list_channels"), RiskTier::R0Read);
    assert_eq!(registry::risk_for("search_messages"), RiskTier::R0Read);
    assert_eq!(registry::risk_for("audit_log_query"), RiskTier::R0Read);

    assert_eq!(registry::risk_for("send_message"), RiskTier::R1LowWrite);
    assert_eq!(registry::risk_for("reply_message"), RiskTier::R1LowWrite);
    assert_eq!(registry::risk_for("edit_message"), RiskTier::R1LowWrite);

    assert_eq!(registry::risk_for("delete_message"), RiskTier::R2Mod);
    assert_eq!(registry::risk_for("bulk_delete_messages"), RiskTier::R2Mod);
    assert_eq!(
        registry::risk_for("set_channel_permissions"),
        RiskTier::R2Mod
    );
    assert_eq!(registry::risk_for("set_slowmode"), RiskTier::R2Mod);
    assert_eq!(registry::risk_for("timeout_member"), RiskTier::R2Mod);
    assert_eq!(registry::risk_for("kick_member"), RiskTier::R2Mod);

    assert_eq!(registry::risk_for("create_role"), RiskTier::R3HighRisk);
    assert_eq!(registry::risk_for("delete_role"), RiskTier::R3HighRisk);
    assert_eq!(registry::risk_for("delete_channel"), RiskTier::R3HighRisk);
    assert_eq!(registry::risk_for("ban_member"), RiskTier::R3HighRisk);
    assert_eq!(registry::risk_for("config_set"), RiskTier::R3HighRisk);
}

#[test]
fn unknown_tool_defaults_to_high_risk() {
    assert_eq!(registry::risk_for("nonexistent_tool"), RiskTier::R3HighRisk);
}
