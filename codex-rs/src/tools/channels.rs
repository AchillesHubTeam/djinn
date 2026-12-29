use serenity::builder::{CreateChannel, EditChannel};
use serenity::model::channel::{Channel, ChannelType, GuildChannel};
use serenity::model::id::{ChannelId, GuildId};
use serenity::prelude::Context;
use serenity::Error as SerenityError;

/// Creates a Discord channel in the given guild.
pub async fn create_channel(
    ctx: &Context,
    guild_id: GuildId,
    name: &str,
    kind: ChannelType,
    reason: Option<&str>,
) -> Result<GuildChannel, SerenityError> {
    let mut builder = CreateChannel::new(name).kind(kind);
    if let Some(reason) = reason {
        builder = builder.audit_log_reason(reason);
    }
    guild_id.create_channel(&ctx.http, builder).await
}

/// Updates a Discord channel's basic fields.
pub async fn update_channel(
    ctx: &Context,
    channel_id: ChannelId,
    name: Option<String>,
    topic: Option<String>,
    reason: Option<&str>,
) -> Result<GuildChannel, SerenityError> {
    let mut builder = EditChannel::new();
    if let Some(name) = name {
        builder = builder.name(name);
    }
    if let Some(topic) = topic {
        builder = builder.topic(topic);
    }
    if let Some(reason) = reason {
        builder = builder.audit_log_reason(reason);
    }
    channel_id.edit(&ctx.http, builder).await
}

/// Deletes a Discord channel.
pub async fn delete_channel(
    ctx: &Context,
    channel_id: ChannelId,
    reason: Option<&str>,
) -> Result<Channel, SerenityError> {
    ctx.http.delete_channel(channel_id, reason).await
}
