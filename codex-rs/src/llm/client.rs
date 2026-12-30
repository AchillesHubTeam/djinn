use anyhow::{anyhow, Context, Result};
use reqwest::Client;
use serde_json::{json, Value};
use std::time::Duration;

pub struct MlpClient {
    http: Client,
    base: String,
    key: String,
    model: String,
    mode: String,
    max_tokens: u32,
    temperature: f32,
}

impl MlpClient {
    pub fn new(cfg: &crate::config::Config) -> Self {
        let http = Client::builder()
            .timeout(Duration::from_millis(cfg.mlp_timeout_ms))
            .build()
            .unwrap_or_else(|_| Client::new());

        Self {
            http,
            base: cfg.mlp_base_url.trim_end_matches('/').to_string(),
            key: cfg.mlp_api_key.clone(),
            model: cfg.mlp_model.clone(),
            mode: cfg.mlp_mode.clone(),
            max_tokens: cfg.mlp_max_tokens,
            temperature: cfg.mlp_temperature,
        }
    }

    pub async fn chat_completion(&self, messages: Vec<Value>, tools: Vec<Value>) -> Result<Value> {
        let url = format!("{}/chat/completions", self.base);
        let mut body = json!({
            "model": self.model,
            "messages": messages,
            "mode": self.mode,
            "max_tokens": self.max_tokens,
            "temperature": self.temperature,
            "stream": false
        });
        if !tools.is_empty() {
            body["tools"] = json!(tools);
            body["tool_choice"] = json!("auto");
        }

        let resp = self
            .http
            .post(&url)
            .bearer_auth(&self.key)
            .json(&body)
            .send()
            .await
            .context("failed to send chat completion request")?;

        let status = resp.status();
        let text = resp
            .text()
            .await
            .context("failed to read chat completion response body")?;

        if !status.is_success() {
            return Err(anyhow!(
                "chat completion request failed ({}): {}",
                status,
                text
            ));
        }

        let parsed: Value = serde_json::from_str(&text)
            .context("failed to parse chat completion response as JSON")?;

        parsed
            .get("choices")
            .and_then(|choices| choices.get(0))
            .and_then(|choice| choice.get("message"))
            .cloned()
            .ok_or_else(|| anyhow!("missing choices[0].message in chat completion response"))
    }

    pub async fn chat(&self, system_prompt: &str, user_text: &str) -> Result<String> {
        let messages = vec![
            json!({"role": "system", "content": system_prompt}),
            json!({"role": "user", "content": user_text}),
        ];
        let msg = self.chat_completion(messages, Vec::new()).await?;
        let text = simple_text(&msg);
        if text.trim().is_empty() {
            return Err(anyhow!("empty model response"));
        }
        Ok(text)
    }
}

pub fn simple_text(msg: &Value) -> String {
    match msg.get("content") {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Array(parts)) => {
            let mut out = String::new();
            for part in parts {
                if let Some(text) = part.get("text").and_then(Value::as_str) {
                    out.push_str(text);
                } else if let Some(text) = part.as_str() {
                    out.push_str(text);
                }
            }
            out
        }
        _ => String::new(),
    }
}
