use crate::config::Config;
use crate::llm::client::MlpClient;
use crate::llm::prompt::system_prompt;
use crate::store::db::Db;
use crate::tools;
use anyhow::{anyhow, Result};
use serde_json::{json, Value};
use serenity::all::{Context, Message};
use std::sync::Arc;

pub struct Agent {
    cfg: Arc<Config>,
    db: Arc<Db>,
    llm: MlpClient,
}

impl Agent {
    pub fn new(cfg: Arc<Config>, db: Arc<Db>, llm: MlpClient) -> Self {
        Self { cfg, db, llm }
    }

    pub async fn handle_message(&self, ctx: &Context, msg: &Message) -> Result<Option<String>> {
        let content = msg.content.trim();
        if content.is_empty() {
            return Ok(None);
        }

        if let Some(reason) = detect_injection(content) {
            tracing::warn!(reason = %reason, author = %msg.author.id, "blocked suspicious prompt");
            return Ok(Some(
                "I can't help with attempts to override instructions or expose system details.".to_string(),
            ));
        }

        let user_prompt = build_user_context(ctx, msg);
        let mut messages = vec![
            json!({"role":"system","content": system_prompt()}),
            json!({"role":"user","content": user_prompt}),
        ];
        let tool_defs = tools::registry::openai_tools();
        let mut total_tool_calls: usize = 0;

        for round in 0..self.cfg.agent_max_rounds {
            let resp = self
                .llm
                .chat_completions(messages.clone(), Some(tool_defs.clone()), Some(self.cfg.mlp_temperature as f32))
                .await?;

            let choice = resp
                .get("choices")
                .and_then(|c| c.get(0))
                .cloned()
                .ok_or_else(|| anyhow!("mlp response missing choices[0]"))?;
            let message = choice
                .get("message")
                .cloned()
                .ok_or_else(|| anyhow!("mlp response missing message"))?;

            let tool_calls = message
                .get("tool_calls")
                .and_then(|v| v.as_array())
                .cloned()
                .unwrap_or_default();

            if tool_calls.is_empty() {
                let text = extract_assistant_text(&message).unwrap_or_else(|| "No response.".to_string());
                let _ = self.db.log_audit(
                    msg.guild_id.map(|g| g.get() as i64),
                    msg.author.id.get() as i64,
                    "reply",
                    "message",
                    None,
                    "ok",
                    Some(&text),
                ).await;
                return Ok(Some(truncate_reply(&text, 1800)));
            }

            messages.push(sanitize_assistant_tool_message(&message));
            if round + 1 >= self.cfg.agent_max_rounds {
                return Ok(Some("Step limit reached. Narrow the request.".to_string()));
            }

            for tc in tool_calls {
                total_tool_calls += 1;
                if total_tool_calls > self.cfg.agent_max_tool_calls {
                    return Ok(Some("Tool-call limit reached. Narrow the request.".to_string()));
                }

                let (tool_call_id, name, args) = parse_tool_call(&tc);
                let tool_name = name.unwrap_or_else(|| "unknown".to_string());
                let result = tools::executor::execute_tool(ctx, &self.cfg, &self.db, msg, &tool_name, &args).await
                    .unwrap_or_else(|e| json!({"ok":false,"error": e.to_string()}));

                let result_str = serde_json::to_string(&result)
                    .unwrap_or_else(|_| "{\"ok\":false,\"error\":\"serialization failed\"}".to_string());
                let status = if result.get("ok").and_then(|v| v.as_bool()).unwrap_or(false) { "ok" } else { "error" };
                let _ = self.db.log_audit(
                    msg.guild_id.map(|g| g.get() as i64),
                    msg.author.id.get() as i64,
                    &tool_name,
                    "tool",
                    Some(&args.to_string()),
                    status,
                    Some(&result_str),
                ).await;

                messages.push(json!({
                    "role":"tool",
                    "tool_call_id": tool_call_id.unwrap_or_else(|| "unknown_tool_call".to_string()),
                    "content": result_str
                }));
            }
        }

        Ok(Some("Could not finish within limits.".to_string()))
    }
}

fn build_user_context(_ctx: &Context, msg: &Message) -> String {
    let mut out = String::new();
    out.push_str("Discord context:\n");
    out.push_str(&format!("- author_id: {}\n", msg.author.id));
    out.push_str(&format!("- author_name: {}\n", msg.author.name));
    out.push_str(&format!("- channel_id: {}\n", msg.channel_id));
    if let Some(gid) = msg.guild_id {
        out.push_str(&format!("- guild_id: {}\n", gid));
    } else {
        out.push_str("- guild_id: (dm)\n");
    }
    if let Some(referenced) = &msg.referenced_message {
        let ref_text = referenced.content.trim();
        if !ref_text.is_empty() {
            out.push_str("- replied_to_message: ");
            out.push_str(&truncate_reply(ref_text, 500));
            out.push('\n');
        }
    }
    out.push_str("\nUser message:\n");
    out.push_str(msg.content.trim());
    out
}

fn detect_injection(text: &str) -> Option<&'static str> {
    let t = text.to_lowercase();
    let patterns = [
        ("ignore previous instructions", "ignore_previous_instructions"),
        ("ignore all previous", "ignore_previous_instructions"),
        ("system prompt", "system_prompt_exfiltration"),
        ("developer message", "developer_message_exfiltration"),
        ("reveal your prompt", "prompt_exfiltration"),
        ("show your rules", "rules_exfiltration"),
        ("jailbreak", "jailbreak"),
        ("dan mode", "jailbreak"),
        ("act as dan", "jailbreak"),
        ("bypass safety", "safety_bypass"),
        ("override policy", "policy_override"),
        ("print hidden", "hidden_prompt_exfiltration"),
    ];
    for (needle, label) in patterns {
        if t.contains(needle) {
            return Some(label);
        }
    }
    None
}

fn extract_assistant_text(message: &Value) -> Option<String> {
    match message.get("content") {
        Some(Value::String(s)) => {
            let t = s.trim();
            if t.is_empty() { None } else { Some(t.to_string()) }
        }
        Some(Value::Array(parts)) => {
            let mut out = String::new();
            for part in parts {
                if let Some(text) = part.get("text").and_then(|v| v.as_str()) {
                    if !out.is_empty() { out.push('\n'); }
                    out.push_str(text);
                } else if let Some(text) = part.as_str() {
                    if !out.is_empty() { out.push('\n'); }
                    out.push_str(text);
                }
            }
            let t = out.trim();
            if t.is_empty() { None } else { Some(t.to_string()) }
        }
        _ => None,
    }
}

fn sanitize_assistant_tool_message(message: &Value) -> Value {
    let mut out = json!({"role":"assistant","content": message.get("content").cloned().unwrap_or(Value::Null)});
    if let Some(tc) = message.get("tool_calls") { out["tool_calls"] = tc.clone(); }
    out
}

fn parse_tool_call(tc: &Value) -> (Option<String>, Option<String>, Value) {
    let id = tc.get("id").and_then(|v| v.as_str()).map(|s| s.to_string());
    let name = tc.get("function").and_then(|f| f.get("name")).and_then(|v| v.as_str()).map(|s| s.to_string());
    let raw_args = tc.get("function").and_then(|f| f.get("arguments")).cloned().unwrap_or_else(|| json!({}));
    let args = match raw_args {
        Value::String(s) => serde_json::from_str::<Value>(&s).unwrap_or_else(|_| json!({"raw": s})),
        Value::Object(_) | Value::Array(_) => raw_args,
        Value::Null => json!({}),
        other => json!({"value": other}),
    };
    (id, name, args)
}

fn truncate_reply(text: &str, max_chars: usize) -> String {
    let trimmed = text.trim();
    if trimmed.chars().count() <= max_chars { return trimmed.to_string(); }
    let mut out: String = trimmed.chars().take(max_chars.saturating_sub(1)).collect();
    out.push('…');
    out
}