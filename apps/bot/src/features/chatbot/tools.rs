//! Tools for the chatbot.
//! Currently there is only one: `fetch_docs` to fetch the docs content.

use oxicord_api_types::v10::channel::{RestCreateMessageBody, RestMessageReference};
use oxicord_builders::EmbedBuilder;
use oxicord_snowflake::{ChannelId, MessageId};
use rig::tool::{Tool, ToolContext, ToolOutput};
use serde::Deserialize;
use serde_json::{Value, json};
use std::sync::{
    Arc, OnceLock,
    atomic::{AtomicBool, Ordering},
};

use crate::{
    app::App,
    config::{Config, Emojis, Palette},
};

#[derive(Deserialize)]
pub struct FetchDocsArgs {
    pub url: String,
}

#[derive(Debug, thiserror::Error)]
#[error("{0}")]
pub struct FetchDocsError(&'static str);

pub struct SourcePage {
    pub name: String,
    pub url: String,
    pub loading_msg_id: MessageId,
}

pub struct FetchDocsTool {
    pub app: Arc<App>,
    pub channel_id: ChannelId,
    pub message_id: MessageId,
    pub source_page: Arc<OnceLock<SourcePage>>,
    pub has_been_called: AtomicBool,
}

impl Tool for FetchDocsTool {
    const NAME: &'static str = "fetch_docs";

    type Args = FetchDocsArgs;
    type Output = ToolOutput;
    type Error = FetchDocsError;

    fn description(&self) -> String {
        "Get the raw MDX of a page from the Orion documentation website.".to_string()
    }

    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "url": {
                    "type": "string",
                    "description": format!(
                        "The URL of the page to get. ('{}' followed by the path, like /fr/...)",
                        Config::DOCS_URL
                    )
                }
            },
            "required": ["url"]
        })
    }

    async fn call(
        &self,
        _context: &mut ToolContext,
        args: Self::Args,
    ) -> Result<Self::Output, Self::Error> {
        if self.has_been_called.swap(true, Ordering::Relaxed) {
            return Err(FetchDocsError(
                "You have already fetched documentation during this turn. Read the data you just retrieved to formulate your answer, do not call this tool again.",
            ));
        }

        let sitemap = self
            .app
            .services
            .documentation
            .get_documentation_sitemap()
            .await
            .map_err(|_| FetchDocsError("Could not fetch the documentation sitemap."))?;

        let page = sitemap
            .into_iter()
            .find(|p| p.url == args.url)
            .ok_or(FetchDocsError(
                "Could not find the requested page in the documentation.",
            ))?;

        // Send the 'reading' message
        let loading_msg = self
            .app
            .api
            .create_message(
                self.channel_id,
                RestCreateMessageBody::new()
                    .disallow_mentions()
                    .message_reference(RestMessageReference::new(self.message_id))
                    .embeds(
                        [EmbedBuilder::new()
                            .color(Palette::SUCCESS.int)
                            .description(format!(
                                "{} Reading the documentation...",
                                Emojis::LOADER_GREEN
                            ))],
                    ),
            )
            .await
            .map_err(|_| FetchDocsError("Could not send reading indicator message."))?;

        // Can't be already set, the tool only runs once
        let _ = self.source_page.set(SourcePage {
            name: page.name.clone(),
            url: page.url.clone(),
            loading_msg_id: loading_msg.id,
        });

        let mdx_url = format!("{}.mdx", page.url);
        let text = reqwest::get(&mdx_url)
            .await
            .map_err(|_| FetchDocsError("Could not reach the documentation server."))?
            .error_for_status()
            .map_err(|_| FetchDocsError("The documentation server returned an error."))?
            .text()
            .await
            .map_err(|_| FetchDocsError("Could not parse the documentation content."))?;

        Ok(ToolOutput::json(json!({ "text": text })))
    }
}
