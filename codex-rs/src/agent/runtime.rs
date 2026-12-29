use crate::config::Config;
use crate::llm::client::MlpClient;
use crate::llm::prompt::SYSTEM_PROMPT;
use crate::store::db::Db;
use serenity::all::{Context, Message};

pub struct Agent {
    cfg: Config,
    db: Db,
    llm: MlpClient,
}

impl Agent {
    pub fn new(cfg: Config, db: Db, llm: MlpClient) -> Self {
        Self { cfg, db, llm }
    }

    pub fn config(&self) -> &Config {
        &self.cfg
    }

    pub fn db(&self) -> &Db {
        &self.db
    }

    pub fn llm(&self) -> &MlpClient {
        &self.llm
    }

    pub async fn handle_message(
        &self,
        _ctx: &Context,
        msg: &Message,
    ) -> anyhow::Result<Option<String>> {
        let content = msg.content.trim();
        if content.is_empty() {
            return Ok(None);
        }

        let author = msg.author.name.as_str();
        let user_text = format!("{author}: {content}");
        let reply = self.llm.chat(SYSTEM_PROMPT, &user_text).await?;
        let reply = reply.trim().to_string();
        if reply.is_empty() {
            Ok(None)
        } else {
            Ok(Some(reply))
        }
    }
}
