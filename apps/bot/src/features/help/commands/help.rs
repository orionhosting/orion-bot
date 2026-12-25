use crate::prelude::*;

/// Help command.
pub struct HelpCommand;

command_meta! {
    META = CommandMeta::builder("help", t!("commands.help.description"))
        .description_localizations(localize_key(|locale| t!(locale, "commands.help.description")))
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
impl Command<App> for HelpCommand {
    fn meta(&self) -> &CommandMeta {
        &META
    }

    #[t_ns(namespace = "commands.help")]
    async fn handle_command(&self, _app: Arc<App>, ctx: &SlashContext) -> CommandResult {
        let container = ContainerBuilder::new()
            .accent_color(Palette::PRIMARY.int)
            .text_display(format!("## {} Orion - {}", Emojis::LOGO, t!(ctx, "title")))
            .media_gallery_with(|m| m.item_from_url(Config::BANNER_URL))
            .text_display(format!(
                "### {}\n> {}",
                t!(ctx, "hosting.title"),
                t!(ctx, "hosting.description")
            ))
            .action_row_with(|row| {
                row.button_with(|btn| {
                    btn.link(Config::DASHBOARD_URL)
                        .custom_emoji(Emojis::LOGO_ID)
                        .label(t!(ctx, "hosting.buttons.create_free_server"))
                })
            })
            .separator_with(|s| s.divider(false).spacing(SeparatorSpacingSize::Small))
            .text_display(format!(
                "### {}\n> {}: {}\n> {}: {}\n> {}: {}\n> {}: {}\n> {} : {}",
                t!(ctx, "services.title"),
                t!(ctx, "services.website"),
                Config::DOMAIN_URL,
                t!(ctx, "/common.dashboard"),
                Config::DASHBOARD_URL,
                t!(ctx, "/common.panel"),
                Config::PANEL_URL,
                t!(ctx, "/common.documentation"),
                Config::DOCS_URL,
                t!(ctx, "/common.status"),
                Config::STATUS_URL,
            ))
            .separator_with(|s| s.divider(false).spacing(SeparatorSpacingSize::Small))
            .text_display(format!(
                "### GitHubs\n> Orion Hosting: {}\n> Orion Bot: {}\n> Orion CLI: {}",
                Config::ORION_GITHUB_URL,
                Config::BOT_GITHUB_URL,
                Config::CLI_GITHUB_URL,
            ))
            .action_row_with(|row| {
                row.button_with(|btn| {
                    btn.link(Config::SUPPORT_INVITE)
                        .custom_emoji(Emojis::DISCORD_ID)
                        .label(t!(ctx, "services.buttons.join_support"))
                })
                .button_with(|btn| {
                    btn.link(Config::BOT_INVITE)
                        .custom_emoji(Emojis::LOGO_ID)
                        .label(t!(ctx, "services.buttons.add_bot"))
                })
            });

        ctx.reply_with(|r| r.components_v2(vec![container]).disallow_mentions())
            .await?;

        Ok(())
    }
}
