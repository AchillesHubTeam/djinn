use crate::policy::engine::RiskTier;
use serde_json::{json, Value};

#[derive(Clone, Debug)]
pub struct ToolSpec {
    pub name: &'static str,
    pub description: &'static str,
    pub risk: RiskTier,
    pub parameters: Value,
}

pub fn specs() -> Vec<ToolSpec> {
    vec![
        ToolSpec {
            name: "get_guild_info",
            description: "Get current guild basic info.",
            risk: RiskTier::R0Read,
            parameters: json!({"type":"object","properties":{},"additionalProperties":false}),
        },
        ToolSpec {
            name: "list_channels",
            description: "List guild channels.",
            risk: RiskTier::R0Read,
            parameters: json!({"type":"object","properties":{"limit":{"type":"integer"}},"additionalProperties":false}),
        },
        ToolSpec {
            name: "get_channel",
            description: "Get one channel by id.",
            risk: RiskTier::R0Read,
            parameters: json!({"type":"object","properties":{"channel_id":{"type":"string"}},"required":["channel_id"],"additionalProperties":false}),
        },
        ToolSpec {
            name: "get_recent_messages",
            description: "Get recent messages from a channel.",
            risk: RiskTier::R0Read,
            parameters: json!({"type":"object","properties":{"channel_id":{"type":"string"},"limit":{"type":"integer","minimum":1,"maximum":50}},"required":["channel_id"],"additionalProperties":false}),
        },
        ToolSpec {
            name: "get_member",
            description: "Get guild member info by user id.",
            risk: RiskTier::R0Read,
            parameters: json!({"type":"object","properties":{"user_id":{"type":"string"}},"required":["user_id"],"additionalProperties":false}),
        },
        ToolSpec {
            name: "list_roles",
            description: "List guild roles.",
            risk: RiskTier::R0Read,
            parameters: json!({"type":"object","properties":{},"additionalProperties":false}),
        },
        ToolSpec {
            name: "send_message",
            description: "Send a message to a channel.",
            risk: RiskTier::R1LowWrite,
            parameters: json!({"type":"object","properties":{"channel_id":{"type":"string"},"content":{"type":"string"},"reply_to_message_id":{"type":"string"}},"required":["channel_id","content"],"additionalProperties":false}),
        },
        ToolSpec {
            name: "add_reaction",
            description: "Add a reaction to a message.",
            risk: RiskTier::R1LowWrite,
            parameters: json!({"type":"object","properties":{"channel_id":{"type":"string"},"message_id":{"type":"string"},"emoji":{"type":"string"}},"required":["channel_id","message_id","emoji"],"additionalProperties":false}),
        },
        ToolSpec {
            name: "timeout_member",
            description: "Timeout a member for N seconds.",
            risk: RiskTier::R2Mod,
            parameters: json!({"type":"object","properties":{"user_id":{"type":"string"},"duration_seconds":{"type":"integer","minimum":1,"maximum":2419200},"reason":{"type":"string"},"evidence_ids":{"type":"array","items":{"type":"string"}}},"required":["user_id","duration_seconds","reason"],"additionalProperties":false}),
        },
        ToolSpec {
            name: "kick_member",
            description: "Kick a member.",
            risk: RiskTier::R2Mod,
            parameters: json!({"type":"object","properties":{"user_id":{"type":"string"},"reason":{"type":"string"},"evidence_ids":{"type":"array","items":{"type":"string"}}},"required":["user_id","reason"],"additionalProperties":false}),
        },
        ToolSpec {
            name: "ban_member",
            description: "Ban a member.",
            risk: RiskTier::R3HighRisk,
            parameters: json!({"type":"object","properties":{"user_id":{"type":"string"},"reason":{"type":"string"},"delete_message_seconds":{"type":"integer","minimum":0,"maximum":604800},"evidence_ids":{"type":"array","items":{"type":"string"}}},"required":["user_id","reason"],"additionalProperties":false}),
        },
        ToolSpec {
            name: "purge_messages",
            description: "Delete recent messages in a channel.",
            risk: RiskTier::R2Mod,
            parameters: json!({"type":"object","properties":{"channel_id":{"type":"string"},"count":{"type":"integer","minimum":1,"maximum":100},"reason":{"type":"string"},"evidence_ids":{"type":"array","items":{"type":"string"}}},"required":["channel_id","count","reason"],"additionalProperties":false}),
        },
        ToolSpec {
            name: "set_slowmode",
            description: "Set slowmode seconds for a channel.",
            risk: RiskTier::R2Mod,
            parameters: json!({"type":"object","properties":{"channel_id":{"type":"string"},"seconds":{"type":"integer","minimum":0,"maximum":21600},"reason":{"type":"string"}},"required":["channel_id","seconds","reason"],"additionalProperties":false}),
        },
        ToolSpec {
            name: "create_role",
            description: "Create a role.",
            risk: RiskTier::R3HighRisk,
            parameters: json!({"type":"object","properties":{"name":{"type":"string"},"color":{"type":"integer"},"hoist":{"type":"boolean"},"mentionable":{"type":"boolean"},"reason":{"type":"string"}},"required":["name","reason"],"additionalProperties":false}),
        },
        ToolSpec {
            name: "update_role",
            description: "Update a role.",
            risk: RiskTier::R3HighRisk,
            parameters: json!({"type":"object","properties":{"role_id":{"type":"string"},"name":{"type":"string"},"color":{"type":"integer"},"hoist":{"type":"boolean"},"mentionable":{"type":"boolean"},"reason":{"type":"string"}},"required":["role_id","reason"],"additionalProperties":false}),
        },
        ToolSpec {
            name: "delete_role",
            description: "Delete a role.",
            risk: RiskTier::R3HighRisk,
            parameters: json!({"type":"object","properties":{"role_id":{"type":"string"},"reason":{"type":"string"},"confirm_token":{"type":"string"}},"required":["role_id","reason"],"additionalProperties":false}),
        },
        ToolSpec {
            name: "assign_role",
            description: "Assign a role to a member.",
            risk: RiskTier::R2Mod,
            parameters: json!({"type":"object","properties":{"user_id":{"type":"string"},"role_id":{"type":"string"},"reason":{"type":"string"}},"required":["user_id","role_id","reason"],"additionalProperties":false}),
        },
        ToolSpec {
            name: "remove_role",
            description: "Remove a role from a member.",
            risk: RiskTier::R2Mod,
            parameters: json!({"type":"object","properties":{"user_id":{"type":"string"},"role_id":{"type":"string"},"reason":{"type":"string"}},"required":["user_id","role_id","reason"],"additionalProperties":false}),
        },
        ToolSpec {
            name: "create_channel",
            description: "Create a text/voice channel.",
            risk: RiskTier::R3HighRisk,
            parameters: json!({"type":"object","properties":{"name":{"type":"string"},"kind":{"type":"string","enum":["text","voice","category"]},"category_id":{"type":"string"},"topic":{"type":"string"},"reason":{"type":"string"}},"required":["name","kind","reason"],"additionalProperties":false}),
        },
        ToolSpec {
            name: "update_channel",
            description: "Update a channel.",
            risk: RiskTier::R3HighRisk,
            parameters: json!({"type":"object","properties":{"channel_id":{"type":"string"},"name":{"type":"string"},"topic":{"type":"string"},"reason":{"type":"string"}},"required":["channel_id","reason"],"additionalProperties":false}),
        },
        ToolSpec {
            name: "delete_channel",
            description: "Delete a channel.",
            risk: RiskTier::R3HighRisk,
            parameters: json!({"type":"object","properties":{"channel_id":{"type":"string"},"reason":{"type":"string"},"confirm_token":{"type":"string"}},"required":["channel_id","reason"],"additionalProperties":false}),
        },
    ]
}

pub fn openai_tools() -> Vec<Value> {
    specs()
        .into_iter()
        .map(|s| {
            json!({
                "type":"function",
                "function":{
                    "name": s.name,
                    "description": s.description,
                    "parameters": s.parameters
                }
            })
        })
        .collect()
}

pub fn risk_for(name: &str) -> RiskTier {
    specs()
        .into_iter()
        .find(|s| s.name == name)
        .map(|s| s.risk)
        .unwrap_or(RiskTier::R3HighRisk)
}
