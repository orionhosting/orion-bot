use std::sync::Arc;

use anyhow::Result;
use oxicord_api_types::v10::gateway::GatewayReadyDispatchData;
use tracing::info;

use crate::app::App;

pub async fn handle(_app: Arc<App>, event: &GatewayReadyDispatchData) -> Result<()> {
    info!(
        "Client ready as {} ({})",
        event.user.username, event.user.id
    );
    Ok(())
}
