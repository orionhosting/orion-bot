use std::{
    sync::{Mutex, PoisonError},
    time::{Duration, Instant},
};

use oxicord::api::Api;
use oxicord_api_types::v10::{embeds::ApiEmbed, webhook::RestExecuteWebhookBody};
use oxicord_builders::EmbedBuilder;
use oxicord_snowflake::WebhookId;
use rate_limiter::{Permit, RateLimiter};
use tracing::{info, warn};

use crate::config::{Config, Palette};

const MAX_PER_WINDOW: u32 = 10;
const WINDOW: Duration = Duration::from_secs(50);
const OVERFLOW_NOTICE: &str = "`[LOG]` Too many remote logs this minute, look in the console.";

#[derive(Debug)]
pub enum LogMessage {
    Text(String),
    Embeds(Vec<ApiEmbed>),
}

pub struct RemoteLogger {
    api: Api,
    webhook_id: WebhookId,
    webhook_token: String,
    limiter: Mutex<RateLimiter>,
}

impl RemoteLogger {
    pub fn new(api: Api) -> anyhow::Result<Self> {
        let cfg = Config::get();

        Ok(Self {
            api,
            webhook_id: cfg.logs_webhook_id,
            webhook_token: cfg.logs_webhook_token.clone(),
            limiter: Mutex::new(RateLimiter::new(MAX_PER_WINDOW, WINDOW)),
        })
    }

    pub async fn send_log(&self, message: impl Into<String>) -> anyhow::Result<()> {
        let content = format!("`[LOG]` {}", message.into());
        self.execute_webhook(LogMessage::Text(content)).await
    }

    pub async fn send_warning(&self, warning: &str) -> anyhow::Result<()> {
        let embed = EmbedBuilder::new()
            .color(Palette::WARNING.int)
            .title("Warning")
            .description(truncate(warning, 4096))
            .build();

        self.execute_webhook(LogMessage::Embeds(vec![embed])).await
    }

    async fn execute_webhook(&self, msg: LogMessage) -> anyhow::Result<()> {
        let permit = self
            .limiter
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .check(Instant::now());

        let msg = match permit {
            Permit::Allowed => msg,
            Permit::FirstRejected => {
                warn!(?msg, "Remote log rate limited");
                LogMessage::Text(OVERFLOW_NOTICE.to_string())
            }
            Permit::Rejected => {
                warn!(?msg, "Remote log rate limited");
                return Ok(());
            }
        };

        if cfg!(debug_assertions) {
            //Skip sending if not in production
            info!(?msg);
            return Ok(());
        }

        let mut body = RestExecuteWebhookBody::new();

        match msg {
            LogMessage::Text(content) => {
                let content = truncate(&content, 2000);
                body = body.content(&content);
            }
            LogMessage::Embeds(embeds) => {
                body = body.embeds(embeds);
            }
        };

        self.api
            .execute_webhook(self.webhook_id, &self.webhook_token, body)
            .await?;

        Ok(())
    }
}

fn truncate(s: &str, max: usize) -> String {
    s.chars().take(max).collect()
}
