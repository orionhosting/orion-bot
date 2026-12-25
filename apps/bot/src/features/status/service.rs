use std::{
    sync::Arc,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use anyhow::Result;
use oxicord_api_types::v10::{
    channel::{MessageFlags, RestCreateMessageBody, RestListMessagesQuery, RestUpdateMessageBody},
    components::SeparatorSpacingSize,
};
use oxicord_builders::ContainerBuilder;
use tracing::info;

use crate::{
    config::{Config, Emojis, Palette},
    schedule::spawn_every,
    services::ServiceContext,
};

const UPDATE_INTERVAL: Duration = Duration::from_secs(60);

/// The status service.
///
/// - Ping services
/// - Auto-update the status message in the status channel
pub struct StatusService {
    ctx: ServiceContext,
}

impl StatusService {
    pub(crate) fn new(ctx: ServiceContext) -> Self {
        Self { ctx }
    }

    pub(crate) fn start(&self) {
        info!("StatusService ready");

        let service = Arc::new(StatusService::new(self.ctx.clone()));
        spawn_every("status_update", UPDATE_INTERVAL, move || {
            let service = service.clone();
            async move { service.tick().await }
        });
    }

    /// Ping a URL and return latency in ms.
    pub async fn ping_url(&self, url: &str) -> Option<u64> {
        let start = Instant::now();
        let result =
            tokio::time::timeout(Duration::from_secs(5), self.ctx.http.head(url).send()).await;

        match result {
            Ok(Ok(_)) => Some(start.elapsed().as_millis() as u64),
            Ok(Err(e)) => {
                // "Connection refused" / "other side closed" still counts as reachable
                let msg = e.to_string();
                let reachable = msg.contains("connection refused")
                    || msg.contains("other side closed")
                    || msg.contains("Connection reset");
                reachable.then(|| start.elapsed().as_millis() as u64)
            }
            Err(_) => None, // timeout
        }
    }

    /// This function is called in an interval.
    ///
    /// Edit the status message in the status channel, or
    /// create it if it doesn't exist.
    async fn tick(&self) -> Result<()> {
        let fr1_url = format!("http://fr1.{}:8080", Config::DOMAIN);
        let (domain_ping, panel_ping, docs_ping, bot_api_ping, api_ping, fr1_ping) = tokio::join!(
            self.ping_url(Config::DOMAIN_URL),
            self.ping_url(Config::PANEL_URL),
            self.ping_url(Config::DOCS_URL),
            self.ping_url(Config::BOT_API_URL),
            self.ping_url(Config::API_URL),
            self.ping_url(&fr1_url),
        );

        let components = vec![build_status_container(
            domain_ping,
            panel_ping,
            docs_ping,
            bot_api_ping,
            api_ping,
            fr1_ping,
        )];

        let channel_id = Config::get().status_channel_id;

        // Find the previous status message (it's the only message in the
        // channel with the V2 flag set) and edit it
        let messages = self
            .ctx
            .api
            .list_messages(channel_id)
            .with_query(RestListMessagesQuery::new().limit(15))
            .await?;

        let existing = messages.into_iter().find(|m| {
            m.author.id == self.ctx.application_id.cast()
                && m.flags
                    .unwrap_or_else(MessageFlags::empty)
                    .contains(MessageFlags::IS_COMPONENTS_V2)
        });

        match existing {
            Some(msg) => {
                self.ctx
                    .api
                    .update_message(
                        channel_id,
                        msg.id,
                        RestUpdateMessageBody::new().components(components),
                    )
                    .await?;
            }
            None => {
                self.ctx
                    .api
                    .create_message(
                        channel_id,
                        RestCreateMessageBody::new().components_v2(components),
                    )
                    .await?;
            }
        }

        Ok(())
    }
}

fn build_status_container(
    domain: Option<u64>,
    panel: Option<u64>,
    docs: Option<u64>,
    bot_api: Option<u64>,
    api: Option<u64>,
    fr1: Option<u64>,
) -> ContainerBuilder {
    let fmt = |ms: Option<u64>| {
        ms.map(|ms| format!("{ms}ms"))
            .unwrap_or_else(|| "offline".into())
    };
    let icon = |ms: Option<u64>| {
        if ms.is_some() {
            Emojis::ONLINE
        } else {
            Emojis::DND
        }
    };

    let next_update = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
        + UPDATE_INTERVAL.as_secs();

    ContainerBuilder::new()
        .accent_color(Palette::PRIMARY.int)
        .text_display_with(format!("## {} Services Status", Emojis::LOGO), |d| d)
        .media_gallery_with(|m| m.item_from_url(Config::BANNER_URL))
        .text_display_with(
            format!(
                "> {} Orion Website: `{}`\n\
                 > {} Orion Panel: `{}`\n\
                 > {} Orion Docs: `{}`\n\
                 > {} Orion Bot: `{}`\n\
                 > {} Orion API: `{}`\n\
                 > {} Node fr1: `{}`",
                icon(domain),
                fmt(domain),
                icon(panel),
                fmt(panel),
                icon(docs),
                fmt(docs),
                icon(bot_api),
                fmt(bot_api),
                icon(api),
                fmt(api),
                icon(fr1),
                fmt(fr1),
            ),
            |d| d,
        )
        .text_display_with(format!("> Next update <t:{next_update}:R>"), |d| d)
        .separator_with(|s| s.divider(false).spacing(SeparatorSpacingSize::Large))
        .text_display_with(
            "Use the status page for more details about our services.",
            |d| d,
        )
        .action_row_with(|row| {
            row.button_with(|b| {
                b.link(Config::STATUS_URL)
                    .label("Status Page")
                    .custom_emoji(Emojis::PROPERTY_ID)
            })
        })
}
