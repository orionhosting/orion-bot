use oxicord_builders::ContainerBuilder;

use crate::prelude::*;
use orion_api::OrionError;

/// View your Orion account.
pub struct AccountCommand;

command_meta! {
    META = CommandMeta::builder("account", t!("commands.account.description"))
        .description_localizations(localize_key(|locale| t!(locale, "commands.account.description")))
        .category("Informations")
        .installations(&[
            ApplicationIntegrationType::GuildInstall,
            ApplicationIntegrationType::UserInstall,
        ])
        .contexts(&[
            InteractionContextType::Guild,
            InteractionContextType::BotDm,
            InteractionContextType::PrivateChannel,
        ])
}

#[async_trait]
impl Command<App> for AccountCommand {
    fn meta(&self) -> &CommandMeta {
        &META
    }

    #[t_ns(namespace = "commands.account")]
    async fn handle_command(&self, app: Arc<App>, ctx: &SlashContext) -> CommandResult {
        let user = app.orion_api.get_user(ctx.user.id.to_string()).await;

        match user {
            Ok(user) => {
                // The user has an account, build the container

                let container = ContainerBuilder::new()
                    .accent_color(Palette::PRIMARY.int)
                    .text_display(format!(
                        "## {} Orion - {}",
                        Emojis::LOGO,
                        t!(ctx, "card.title.your_account")
                    ))
                    .text_display(t!(ctx, "card.content.credits", amount = user.credits))
                    .action_row_with(|row| {
                        row.button_with(|b| {
                            b.link(Config::DASHBOARD_URL)
                                .label(t!(ctx, "/common.dashboard"))
                        })
                        .overflow_menu_with(|m| {
                            m.group_with(|g| {
                                g.label("Orion")
                                    .item_with(t!(ctx, "/common.panel"), |i| {
                                        i.link(Config::PANEL_URL).custom_emoji(Emojis::LOGO_ID)
                                    })
                                    .item_with(t!(ctx, "/common.documentation"), |i| {
                                        i.link(Config::DOCS_URL).custom_emoji(Emojis::PROPERTY_ID)
                                    })
                            })
                            .group_with(|g| {
                                g.label("GitHub")
                                    .item_with("Orion Hosting", |i| {
                                        i.link(Config::ORION_GITHUB_URL)
                                            .custom_emoji(Emojis::GITHUB_ID)
                                    })
                                    .item_with("Orion CLI", |i| {
                                        i.link(Config::CLI_GITHUB_URL)
                                            .custom_emoji(Emojis::GITHUB_ID)
                                    })
                            })
                        })
                    });

                ctx.reply_with(|r| r.components_v2(vec![container]).disallow_mentions())
                    .await?;
            }
            Err(OrionError::Api { status: 404, .. }) => {
                // 404 means the user does not have an account yet

                let container = ContainerBuilder::new()
                    .accent_color(Palette::PRIMARY.int)
                    .text_display(format!("## {} Orion", Emojis::LOGO))
                    .text_display(t!(ctx, "no_account.content.guide"))
                    .action_row_with(|row| {
                        row.button_with(|b| {
                            b.link(Config::DASHBOARD_URL)
                                .label(t!(ctx, "no_account.buttons.create_account"))
                        })
                    });

                ctx.reply_with(|r| r.components_v2(vec![container]).disallow_mentions())
                    .await?;
            }
            Err(e) => {
                return Err(e.into());
            }
        }

        Ok(())
    }
}
