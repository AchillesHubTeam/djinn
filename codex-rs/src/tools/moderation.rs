use anyhow::{anyhow, Context, Result};
use serde_json::{json, Value};
use serenity::all::{
    ChannelId, EditChannel, EditMember, GetMessages, GuildId, Http, Timestamp, UserId,
};

fn parse_u64(v: &Value, field: &str) -> Result<u64> {
    if let Some(n) = v.as_u64() {
        return Ok(n);
    }
    if let Some(s) = v.as_str() {
        return s
            .trim()
            .parse::<u64>()
            .with_context(|| format!("invalid {}: {}", field, s));
    }
    Err(anyhow!("missing/invalid {}", field))
}

fn reason_str(v: Option<&Value>) -> Option<&str> {
    v.and_then(|x| x.as_str())
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
}

pub async fn timeout_member(http: &Http, args: &Value) -> Result<Value> {
    let guild_id = GuildId::new(parse_u64(
        args.get("guild_id")
            .ok_or_else(|| anyhow!("missing guild_id"))?,
        "guild_id",
    )?);
    let user_id = UserId::new(parse_u64(
        args.get("user_id")
            .ok_or_else(|| anyhow!("missing user_id"))?,
        "user_id",
    )?);
    let duration_seconds = args
        .get("duration_seconds")
        .and_then(|v| v.as_u64())
        .ok_or_else(|| anyhow!("missing duration_seconds"))?;
    let reason = reason_str(args.get("reason")).unwrap_or("timeout by agent");

    let until = Timestamp::from_unix_timestamp(
        (chrono::Utc::now().timestamp() + duration_seconds as i64).max(0),
    )
    .map_err(|e| anyhow!("timestamp error: {e}"))?;

    let builder = EditMember::new()
        .disable_communication_until_datetime(until)
        .audit_log_reason(reason);
    guild_id.edit_member(http, user_id, builder).await?;

    Ok(
        json!({"ok": true, "action":"timeout_member","guild_id":guild_id.get(),"user_id":user_id.get(),"duration_seconds":duration_seconds,"reason":reason}),
    )
}

pub async fn kick_member(http: &Http, args: &Value) -> Result<Value> {
    let guild_id = GuildId::new(parse_u64(
        args.get("guild_id")
            .ok_or_else(|| anyhow!("missing guild_id"))?,
        "guild_id",
    )?);
    let user_id = UserId::new(parse_u64(
        args.get("user_id")
            .ok_or_else(|| anyhow!("missing user_id"))?,
        "user_id",
    )?);
    let reason = reason_str(args.get("reason")).unwrap_or("kick by agent");
    guild_id.kick_with_reason(http, user_id, reason).await?;
    Ok(
        json!({"ok": true, "action":"kick_member","guild_id":guild_id.get(),"user_id":user_id.get(),"reason":reason}),
    )
}

pub async fn ban_member(http: &Http, args: &Value) -> Result<Value> {
    let guild_id = GuildId::new(parse_u64(
        args.get("guild_id")
            .ok_or_else(|| anyhow!("missing guild_id"))?,
        "guild_id",
    )?);
    let user_id = UserId::new(parse_u64(
        args.get("user_id")
            .ok_or_else(|| anyhow!("missing user_id"))?,
        "user_id",
    )?);
    let delete_message_seconds = args
        .get("delete_message_seconds")
        .and_then(|v| v.as_u64())
        .unwrap_or(0) as u32;
    let reason = reason_str(args.get("reason")).unwrap_or("ban by agent");
    let days = (delete_message_seconds / 86_400).min(7) as u8;
    guild_id
        .ban_with_reason(http, user_id, days, reason)
        .await?;
    Ok(
        json!({"ok": true, "action":"ban_member","guild_id":guild_id.get(),"user_id":user_id.get(),"delete_message_days":days,"reason":reason}),
    )
}

pub async fn purge_messages(http: &Http, args: &Value) -> Result<Value> {
    let channel_id = ChannelId::new(parse_u64(
        args.get("channel_id")
            .ok_or_else(|| anyhow!("missing channel_id"))?,
        "channel_id",
    )?);
    let count = args
        .get("count")
        .and_then(|v| v.as_u64())
        .unwrap_or(0)
        .clamp(1, 100) as u8;
    let _reason = reason_str(args.get("reason")).unwrap_or("purge by agent");

    let msgs = channel_id
        .messages(http, GetMessages::new().limit(count))
        .await?;
    let ids: Vec<_> = msgs.iter().map(|m| m.id).collect();
    let deleted = ids.len();
    if !ids.is_empty() {
        channel_id.delete_messages(http, &ids).await?;
    }
    Ok(
        json!({"ok": true, "action":"purge_messages","channel_id":channel_id.get(),"deleted":deleted}),
    )
}

pub async fn set_slowmode(http: &Http, args: &Value) -> Result<Value> {
    let channel_id = ChannelId::new(parse_u64(
        args.get("channel_id")
            .ok_or_else(|| anyhow!("missing channel_id"))?,
        "channel_id",
    )?);
    let seconds = args
        .get("seconds")
        .and_then(|v| v.as_u64())
        .unwrap_or(0)
        .min(21_600) as u16;
    let reason = reason_str(args.get("reason")).unwrap_or("slowmode by agent");
    let builder = EditChannel::new().rate_limit_per_user(seconds);
    channel_id
        .edit(http, builder)
        .await
        .with_context(|| format!("failed to set slowmode on {channel_id} reason={reason}"))?;
    Ok(
        json!({"ok": true, "action":"set_slowmode","channel_id":channel_id.get(),"seconds":seconds,"reason":reason}),
    )
}
