use oxicord_api_types::v10::channel::RestCreateMessageBody;

use crate::prelude::*;

/// Send a panel.
pub struct PanelsCommand;

command_meta! {
    META = CommandMeta::builder("panels", "Send custom panels".into())
        .category("Private")
        .owner_only(true)
        .guilds([Config::get().support_guild_id.get()])
        .options([
            SlashCommandOptionBuilder::string("name", "The panel name")
                .required(true)
        ])
}

#[async_trait]
impl Command<App> for PanelsCommand {
    fn meta(&self) -> &CommandMeta {
        &META
    }

    async fn handle_command(&self, app: Arc<App>, ctx: &SlashContext) -> CommandResult {
        let Some(channel_id) = ctx.channel_id() else {
            return Err(CommandError::MissingChannel);
        };

        ctx.defer_reply(true).await?;

        let components = match ctx.options().require_string("name")? {
            "links" => build_links_components(),
            "rules" => build_rules_components(),
            _ => {
                ctx.edit_reply_with(|r| r.content("Invalid name!")).await?;
                return Ok(());
            }
        };

        app.api
            .create_message(
                channel_id,
                RestCreateMessageBody::new()
                    .components_v2(components)
                    .disallow_mentions(),
            )
            .await?;

        ctx.edit_reply_with(|r| r.content("Sent!")).await?;

        Ok(())
    }
}

fn build_links_components() -> Vec<ApiComponent> {
    let container = ContainerBuilder::new()
        .accent_color(Palette::PRIMARY.int)
        .text_display(format!("## {} Orion - Links", Emojis::LOGO))
        .media_gallery_with(|m| m.item_from_url(Config::BANNER_URL))
        .component(
            SectionBuilder::new(
                ButtonBuilder::new()
                    .link(Config::DOMAIN_URL)
                    .custom_emoji(Emojis::LOGO_ID)
                    .label("Website / Dashboard"),
            )
            .text_display("> Explore our hosting services or login in the dashboard."),
        )
        .separator_with(|s| s.divider(true).spacing(SeparatorSpacingSize::Small))
        .component(
            SectionBuilder::new(
                ButtonBuilder::new()
                    .link(Config::PANEL_URL)
                    .unicode_emoji("🔗")
                    .label("Panel"),
            )
            .text_display("> Use the panel to manage your servers."),
        )
        .separator_with(|s| s.divider(true).spacing(SeparatorSpacingSize::Small))
        .component(
            SectionBuilder::new(
                ButtonBuilder::new()
                    .link(Config::DOCS_URL)
                    .unicode_emoji("📚")
                    .label("Documentation"),
            )
            .text_display("> Read the documentation to learn how to use our hosting."),
        )
        .separator_with(|s| s.divider(true).spacing(SeparatorSpacingSize::Small))
        .component(
            SectionBuilder::new(
                ButtonBuilder::new()
                    .link(Config::STATUS_URL)
                    .custom_emoji(Emojis::PROPERTY_ID)
                    .label("Status"),
            )
            .text_display("> Get the status of our services in real-time."),
        )
        .separator_with(|s| s.divider(true).spacing(SeparatorSpacingSize::Small))
        .component(
            SectionBuilder::new(
                ButtonBuilder::new()
                    .link(Config::TICKETS_PANEL_URL)
                    .custom_emoji(Emojis::DISCORD_ID)
                    .label("Open a ticket"),
            )
            .text_display("> Need help? Open a ticket!"),
        );

    let legal = ContainerBuilder::new()
        .accent_color(Palette::PRIMARY.int)
        .text_display(format!("## {} Legal Links", Emojis::LOGO))
        .text_display(format!(
            "> Terms of Service: {}/terms\n> Privacy Policy: {}/privacy",
            Config::DOMAIN_URL,
            Config::DOMAIN_URL
        ));

    vec![container.build().into(), legal.build().into()]
}

fn build_rules_components() -> Vec<ApiComponent> {
    let container = ContainerBuilder::new()
        .accent_color(Palette::PRIMARY.int)
        .text_display(format!("## {} Orion - Rules", Emojis::LOGO))
        .media_gallery_with(|m| m.item_from_url(Config::BANNER_URL))
        .text_display("## 1. Respectful behavior\n\
                Treat everyone with respect, even when opinions differ.\n\
                Hate speech, harassment, discrimination, and personal attacks are not allowed.\n\
                Avoid unnecessary drama, excessive controversial discussions, or conflicts brought in from other communities.\n\
                Handle disagreements calmly, and contact a moderator if needed.\n\
                Respect moderator and administrator decisions.")
        .separator_with(|s| s.divider(true).spacing(SeparatorSpacingSize::Large))
        .text_display("## 2. Chat guidelines\n\
                English and French are the community's official languages.\n\
                Do your best to use either language so everyone can participate and moderators can understand conversations.\n\
                Keep messages relevant and avoid flooding the chat, excessive capital letters, or repeated animated emotes.\n\
                Advertising, unsolicited promotions, and NSFW content are prohibited.\n\
                Do not post malicious links or other harmful content.")
        .separator_with(|s| s.divider(true).spacing(SeparatorSpacingSize::Large))
        .text_display("## 3. Usernames and identity\n\
                Choose a display name that is readable, easy to mention, and reasonably sized.\n\
                Do not impersonate other members, staff, or other individuals.")
        .separator_with(|s| s.divider(true).spacing(SeparatorSpacingSize::Large))
        .text_display("## 4. Privacy and security\n\
                Never share passwords, credentials, or other sensitive information.\n\
                Do not disclose another person's private information without their permission.\n\
                Do not use private messages to spam, advertise, or send unsolicited server invitations.\n\
                Unauthorized server invitations and bot additions are prohibited.\n\
                Report suspicious behavior, scams, or security concerns to the moderation team.")
        .separator_with(|s| s.divider(true).spacing(SeparatorSpacingSize::Large))
        .text_display("## 5. Moderation\n\
                Follow these guidelines across the community, including private messages where applicable.\n\
                Moderators may take action when necessary to keep the community safe and welcoming.");

    let row = ActionRowBuilder::new()
        .button_with(|btn| {
            btn.link(Config::DOMAIN_URL)
                .custom_emoji(Emojis::LOGO_ID)
                .label("Website")
        })
        .button_with(|btn| {
            btn.link(format!("{}/terms", Config::DOMAIN_URL))
                .custom_emoji(Emojis::LOGO_ID)
                .label("ToS")
        })
        .button_with(|btn| {
            btn.link(format!("{}/privacy", Config::DOMAIN_URL))
                .custom_emoji(Emojis::LOGO_ID)
                .label("Privacy Policy")
        });

    vec![container.build().into(), row.build().into()]
}
