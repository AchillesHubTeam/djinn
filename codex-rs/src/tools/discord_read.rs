use anyhow::Context as _;
use serde_json::{json, Value};
use serenity::all::{ChannelId, Context, GetMessages, GuildId, MessageId, UserId};

pub async fn get_guild_info(ctx: &Context, guild_id: GuildId) -> anyhow::Result<Value> {
    let g = guild_id
        .to_partial_guild(&ctx.http)
        .await
        .context("fetch guild")?;
    Ok(json!({
        "id": g.id.to_string(),
        "name": g.name,
        "owner_id": g.owner_id.to_string(),
        "member_count": g.approximate_member_count,
        "roles_count": g.roles.len(),
        "channels_count": g.channels(&ctx.http).await.map(|m| m.len()).unwrap_or(0),
    }))
}

pub async fn list_channels(
    ctx: &Context,
    guild_id: GuildId,
    limit: usize,
) -> anyhow::Result<Value> {
    let mut chans = guild_id
        .channels(&ctx.http)
        .await
        .context("list channels")?;
    let mut items: Vec<_> = chans
        .drain()
        .map(|(id, c)| {
            json!({
                "id": id.to_string(),
                "name": c.name,
                "kind": format!("{:?}", c.kind),
                "parent_id": c.parent_id.map(|p| p.to_string()),
                "position": c.position,
            })
        })
        .collect();
    items.sort_by(|a, b| a["position"].as_i64().cmp(&b["position"].as_i64()));
    items.truncate(limit.clamp(1, 100));
    Ok(json!({"channels": items, "count": items.len()}))
}

pub async fn get_channel(ctx: &Context, channel_id: ChannelId) -> anyhow::Result<Value> {
    let ch = channel_id
        .to_channel(&ctx.http)
        .await
        .context("get channel")?;
    let guild_ch = ch.guild().context("not a guild channel")?;
    Ok(json!({
        "id": guild_ch.id.to_string(),
        "name": guild_ch.name,
        "kind": format!("{:?}", guild_ch.kind),
        "topic": guild_ch.topic,
        "parent_id": guild_ch.parent_id.map(|p| p.to_string()),
        "nsfw": guild_ch.nsfw,
        "rate_limit_per_user": guild_ch.rate_limit_per_user,
    }))
}

pub async fn get_recent_messages(
    ctx: &Context,
    channel_id: ChannelId,
    limit: u8,
) -> anyhow::Result<Value> {
    let msgs = channel_id
        .messages(&ctx.http, GetMessages::new().limit(limit.clamp(1, 50)))
        .await
        .context("fetch messages")?;
    let items: Vec<_> = msgs
        .into_iter()
        .map(|m| {
            json!({
                "id": m.id.to_string(),
                "author_id": m.author.id.to_string(),
                "author": m.author.name,
                "content": m.content,
                "timestamp": m.timestamp.to_string(),
                "attachments": m.attachments.iter().map(|a| a.url.clone()).collect::<Vec<_>>(),
            })
        })
        .collect();
    Ok(json!({"messages": items, "count": items.len()}))
}

pub async fn get_member(
    ctx: &Context,
    guild_id: GuildId,
    user_id: UserId,
) -> anyhow::Result<Value> {
    let m = guild_id
        .member(&ctx.http, user_id)
        .await
        .context("fetch member")?;
    let roles: Vec<String> = m.roles.iter().map(|r| r.to_string()).collect();
    Ok(json!({
        "user_id": m.user.id.to_string(),
        "name": m.user.name,
        "nick": m.nick,
        "is_bot": m.user.bot,
        "roles": roles,
        "joined_at": m.joined_at.map(|t| t.to_string()),
        "communication_disabled_until": m.communication_disabled_until.map(|t| t.to_string()),
        "permissions": m.permissions(&ctx.cache).ok().map(|p| p.bits()),
    }))
}

pub async fn list_roles(ctx: &Context, guild_id: GuildId) -> anyhow::Result<Value> {
    let roles = guild_id.roles(&ctx.http).await.context("list roles")?;
    let mut items: Vec<_> = roles
        .into_iter()
        .map(|(id, r)| {
            json!({
                "id": id.to_string(),
                "name": r.name,
                "color": r.colour.0,
                "hoist": r.hoist,
                "mentionable": r.mentionable,
                "position": r.position,
                "permissions": r.permissions.bits(),
                "managed": r.managed,
            })
        })
        .collect();
    items.sort_by(|a, b| b["position"].as_i64().cmp(&a["position"].as_i64()));
    Ok(json!({"roles": items, "count": items.len()}))
}

pub fn parse_channel_id(s: &str) -> anyhow::Result<ChannelId> {
    Ok(ChannelId::new(s.parse().context("invalid channel_id")?))
}

pub fn parse_user_id(s: &str) -> anyhow::Result<UserId> {
    Ok(UserId::new(s.parse().context("invalid user_id")?))
}

pub fn parse_message_id(s: &str) -> anyhow::Result<MessageId> {
    Ok(MessageId::new(s.parse().context("invalid message_id")?))
}
