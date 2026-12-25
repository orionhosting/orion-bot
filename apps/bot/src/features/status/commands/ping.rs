use std::time::Instant;

use oxicord_api_types::v10::interactions::{ApplicationIntegrationType, InteractionContextType};
use oxicord_builders::ContainerBuilder;

use crate::prelude::*;

/// Check the latencies of the bot and the Orion services.
pub struct PingCommand;

command_meta! {
    META = CommandMeta::builder("ping", t!("commands.ping.description"))
        .description_localizations(localize_key(|locale| t!(locale, "commands.ping.description")))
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
impl Command<App> for PingCommand {
    fn meta(&self) -> &CommandMeta {
        &META
    }

    #[t_ns(namespace = "commands.ping")]
    async fn handle_command(&self, app: Arc<App>, ctx: &SlashContext) -> CommandResult {
        let now = Instant::now();
        ctx.reply_with(|r| {
            r.components_v2(
                ContainerBuilder::new()
                    .text_display(format!("{} {}", Emojis::LOADER_GREEN, t!(ctx, "pinging")))
                    .into(),
            )
        })
        .await?;

        // discord latencies
        let discord_ping = now.elapsed().as_millis();
        let discord_ws_ping = app
            .gateway
            .shards()
            .first()
            .map(|s| s.latency())
            .unwrap_or(None);

        // services latencies
        let domain_ping = app.services.status.ping_url(Config::DOMAIN_URL).await;
        let panel_ping = app.services.status.ping_url(Config::PANEL_URL).await;
        let docs_ping = app.services.status.ping_url(Config::DOCS_URL).await;
        let api_ping = app.services.status.ping_url(Config::API_URL).await;
        let fr1_ping = app
            .services
            .status
            .ping_url(&format!("http://fr1.{}:8080", Config::DOMAIN))
            .await;

        // container
        let offline_label = t!(ctx, "/common.offline").to_lowercase();
        let fmt = |p: Option<u64>| {
            p.map(|ms| format!("{ms}ms"))
                .unwrap_or_else(|| offline_label.clone())
        };
        let icon = |p: Option<u64>| {
            if p.is_some() {
                Emojis::ONLINE
            } else {
                Emojis::DND
            }
        };

        let container = ContainerBuilder::new()
            .text_display(format!(
                "## {}  {}",
                Emojis::LOGO,
                t!(ctx, "services.title")
            ))
            .text_display(format!(
                "> {} Orion Website: `{}`\n\
                     > {} Orion Panel: `{}`\n\
                     > {} Orion Docs: `{}`\n\
                     > {} Orion API: `{}`\n\
                     > {} Node fr1: `{}`",
                icon(domain_ping),
                fmt(domain_ping),
                icon(panel_ping),
                fmt(panel_ping),
                icon(docs_ping),
                fmt(docs_ping),
                icon(api_ping),
                fmt(api_ping),
                icon(fr1_ping),
                fmt(fr1_ping),
            ))
            .text_display(t!(ctx, "services.more"))
            .action_row_with(|row| {
                row.button_with(|b| {
                    b.link(Config::STATUS_URL)
                        .custom_emoji(Emojis::PROPERTY_ID)
                        .label(t!(ctx, "/common.status_page"))
                })
            })
            .separator_with(|s| s.divider(true).spacing(SeparatorSpacingSize::Large))
            .text_display(format!("## {}  {}", Emojis::DISCORD, t!(ctx, "bot.title")))
            .text_display({
                let gateway_ms = discord_ws_ping
                    .map(|d| d.as_millis().to_string())
                    .unwrap_or("-1".into());
                format!("> Discord Gateway: `{gateway_ms}ms`\n> Discord API: `{discord_ping}ms`")
            });

        ctx.edit_reply_with(|r| r.components_v2(vec![container]).disallow_mentions())
            .await?;

        Ok(())
    }
}
