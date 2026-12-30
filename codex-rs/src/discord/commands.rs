use crate::{config::Config, store::db::Db};
use serenity::all::{
    CommandDataOption, CommandDataOptionValue, CommandInteraction, CommandOptionType, Context,
    CreateCommand, CreateCommandOption, CreateInteractionResponse, CreateInteractionResponseMessage,
    Permissions,
};

pub fn register_commands() -> Vec<CreateCommand> {
    vec![
        CreateCommand::new("whitelist")
            .description("Manage bot whitelist (owner only)")
            .default_member_permissions(Permissions::MANAGE_GUILD)
            .add_option(
                CreateCommandOption::new(CommandOptionType::SubCommand, "add", "Add a user to whitelist")
                    .add_sub_option(
                        CreateCommandOption::new(CommandOptionType::User, "user", "User to whitelist")
                            .required(true),
                    ),
            )
            .add_option(
                CreateCommandOption::new(CommandOptionType::SubCommand, "remove", "Remove a user from whitelist")
                    .add_sub_option(
                        CreateCommandOption::new(CommandOptionType::User, "user", "User to remove")
                            .required(true),
                    ),
            )
            .add_option(CreateCommandOption::new(CommandOptionType::SubCommand, "list", "List whitelisted users/roles")),
        CreateCommand::new("rolewhitelist")
            .description("Manage role whitelist (owner only)")
            .default_member_permissions(Permissions::MANAGE_GUILD)
            .add_option(
                CreateCommandOption::new(CommandOptionType::SubCommand, "add", "Add a role to whitelist")
                    .add_sub_option(
                        CreateCommandOption::new(CommandOptionType::Role, "role", "Role to whitelist")
                            .required(true),
                    ),
            )
            .add_option(
                CreateCommandOption::new(CommandOptionType::SubCommand, "remove", "Remove a role from whitelist")
                    .add_sub_option(
                        CreateCommandOption::new(CommandOptionType::Role, "role", "Role to remove")
                            .required(true),
                    ),
            )
            .add_option(CreateCommandOption::new(CommandOptionType::SubCommand, "list", "List whitelisted roles")),
    ]
}

pub async fn handle_command(
    ctx: &Context,
    cmd: &CommandInteraction,
    db: &Db,
    cfg: &Config,
) -> anyhow::Result<()> {
    let actor_id = cmd.user.id.get();
    let owner_ok = cfg.owner_id.map(|o| o == actor_id).unwrap_or(false);
    let guild_id = cmd.guild_id.map(|g| g.get());

    let content = if !owner_ok {
        "Only the bot owner can use whitelist commands.".to_string()
    } else {
        match cmd.data.name.as_str() {
            "whitelist" => handle_whitelist(cmd, db, guild_id).await,
            "rolewhitelist" => handle_rolewhitelist(cmd, db, guild_id).await,
            _ => "Unknown command.".to_string(),
        }
    };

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

async fn handle_whitelist(cmd: &CommandInteraction, db: &Db, guild_id: Option<u64>) -> String {
    let Some(sub) = cmd.data.options.first() else {
        return "Missing subcommand.".to_string();
    };
    let Some(guild_id) = guild_id else {
        return "This command can only be used in a server.".to_string();
    };
    let name = sub.name.as_str();
    let opts = match &sub.value {
        CommandDataOptionValue::SubCommand(o) => o.as_slice(),
        _ => &[],
    };

    match name {
        "add" => {
            let Some(user_id) = get_user_id(opts) else {
                return "Missing user.".to_string();
            };
            match db.add_whitelist_user(guild_id, user_id, Some(cmd.user.id.get() as i64)).await {
                Ok(true) => format!("Whitelisted <@{}> for bot access.", user_id),
                Ok(false) => format!("<@{}> is already whitelisted.", user_id),
                Err(e) => format!("Failed to add whitelist: {}", e),
            }
        }
        "remove" => {
            let Some(user_id) = get_user_id(opts) else {
                return "Missing user.".to_string();
            };
            match db.remove_whitelist_user(guild_id, user_id).await {
                Ok(true) => format!("Removed <@{}> from whitelist.", user_id),
                Ok(false) => format!("<@{}> was not whitelisted.", user_id),
                Err(e) => format!("Failed to remove whitelist: {}", e),
            }
        }
        "list" => match db.list_whitelisted_users_for_guild(guild_id).await {
            Ok(users) => {
                if users.is_empty() {
                    "Whitelisted users: (none)".to_string()
                } else {
                    let rendered = users.iter().map(|id| format!("<@{}>", id)).collect::<Vec<_>>().join(", ");
                    format!("Whitelisted users: {}", rendered)
                }
            }
            Err(e) => format!("Failed to list whitelist: {}", e),
        },
        _ => "Unknown subcommand.".to_string(),
    }
}

async fn handle_rolewhitelist(cmd: &CommandInteraction, db: &Db, guild_id: Option<u64>) -> String {
    let Some(sub) = cmd.data.options.first() else {
        return "Missing subcommand.".to_string();
    };
    let Some(guild_id) = guild_id else {
        return "This command can only be used in a server.".to_string();
    };
    let name = sub.name.as_str();
    let opts = match &sub.value {
        CommandDataOptionValue::SubCommand(o) => o.as_slice(),
        _ => &[],
    };

    match name {
        "add" => {
            let Some(role_id) = get_role_id(opts) else {
                return "Missing role.".to_string();
            };
            match db.add_role_whitelist(guild_id, role_id, Some(cmd.user.id.get())).await {
                Ok(true) => format!("Whitelisted role <@&{}> for bot access (policy still enforced).", role_id),
                Ok(false) => format!("Role <@&{}> is already whitelisted.", role_id),
                Err(e) => format!("Failed to add role whitelist: {}", e),
            }
        }
        "remove" => {
            let Some(role_id) = get_role_id(opts) else {
                return "Missing role.".to_string();
            };
            match db.remove_role_whitelist(guild_id, role_id).await {
                Ok(true) => format!("Removed role <@&{}> from whitelist.", role_id),
                Ok(false) => format!("Role <@&{}> was not whitelisted.", role_id),
                Err(e) => format!("Failed to remove role whitelist: {}", e),
            }
        }
        "list" => match db.list_role_whitelist(guild_id).await {
            Ok(roles) => {
                if roles.is_empty() {
                    "Whitelisted roles: (none)".to_string()
                } else {
                    let rendered = roles.iter().map(|id| format!("<@&{}>", id)).collect::<Vec<_>>().join(", ");
                    format!("Whitelisted roles: {}", rendered)
                }
            }
            Err(e) => format!("Failed to list role whitelist: {}", e),
        },
        _ => "Unknown subcommand.".to_string(),
    }
}

fn get_user_id(options: &[CommandDataOption]) -> Option<u64> {
    options.iter().find_map(|opt| {
        if opt.name != "user" {
            return None;
        }
        match &opt.value {
            CommandDataOptionValue::User(id) => Some(id.get()),
            _ => None,
        }
    })
}

fn get_role_id(options: &[CommandDataOption]) -> Option<u64> {
    options.iter().find_map(|opt| {
        if opt.name != "role" {
            return None;
        }
        match &opt.value {
            CommandDataOptionValue::Role(id) => Some(id.get()),
            _ => None,
        }
    })
}
