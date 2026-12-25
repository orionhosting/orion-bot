use std::{
    sync::{Arc, OnceLock, atomic::AtomicBool},
    time::{Duration, Instant},
};

use oxicord_api_types::v10::{
    channel::{
        ApiMessage, MessageType, RestCreateMessageBody, RestMessageReference, RestUpdateMessageBody,
    },
    components::ApiComponent,
    embeds::ApiEmbed,
    permissions::Permissions,
};
use oxicord_builders::{ActionRowBuilder, TextDisplayBuilder};
use oxicord_snowflake::{ChannelId, GuildId};
use rig::{prelude::*, providers::gemini::completion::GenerateContent};
use rig::{providers::gemini::Gemini, run::PromptError};
use tokio::sync::Mutex;
use tracing::{info, warn};

use crate::{
    app::App,
    config::Config,
    features::chatbot::{
        prompt::build_system_prompt,
        tools::{FetchDocsTool, SourcePage},
        util::{strip_self_mention, truncate_to_chars},
    },
};

const CHATBOT_MODEL: &str = "gemini-3.5-flash-lite";
const HISTORY_MAX_MESSAGES: usize = 7;
const HISTORY_MAX_LENGTH: usize = 1500;
const RATELIMIT_ALERT_INTERVAL: Duration = Duration::from_secs(60);

/// The chatbot service for the support server.
pub struct ChatbotService {
    /// The Gemini client.
    client: Model<GenerateContent>,
    /// Held while a message is being answered, and during the cooldown.
    processing: Mutex<()>,
    last_ratelimit_alert_at: Mutex<Option<Instant>>,
}

impl Default for ChatbotService {
    fn default() -> Self {
        Self::new()
    }
}

impl ChatbotService {
    pub const COOLDOWN: u64 = 1_500;

    pub fn new() -> Self {
        Self {
            client: Gemini::new(&Config::get().gemini_key).completion(CHATBOT_MODEL),
            processing: Mutex::new(()),
            last_ratelimit_alert_at: Mutex::new(None),
        }
    }

    pub fn start(&self) {
        info!("ChatbotService ready");
    }

    pub async fn on_message(&self, msg: &ApiMessage, guild_id: GuildId, app: Arc<App>) {
        if !self.should_handle(msg, &app).await {
            return;
        }

        // Messages received while another one is being answered are ignored.
        let Ok(_processing) = self.processing.try_lock() else {
            return;
        };

        let _ = app.api.trigger_typing_indicator(msg.channel_id).await;

        if let Err(e) = self.generate_and_reply(msg, &app).await {
            warn!("Chatbot error in guild {guild_id}: {e}");
        }

        tokio::time::sleep(Duration::from_millis(Self::COOLDOWN)).await;
    }
}

impl ChatbotService {
    /// Checks the permissions, the channel, the author, etc.
    async fn should_handle(&self, msg: &ApiMessage, app: &Arc<App>) -> bool {
        if msg.channel_id != Config::get().chatbot_channel_id {
            return false;
        }
        if msg.author.is_bot() || msg.webhook_id.is_some() {
            return false;
        }
        let is_addressed = match msg.kind {
            MessageType::Default => true,
            MessageType::Reply => msg
                .mentions
                .iter()
                .any(|u| u.id.cast() == app.application_id),
            _ => false,
        };

        is_addressed && check_channel_permissions(app, msg.channel_id).await
    }
}

/// Checks if the bot can send the chatbot messages, and reports it if it can't.
async fn check_channel_permissions(app: &Arc<App>, channel_id: ChannelId) -> bool {
    let required =
        Permissions::VIEW_CHANNEL | Permissions::SEND_MESSAGES | Permissions::EMBED_LINKS;

    let problem = match app.discord_cache.channels().get(channel_id).await {
        // `app_permissions` is not always sent by Discord, in that case just try to send
        Ok(Some(channel)) => match channel.app_permissions {
            Some(permissions) if !permissions.contains(required) => format!(
                "Missing permissions in <#{channel_id}>: {:?}",
                required.difference(permissions)
            ),
            _ => return true,
        },
        Ok(None) => format!("Channel <#{channel_id}> is not cached"),
        Err(e) => format!("Could not get the channel <#{channel_id}>: {e}"),
    };

    report_problem(app, &problem).await;
    false
}

/// Logs a problem both in the console and remotely.
async fn report_problem(app: &App, problem: &str) {
    warn!("Chatbot: {problem}");

    let warning = format!("Chatbot: {problem}");
    if let Err(e) = app.remote_logger.send_warning(&warning).await {
        warn!("Failed to send the remote log: {e}");
    }
}

impl ChatbotService {
    async fn generate_and_reply(&self, msg: &ApiMessage, app: &Arc<App>) -> anyhow::Result<()> {
        let history = build_history(msg, app).await?;
        let system_prompt = build_system_prompt(&build_docs_list(app).await, &history);
        let source_page = Arc::new(OnceLock::new());

        let tool = FetchDocsTool {
            app: app.clone(),
            channel_id: msg.channel_id,
            message_id: msg.id,
            source_page: source_page.clone(),
            has_been_called: AtomicBool::new(false),
        };

        let agent = AgentBuilder::new(self.client.clone())
            .preamble(&system_prompt)
            .tool(tool)
            .default_max_turns(2)
            .build();

        let user_text = format!("@{}: {}", msg.author.username, msg.content);

        let response = match agent.prompt(user_text.as_str()).await {
            Ok(r) => r.output(),
            Err(e) => {
                // Don't leave the "reading" message on error
                if let Some(page) = source_page.get()
                    && let Err(e) = app
                        .api
                        .delete_message(msg.channel_id, page.loading_msg_id)
                        .await
                {
                    warn!("Failed to delete the chatbot loading message: {e}");
                }
                return self.handle_api_error(e, msg, app).await;
            }
        };

        let text = strip_self_mention(&response);
        self.send_reply(msg, &text, app, source_page.get()).await;
        Ok(())
    }

    async fn handle_api_error(
        &self,
        err: PromptError,
        msg: &ApiMessage,
        app: &Arc<App>,
    ) -> anyhow::Result<()> {
        let err_str = err.to_string();

        if err_str.contains("503") {
            let _ = app
                .api
                .add_my_message_reaction(msg.channel_id, msg.id, "⏰")
                .await;
        } else if err_str.contains("429") {
            let mut last = self.last_ratelimit_alert_at.lock().await;
            if last.is_none_or(|at| at.elapsed() > RATELIMIT_ALERT_INTERVAL) {
                *last = Some(Instant::now());
                drop(last);
                self.send_reply(msg, "*The chatbot has reached its message limit. Please wait a moment or contact support instead.*", app, None).await;
            }
        } else {
            return Err(anyhow::anyhow!("Chatbot API error: {err_str}"));
        }

        Ok(())
    }

    /// Replies to `msg`. If the docs have been read, the "reading" message is edited instead.
    async fn send_reply(
        &self,
        msg: &ApiMessage,
        text: &str,
        app: &Arc<App>,
        source_page: Option<&SourcePage>,
    ) {
        let mut components: Vec<ApiComponent> = Vec::new();

        if let Some(page) = source_page {
            components.push(
                ActionRowBuilder::new()
                    .button_with(|b| {
                        b.link(page.url.clone())
                            .unicode_emoji("🔗")
                            .label(format!("Source - {}", page.name))
                    })
                    .build()
                    .into(),
            );
        }

        // Too long for the content field: send the text as a component instead
        let is_long = text.chars().count() > 2000;
        if is_long {
            let truncated = truncate_to_chars(text, 4000);
            components.insert(0, TextDisplayBuilder::new(truncated).build().into());
        }

        let result = match source_page {
            Some(page) => {
                let body = RestUpdateMessageBody::new()
                    // Clear the original loading embed
                    .embeds(Vec::<ApiEmbed>::new())
                    .disallow_mentions();
                let body = if is_long {
                    body.components_v2(components)
                } else {
                    body.content(text).components(components)
                };

                app.api
                    .update_message(msg.channel_id, page.loading_msg_id, body)
                    .await
            }
            None => {
                let body = RestCreateMessageBody::new()
                    .message_reference(RestMessageReference::new(msg.id))
                    .disallow_mentions();
                let body = if is_long {
                    body.components_v2(components)
                } else {
                    body.content(text).components(components)
                };

                app.api.create_message(msg.channel_id, body).await
            }
        };

        if let Err(e) = result {
            let problem = format!("Failed to send a reply in <#{}>: {e}", msg.channel_id);
            report_problem(app, &problem).await;
        }
    }
}

/// The latest messages of the channel, oldest first, excluding `msg`.
async fn build_history(msg: &ApiMessage, app: &Arc<App>) -> anyhow::Result<String> {
    let messages = app
        .discord_cache
        .messages()
        .in_channel(msg.channel_id)
        .await?;

    let mut lines = Vec::new();
    let mut length = 0;

    // Walk from the newest message, so the oldest ones are dropped by the limits
    for message in messages
        .into_iter()
        .rev()
        .filter(|m| m.id != msg.id && !m.content.is_empty())
        .take(HISTORY_MAX_MESSAGES)
    {
        // The first message is always included, even if it is too long
        if length > 0 && length + message.content.len() >= HISTORY_MAX_LENGTH {
            break;
        }
        length += message.content.len();

        lines.push(format!(
            "@{}: {}\n",
            message.author.username, message.content
        ));
    }

    lines.reverse();
    Ok(lines.concat())
}

/// The french documentation pages, as a markdown list. Empty if the sitemap is unavailable.
async fn build_docs_list(app: &Arc<App>) -> String {
    let Ok(pages) = app.services.documentation.get_documentation_sitemap().await else {
        return String::new();
    };

    pages
        .iter()
        .filter(|p| p.lang == "en")
        .map(|p| {
            format!(
                "- [{}]({}): {}",
                p.name,
                p.url.trim_start_matches(Config::DOCS_URL),
                p.description
            )
        })
        .collect::<Vec<_>>()
        .join("\n\n")
}
