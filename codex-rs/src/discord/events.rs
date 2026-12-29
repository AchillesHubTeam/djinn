use std::sync::Arc;

use serenity::all::{
    Command, Context, CreateInteractionResponse, CreateInteractionResponseMessage, EventHandler,
    Interaction, Message, Ready,
};
use serenity::async_trait;

use crate::agent::runtime::Agent;
use crate::policy::engine::{can_use_bot, AuthzContext};
use crate::policy::whitelist;

pub struct BotHandler {
    agent: Arc<Agent>,
}

impl BotHandler {
    pub fn new(agent: Arc<Agent>) -> Self {
        Self { agent }
    }

    fn bot_mention_strings(&self, ctx: &Context, msg: &Message) -> Vec<String> {
        let Some(me) = ctx.cache.current_user() else {
            return Vec::new();
        };
        let id = me.id.get();
        let mut mentions = vec![format!("<@{id}>"), format!("<@!{id}>")];

        // In guilds, also accept the nickname mention form with the bot's guild display name.
        // Discord mention parsing is handled by starts-with checks below.
        if let Some(guild) = msg.guild(&ctx.cache) {
            if let Some(member) = guild.members.get(&me.id) {
                if let Some(nick) = &member.nick {
                    // Not a real mention string, but used for conservative starts-with checks is not needed.
                    // Keep mention list to actual mention tokens only.
                    let _ = nick;
                }
            }
        }

        mentions
    }

    fn is_bot_mentioned(&self, ctx: &Context, msg: &Message) -> bool {
        let Some(me) = ctx.cache.current_user() else {
            return false;
        };
        if msg.mentions_user_id(me.id) {
            return true;
        }
        let lower = msg.content.to_lowercase();
        self.bot_mention_strings(ctx, msg)
            .into_iter()
            .any(|m| lower.contains(&m.to_lowercase()))
    }

    fn starts_with_bot_mention(&self, ctx: &Context, msg: &Message) -> bool {
        let trimmed = msg.content.trim_start().to_lowercase();
        self.bot_mention_strings(ctx, msg)
            .into_iter()
            .any(|m| trimmed.starts_with(&m.to_lowercase()))
    }

    fn strip_bot_mention(&self, ctx: &Context, content: &str) -> String {
        let mut out = content.trim().to_string();
        let Some(me) = ctx.cache.current_user() else {
            return out;
        };
        for mention in [
            format!("<@{}>", me.id.get()),
            format!("<@!{}>", me.id.get()),
        ] {
            if out.starts_with(&mention) {
                out = out[mention.len()..].trim_start().to_string();
                break;
            }
            // Case-insensitive fallback
            let lower = out.to_lowercase();
            let mlow = mention.to_lowercase();
            if lower.starts_with(&mlow) {
                out = out[mention.len()..].trim_start().to_string();
                break;
            }
        }
        out
    }

    fn should_handle(&self, ctx: &Context, msg: &Message) -> bool {
        if msg.author.bot {
            return false;
        }

        // Ignore our own messages.
        if let Some(me) = ctx.cache.current_user() {
            if msg.author.id == me.id {
                return false;
            }
        }

        let is_dm = msg.guild_id.is_none();
        let mentioned = self.is_bot_mentioned(ctx, msg);
        let starts_with_mention = self.starts_with_bot_mention(ctx, msg);

        // Only respond when mentioned, or DM, or guild message starting with bot mention.
        is_dm || mentioned || starts_with_mention
    }

    async fn handle_message_event(&self, ctx: &Context, msg: &Message) {
        if !self.should_handle(ctx, msg) {
            return;
        }

        let is_dm = msg.guild_id.is_none();
        let is_owner = msg.author.id.get() == self.agent.config().owner_id;

        let (is_user_whitelisted, is_role_whitelisted, has_admin) = match msg.guild_id {
            Some(guild_id) => {
                let uid = msg.author.id.get();
                let mut user_ok = self
                    .agent
                    .db()
                    .is_user_whitelisted(guild_id.get(), uid)
                    .await
                    .unwrap_or(false);

                let mut role_ok = false;
                let mut has_admin = false;
                if let Some(member) = &msg.member {
                    has_admin = member
                        .permissions
                        .map(|p| p.administrator())
                        .unwrap_or(false);
                    let role_ids = member.roles.clone();
                    for role_id in role_ids {
                        if self
                            .agent
                            .db()
                            .is_role_whitelisted(guild_id.get(), role_id.get())
                            .await
                            .unwrap_or(false)
                        {
                            role_ok = true;
                            break;
                        }
                    }
                } else if let Ok(member) = guild_id.member(&ctx.http, msg.author.id).await {
                    has_admin = member
                        .permissions(&ctx.cache)
                        .map(|p| p.administrator())
                        .unwrap_or(false);
                    for role_id in member.roles.clone() {
                        if self
                            .agent
                            .db()
                            .is_role_whitelisted(guild_id.get(), role_id.get())
                            .await
                            .unwrap_or(false)
                        {
                            role_ok = true;
                            break;
                        }
                    }
                } else if let Ok(member) = guild_id.member(&ctx.http, msg.author.id).await {
                    has_admin = member
                        .permissions(&ctx.cache)
                        .map(|p| p.administrator())
                        .unwrap_or(false);
                    for role_id in &member.roles {
                        if self
                            .agent
                            .db()
                            .is_role_whitelisted(guild_id.get(), role_id.get())
                            .await
                            .unwrap_or(false)
                        {
                            role_ok = true;
                            break;
                        }
                    }
                }

                (user_ok, role_ok, has_admin)
            }
            None => {
                // DMs: no guild roles/admin context. Owner/whitelist checks still apply.
                let user_ok = self.agent.db().is_user_whitelisted(0, msg.author.id.get()).await.unwrap_or(false);
                (user_ok, false, false)
            }
        };

        let authz = AuthzContext {
            is_owner,
            is_user_whitelisted,
            is_role_whitelisted,
            has_admin,
        };

        if !can_use_bot(self.agent.config(), &authz) {
            return;
        }

        // Build clean prompt content (strip leading mention in guild messages).
        let cleaned = if is_dm {
            msg.content.trim().to_string()
        } else {
            let stripped = self.strip_bot_mention(ctx, &msg.content);
            if stripped.is_empty() {
                // Mention-only message: give the agent a minimal prompt.
                "Hello".to_string()
            } else {
                stripped
            }
        };

        let reply = match self.agent.reply(&msg.author.name, &cleaned).await {
            Ok(Some(text)) if !text.trim().is_empty() => text,
            Ok(_) => return,
            Err(e) => {
                eprintln!("agent error: {e}");
                "I hit an internal error while processing that request.".to_string()
            }
        };

        // Discord message limit is 2000 chars.
        let reply = if reply.chars().count() > 1900 {
            reply.chars().take(1900).collect::<String>()
        } else {
            reply
        };

        if let Err(e) = msg.reply(&ctx.http, reply).await {
            eprintln!("failed to send reply: {e}");
        }
    }
}

#[async_trait]
impl EventHandler for BotHandler {
    async fn ready(&self, ctx: Context, ready: Ready) {
        println!("Logged in as {}", ready.user.name);

        // Register slash commands globally (whitelist management).
        let commands = whitelist::register_commands();
        for cmd in commands {
            if let Err(e) = Command::create_global_command(&ctx.http, cmd).await {
                eprintln!("failed to register global command: {e}");
            }
        }
    }

    async fn message(&self, ctx: Context, msg: Message) {
        self.handle_message_event(&ctx, &msg).await;
    }

    async fn interaction_create(&self, ctx: Context, interaction: Interaction) {
        if let Interaction::Command(cmd) = interaction {
            match cmd.data.name.as_str() {
                "whitelist" => {
                    if let Err(e) =
                        whitelist::handle_whitelist_command(&ctx, &cmd, &self.agent).await
                    {
                        let _ = cmd
                            .create_response(
                                &ctx.http,
                                CreateInteractionResponse::Message(
                                    CreateInteractionResponseMessage::new()
                                        .content(format!("Error: {e}"))
                                        .ephemeral(true),
                                ),
                            )
                            .await;
                    }
                }
                _ => {
                    let _ = cmd
                        .create_response(
                            &ctx.http,
                            CreateInteractionResponse::Message(
                                CreateInteractionResponseMessage::new()
                                    .content("Unknown command.")
                                    .ephemeral(true),
                            ),
                        )
                        .await;
                }
            }
        }
    }
}
