mod agent;
mod config;
mod discord;
mod llm;
mod obs;
mod policy;
mod store;
mod tools;
mod util;

use std::sync::Arc;

use serenity::model::gateway::GatewayIntents;
use serenity::Client;

use crate::agent::Agent;
use crate::config::Config;
use crate::discord::BotHandler;
use crate::llm::client::MlpClient;
use crate::store::db::Db;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();

    let config = Config::load()?;
    let db = Db::connect(&config.database_url).await?;
    let llm = MlpClient::new(&config);
    let agent = Arc::new(Agent::new(config.clone(), db, llm));

    let intents = GatewayIntents::GUILDS
        | GatewayIntents::GUILD_MESSAGES
        | GatewayIntents::MESSAGE_CONTENT
        | GatewayIntents::GUILD_MEMBERS;

    let handler = BotHandler::new(Arc::clone(&agent));

    let mut client = Client::builder(&config.discord_token, intents)
        .event_handler(handler)
        .await?;

    client.start().await?;
    Ok(())
}

