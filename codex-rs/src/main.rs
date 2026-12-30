mod agent;
mod config;
mod discord;
mod llm;
mod obs;
mod policy;
mod store;
mod tools;
mod util;

use anyhow::Context as _;
use serenity::all::{Client, GatewayIntents};
use std::sync::Arc;
use tracing::{info, warn};

use crate::agent::runtime::AgentRuntime;
use crate::config::Config;
use crate::discord::events::Handler;
use crate::llm::client::MlpClient;
use crate::store::db::Db;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "codex_rs=info,serenity=warn".into()),
        )
        .init();

    let config = Arc::new(Config::load().context("failed to load config")?);
    let db = Arc::new(
        Db::connect(&config.db_path)
            .await
            .context("failed to connect database")?,
    );
    let llm = Arc::new(MlpClient::new(
        config.mlp_base_url.clone(),
        config.mlp_api_key.clone(),
        config.mlp_model.clone(),
    ));
    let runtime = Arc::new(AgentRuntime::new(
        Arc::clone(&config),
        Arc::clone(&db),
        Arc::clone(&llm),
    ));

    let intents = GatewayIntents::GUILDS
        | GatewayIntents::GUILD_MESSAGES
        | GatewayIntents::GUILD_MEMBERS
        | GatewayIntents::MESSAGE_CONTENT;

    let handler = Handler::new(Arc::clone(&runtime));
    let mut client = Client::builder(&config.discord_token, intents)
        .event_handler(handler)
        .await
        .context("discord client build failed")?;

    info!("starting codex-rs agentic discord bot");
    client
        .start()
        .await
        .context("discord client start failed")?;
    Ok(())
}
