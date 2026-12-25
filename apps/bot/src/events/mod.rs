use std::sync::Arc;

use anyhow::Result;
use oxicord_api_types::v10::gateway::GatewayDispatchEvent;
use oxicord_gateway::{EventFilter, GatewayDispatchData, ShardId};
use tracing::error;

use crate::{app::App, telemetry::trace};

mod interaction_create;
mod message_create;
mod ready;

pub const ALLOWED_GATEWAY_EVENTS: EventFilter = EventFilter::of(&[
    GatewayDispatchEvent::GuildCreate,
    GatewayDispatchEvent::GuildDelete,
    GatewayDispatchEvent::Ready,
    GatewayDispatchEvent::InteractionCreate,
    GatewayDispatchEvent::MessageCreate,
]);

/// Handle a Discord gateway event.
pub async fn handle_event(app: Arc<App>, _shard_id: ShardId, event: &GatewayDispatchData) {
    let operation = match event {
        GatewayDispatchData::Ready(_) => "ready",
        GatewayDispatchData::InteractionCreate(_) => "interaction_create",
        GatewayDispatchData::MessageCreate(_) => "message_create",
        _ => return,
    };

    trace(operation, async {
        if let Err(e) = dispatch(app, event).await {
            error!("Event handler error: {e:#}");
        }
    })
    .await;
}

async fn dispatch(app: Arc<App>, event: &GatewayDispatchData) -> Result<()> {
    match event {
        GatewayDispatchData::Ready(event) => ready::handle(app, event).await,
        GatewayDispatchData::InteractionCreate(interaction) => {
            interaction_create::handle(app, interaction).await
        }
        GatewayDispatchData::MessageCreate(event) => message_create::handle(app, event).await,
        _ => Ok(()),
    }
}
