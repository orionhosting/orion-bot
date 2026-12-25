use crate::prelude::*;
use orion_api::{CreateCreditTransactionBody, CreditTransactionType, OrionError, PatchStateBody};

/// Config command.
pub struct ConfigCommand;

command_meta! {
    META = CommandMeta::builder("config", "Configure Orion".into())
        .category("Private")
        .owner_only(true)
        .guilds([Config::get().support_guild_id.get()])
        .options([
            SlashCommandOptionBuilder::subcommand("get-available-servers", "Get the available servers count"),
            SlashCommandOptionBuilder::subcommand("set-available-servers", "Set the available servers count")
                .options([
                    SlashCommandOptionBuilder::integer("amount", "The quantity")
                        .min_value(1)
                        .max_value(10000)
                        .required(true)
                ]),
            SlashCommandOptionBuilder::subcommand("credits-add", "Add credits")
                .options([
                    SlashCommandOptionBuilder::user("user", "The user")
                        .required(true),
                    SlashCommandOptionBuilder::integer("type", "The type")
                        .choice(SlashCommandChoiceBuilder::new("The user won a giveaway", CreditTransactionType::Giveaway as i64))
                        .choice(SlashCommandChoiceBuilder::new("Other", CreditTransactionType::Custom as i64))
                        .required(true),
                    SlashCommandOptionBuilder::integer("amount", "The quantity")
                        .min_value(1)
                        .max_value(10000)
                        .required(true),
                    SlashCommandOptionBuilder::string("reason", "Only needed when the type is custom")
                        .max_length(500)
                ]),
            SlashCommandOptionBuilder::subcommand("credits-remove", "Remove credits")
                .options([
                    SlashCommandOptionBuilder::user("user", "The user")
                        .required(true),
                    SlashCommandOptionBuilder::integer("type", "The type")
                        .choice(SlashCommandChoiceBuilder::new("Other", CreditTransactionType::Custom as i64))
                        .required(true),
                    SlashCommandOptionBuilder::integer("amount", "The quantity")
                        .min_value(1)
                        .max_value(10000)
                        .required(true),
                    SlashCommandOptionBuilder::string("reason", "Only needed when the type is custom")
                        .max_length(500)
                ])
       ])
}

#[async_trait]
impl Command<App> for ConfigCommand {
    fn meta(&self) -> &CommandMeta {
        &META
    }

    async fn handle_command(&self, app: Arc<App>, ctx: &SlashContext) -> CommandResult {
        ctx.defer_reply(true).await?;

        match ctx.options().get_subcommand() {
            Some("get-available-servers") => {
                let state = app.orion_api.get_state().await?;

                ctx.edit_reply_with(|r| {
                    r.content(format!(
                        "Available free servers: {}",
                        state.available_free_servers
                    ))
                })
                .await?;
            }
            Some("set-available-servers") => {
                let amount = ctx.options().require_integer("amount")?;

                app.orion_api
                    .patch_state(PatchStateBody {
                        available_free_servers: Some(amount as u32),
                        maintenance_mode: None,
                    })
                    .await?;

                ctx.edit_reply_with(|r| {
                    r.content(format!("Amount updated. New value: {}", amount))
                })
                .await?;
            }
            Some(t @ "credits-add") | Some(t @ "credits-remove") => {
                let is_add = t == "credits-add";
                let user = ctx.options().require_user("user")?;

                let kind = ctx.options().require_integer("type")?;
                let kind = CreditTransactionType::try_from(kind as u8)
                    .unwrap_or(CreditTransactionType::Custom);

                let amount = ctx.options().require_integer("amount")?;
                let amount = if is_add { amount } else { -amount };

                let reason = ctx.options().get_string("reason").map(|v| v.trim());

                match kind {
                    CreditTransactionType::Custom => {
                        if reason.is_none() {
                            ctx.edit_reply_with(|r| {
                                r.content(
                                "You need to specify the 'reason'. It will be shown to the user.",
                            )
                            })
                            .await?;
                            return Ok(());
                        }
                    }
                    _ => {
                        if reason.is_some() {
                            ctx.edit_reply_with(|r| {
                                r.content(
                                    "You cannot specify a reason when the type is not custom.",
                                )
                            })
                            .await?;
                            return Ok(());
                        }
                    }
                }

                let result = app
                    .orion_api
                    .create_credit_transaction(
                        user.id.to_string(),
                        CreateCreditTransactionBody {
                            kind,
                            amount,
                            reason: reason.map(String::from),
                        },
                    )
                    .await;

                match result {
                    Ok(result) => {
                        let prefix = if is_add {
                            "Credits added"
                        } else {
                            "Credits removed"
                        };

                        ctx.edit_reply_with(|r| {
                            r.content(format!(
                                "{prefix}, the user has now {} credits. Transaction ID: {}",
                                result.user_credits, result.transaction_id
                            ))
                        })
                        .await?;
                    }
                    Err(OrionError::Api { status, message }) => {
                        ctx.edit_reply_with(|r| {
                            r.content(format!(
                                "Failed to change credits: {} (status: {})",
                                message.unwrap_or("no message".into()),
                                status
                            ))
                        })
                        .await?;
                    }
                    Err(e) => {
                        return Err(e.into());
                    }
                };
            }
            _ => {}
        };

        Ok(())
    }
}
