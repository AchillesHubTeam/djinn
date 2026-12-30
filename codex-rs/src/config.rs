use std::env;

#[derive(Clone, Debug)]
pub struct Config {
    pub discord_token: String,
    pub owner_id: u64,
    pub mlp_base_url: String,
    pub mlp_api_key: String,
    pub mlp_model: String,
    pub mlp_mode: String,
    pub mlp_timeout_ms: u64,
    pub mlp_max_tokens: u32,
    pub mlp_temperature: f32,
    pub agent_max_rounds: usize,
    pub agent_max_tool_calls: usize,
    pub public_mode: bool,
    pub database_url: String,
}

impl Config {
    pub fn load() -> anyhow::Result<Self> {
        Self::from_env()
    }

    pub fn from_env() -> anyhow::Result<Self> {
        let discord_token = required("DISCORD_TOKEN")?;
        let owner_id = required("OWNER_ID")?
            .parse::<u64>()
            .map_err(|_| anyhow::anyhow!("OWNER_ID must be a Discord user id (u64)"))?;
        let mlp_base_url = env_or("MLP_BASE_URL", "https://ptero.pro/wp-json/mlp/v1");
        let mlp_api_key = required("MLP_API_KEY")?;
        let mlp_model = env_or("MLP_MODEL", "gpt-6-luna:voyageage");
        let mlp_mode = env_or("MLP_MODE", "fast");
        let mlp_timeout_ms = env_or("MLP_TIMEOUT_MS", "20000").parse().unwrap_or(20_000);
        let mlp_max_tokens = env_or("MLP_MAX_TOKENS", "512").parse().unwrap_or(512);
        let mlp_temperature = env_or("MLP_TEMPERATURE", "0.2").parse().unwrap_or(0.2);
        let agent_max_rounds = env_or("AGENT_MAX_ROUNDS", "5").parse().unwrap_or(5);
        let agent_max_tool_calls = env_or("AGENT_MAX_TOOL_CALLS", "12").parse().unwrap_or(12);
        let public_mode = env_or("AGENT_PUBLIC_MODE", "false")
            .parse()
            .unwrap_or(false);
        let database_url = env_or("DATABASE_URL", "sqlite:codex_agent.db");
        Ok(Self {
            discord_token,
            owner_id,
            mlp_base_url,
            mlp_api_key,
            mlp_model,
            mlp_mode,
            mlp_timeout_ms,
            mlp_max_tokens,
            mlp_temperature,
            agent_max_rounds,
            agent_max_tool_calls,
            public_mode,
            database_url,
        })
    }
}

fn required(key: &str) -> anyhow::Result<String> {
    env::var(key).map_err(|_| anyhow::anyhow!("Missing required env var: {key}"))
}

fn env_or(key: &str, default: &str) -> String {
    env::var(key).unwrap_or_else(|_| default.to_string())
}
