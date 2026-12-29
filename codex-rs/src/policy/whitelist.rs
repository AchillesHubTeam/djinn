use crate::{config::Config, store::db::Db};
use serenity::all::{
    CommandInteraction, CommandOptionType, Context, CreateCommand, CreateCommandOption,
    CreateInteractionResponse, CreateInteractionResponseMessage, Permissions,
};

pub fn register_commands() -> Vec<CreateCommand> {
    vec![
        CreateCommand::new("whitelist")
            .description("Manage bot user whitelist (owner only)")
            .default_member_permissions(Permissions::ADMINISTRATOR)
            .add_option(
                CreateCommandOption::new(CommandOptionType::SubCommand, "add", "Add user")
                    .add_sub_option(
                        CreateCommandOption::new(
                            CommandOptionType::User,
                            "user",
                            "User to whitelist",
                        )
                        .required(true),
                    ),
            )
            .add_option(
                CreateCommandOption::new(CommandOptionType::SubCommand, "remove", "Remove user")
                    .add_sub_option(
                        CreateCommandOption::new(CommandOptionType::User, "user", "User to remove")
                            .required(true),
                    ),
            )
            .add_option(CreateCommandOption::new(
                CommandOptionType::SubCommand,
                "list",
                "List whitelisted users",
            )),
        CreateCommand::new("rolewhitelist")
            .description("Manage bot role whitelist (owner only)")
            .default_member_permissions(Permissions::ADMINISTRATOR)
            .add_option(
                CreateCommandOption::new(CommandOptionType::SubCommand, "add", "Add role")
                    .add_sub_option(
                        CreateCommandOption::new(
                            CommandOptionType::Role,
                            "role",
                            "Role to whitelist",
                        )
                        .required(true),
                    ),
            )
            .add_option(
                CreateCommandOption::new(CommandOptionType::SubCommand, "remove", "Remove role")
                    .add_sub_option(
                        CreateCommandOption::new(CommandOptionType::Role, "role", "Role to remove")
                            .required(true),
                    ),
            )
            .add_option(CreateCommandOption::new(
                CommandOptionType::SubCommand,
                "list",
                "List whitelisted roles",
            )),
    ]
}

pub async fn handle(
    ctx: &Context,
    cmd: &CommandInteraction,
    cfg: &Config,
    db: &Db,
) -> anyhow::Result<bool> {
    match cmd.data.name.as_str() {
        "whitelist" => {
            handle_user_whitelist(ctx, cmd, cfg, db).await?;
            Ok(true)
        }
        "rolewhitelist" => {
            handle_role_whitelist(ctx, cmd, cfg, db).await?;
            Ok(true)
        }
        _ => Ok(false),
    }
}

/// Compatibility wrapper for the discord event handler.
pub async fn handle_whitelist_command(
    ctx: &Context,
    cmd: &CommandInteraction,
    agent: &crate::agent::runtime::Agent,
) -> anyhow::Result<()> {
    let _ = handle(ctx, cmd, agent.config(), agent.db()).await?;
    Ok(())
}

async fn reply_ephemeral(
    ctx: &Context,
    cmd: &CommandInteraction,
    content: impl Into<String>,
) -> anyhow::Result<()> {
    cmd.create_response(
        &ctx.http,
        CreateInteractionResponse::Message(
            CreateInteractionResponseMessage::new()
                .content(content)
                .ephemeral(true),
        ),
    )
    .await?;
    Ok(())
}

async fn handle_user_whitelist(
    ctx: &Context,
    cmd: &CommandInteraction,
    cfg: &Config,
    db: &Db,
) -> anyhow::Result<()> {
    if cmd.user.id.get() != cfg.owner_id {
        reply_ephemeral(ctx, cmd, "Chỉ owner bot mới dùng được lệnh này.").await?;
        return Ok(());
    }
    let sub = cmd
        .data
        .options
        .first()
        .ok_or_else(|| anyhow::anyhow!("Missing subcommand"))?;
    match sub.name.as_str() {
        "add" => {
            let user = sub
                .value
                .as_sub_command()
                .and_then(|o| o.iter().find(|x| x.name == "user"))
                .and_then(|o| o.value.as_user_id())
                .ok_or_else(|| anyhow::anyhow!("Missing user"))?;
            db.add_whitelist_user(user.get(), cmd.user.id.get()).await?;
            db.audit(
                None,
                cmd.user.id.get(),
                "whitelist_add",
                "R3_HIGH_RISK",
                Some("user"),
                Some(user.to_string()),
                true,
                "User whitelisted",
                None,
                None,
            )
            .await?;
            reply_ephemeral(
                ctx,
                cmd,
                format!("Đã whitelist user <@{}> ({}).", user.get(), user.get()),
            )
            .await?;
        }
        "remove" => {
            let user = sub
                .value
                .as_sub_command()
                .and_then(|o| o.iter().find(|x| x.name == "user"))
                .and_then(|o| o.value.as_user_id())
                .ok_or_else(|| anyhow::anyhow!("Missing user"))?;
            let removed = db.remove_whitelist_user(user.get()).await?;
            db.audit(
                None,
                cmd.user.id.get(),
                "whitelist_remove",
                "R3_HIGH_RISK",
                Some("user"),
                Some(user.to_string()),
                removed,
                if removed {
                    "User removed from whitelist"
                } else {
                    "User not in whitelist"
                },
                None,
                None,
            )
            .await?;
            reply_ephemeral(
                ctx,
                cmd,
                if removed {
                    format!("Đã bỏ whitelist <@{}>.", user.get())
                } else {
                    "User không có trong whitelist.".to_string()
                },
            )
            .await?;
        }
        "list" => {
            let ids = db.list_whitelist_users().await?;
            let body = if ids.is_empty() {
                "Whitelist user đang trống.".to_string()
            } else {
                ids.iter()
                    .take(50)
                    .map(|id| format!("- <@{id}> (`{id}`)"))
                    .collect::<Vec<_>>()
                    .join("\n")
            };
            reply_ephemeral(ctx, cmd, body).await?;
        }
        _ => reply_ephemeral(ctx, cmd, "Subcommand không hợp lệ.").await?,
    }
    Ok(())
}

async fn handle_role_whitelist(
    ctx: &Context,
    cmd: &CommandInteraction,
    cfg: &Config,
    db: &Db,
) -> anyhow::Result<()> {
    if cmd.user.id.get() != cfg.owner_id {
        reply_ephemeral(ctx, cmd, "Chỉ owner bot mới dùng được lệnh này.").await?;
        return Ok(());
    }
    let guild_id = cmd.guild_id.ok_or_else(|| anyhow::anyhow!("Guild only"))?;
    let sub = cmd
        .data
        .options
        .first()
        .ok_or_else(|| anyhow::anyhow!("Missing subcommand"))?;
    match sub.name.as_str() {
        "add" => {
            let role = sub
                .value
                .as_sub_command()
                .and_then(|o| o.iter().find(|x| x.name == "role"))
                .and_then(|o| o.value.as_role_id())
                .ok_or_else(|| anyhow::anyhow!("Missing role"))?;
            db.add_whitelist_role(guild_id.get(), role.get(), cmd.user.id.get())
                .await?;
            db.audit(
                Some(guild_id.get()),
                cmd.user.id.get(),
                "rolewhitelist_add",
                "R3_HIGH_RISK",
                Some("role"),
                Some(role.to_string()),
                true,
                "Role whitelisted (strict policy applies)",
                None,
                None,
            )
            .await?;
            reply_ephemeral(
                ctx,
                cmd,
                format!(
                    "Đã role-whitelist <@&{}> (`{}`). Role này vẫn bị policy chặt hơn.",
                    role.get(),
                    role.get()
                ),
            )
            .await?;
        }
        "remove" => {
            let role = sub
                .value
                .as_sub_command()
                .and_then(|o| o.iter().find(|x| x.name == "role"))
                .and_then(|o| o.value.as_role_id())
                .ok_or_else(|| anyhow::anyhow!("Missing role"))?;
            let removed = db.remove_whitelist_role(guild_id.get(), role.get()).await?;
            db.audit(
                Some(guild_id.get()),
                cmd.user.id.get(),
                "rolewhitelist_remove",
                "R3_HIGH_RISK",
                Some("role"),
                Some(role.to_string()),
                removed,
                if removed {
                    "Role removed from whitelist"
                } else {
                    "Role not in whitelist"
                },
                None,
                None,
            )
            .await?;
            reply_ephemeral(
                ctx,
                cmd,
                if removed {
                    format!("Đã bỏ role-whitelist <@&{}>.", role.get())
                } else {
                    "Role không có trong whitelist.".to_string()
                },
            )
            .await?;
        }
        "list" => {
            let ids = db.list_whitelist_roles(guild_id.get()).await?;
            let body = if ids.is_empty() {
                "Role whitelist đang trống.".to_string()
            } else {
                ids.iter()
                    .take(50)
                    .map(|id| format!("- <@&{id}> (`{id}`)"))
                    .collect::<Vec<_>>()
                    .join("\n")
            };
            reply_ephemeral(ctx, cmd, body).await?;
        }
        _ => reply_ephemeral(ctx, cmd, "Subcommand không hợp lệ.").await?,
    }
    Ok(())
}
