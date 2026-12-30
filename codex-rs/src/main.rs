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

use crate::agent::runtime::Agent;
use crate::config::Config;
use crate::discord::BotHandler;
use crate::llm::client::MlpClient;
use crate::store::db::Db;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();
    obs::logger::init();

    let config = Arc::new(Config::from_env().context(
        "missing/invalid env (need DISCORD_TOKEN, OWNER_DISCORD_ID, MLP_BASE_URL, MLP_API_KEY, MLP_MODEL)",
    )?);

    let db = Db::open(&config.db_path).await?;
    match db.cleanup_expired(config.store_retention_days).await {
        Ok(deleted) => info!(
            deleted = ?deleted,
            retention_days = config.store_retention_days,
            "db retention cleanup complete"
        ),
        Err(e) => warn!(error = %e, "db retention cleanup failed"),
    }

    let llm = MlpClient::new(config.clone());

    let agent = Arc::new(Agent::new(config.clone(), db.clone(), llm));

    let intents = GatewayIntents::GUILDS
        | GatewayIntents::GUILD_MESSAGES
        | GatewayIntents::GUILD_MEMBERS
        | GatewayIntents::MESSAGE_CONTENT;

    let mut client = Client::builder(&config.discord_token, intents)
        .event_handler(BotHandler::new(agent, config.clone(), db.clone()))
        .await
        .context("discord client build failed")?;

    info!("starting codex-rs agentic discord bot");
    client.start().await.context("discord client start failed")?;
    Ok(())
}