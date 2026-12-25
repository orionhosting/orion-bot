use std::sync::Arc;

use crate::framework::CommandRegistry;
use orion_api::OrionApiClient;
use oxicord::api::Api;
use oxicord_cache::InMemoryCache;
use oxicord_gateway::GatewayHandle;
use oxicord_snowflake::ApplicationId;

use crate::{remote_logger::RemoteLogger, services::ServiceManager};

/// The shared bot state.
pub struct App {
    /// The bot application ID.
    pub application_id: ApplicationId,
    /// The Discord HTTP client.
    pub api: Api,
    /// The Discord cache.
    pub discord_cache: Arc<InMemoryCache>,
    pub gateway: GatewayHandle,
    pub commands: Arc<CommandRegistry<App>>,
    /// Orion API client.
    pub orion_api: Arc<OrionApiClient>,
    pub services: Arc<ServiceManager>,
    pub remote_logger: Arc<RemoteLogger>,
}

impl App {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        application_id: ApplicationId,
        api: Api,
        discord_cache: Arc<InMemoryCache>,
        gateway: GatewayHandle,
        commands: Arc<CommandRegistry<App>>,
        services: Arc<ServiceManager>,
        remote_logger: Arc<RemoteLogger>,
        orion_api: Arc<OrionApiClient>,
    ) -> Self {
        Self {
            application_id,
            api,
            discord_cache,
            gateway,
            commands,
            orion_api,
            services,
            remote_logger,
        }
    }
}
