use std::sync::Arc;

use anyhow::Result;
use oxicord_api_types::v10::gateway::GatewayMessageCreate;

use crate::app::App;

pub async fn handle(app: Arc<App>, event: &GatewayMessageCreate) -> Result<()> {
    let message = &event.message;

    // Ignores bot/webhooks
    if message.author.is_bot() || message.webhook_id.is_some() {
        return Ok(());
    }

    // In-guild handler
    if let Some(guild_id) = event.guild_id {
        // Chatbot
        app.services
            .chatbot
            .on_message(&message, guild_id, app.clone())
            .await;
    }

    Ok(())
}
