mod api;
mod app;
mod config;
mod context;
mod events;
mod features;
mod framework;
mod localization;
mod logger;
mod prelude;
mod remote_logger;
mod schedule;
mod services;
mod telemetry;

use std::sync::Arc;

use anyhow::Result;
use framework::CommandRegistry;
use mimalloc::MiMalloc;
use orion_api::OrionApiClient;
use oxicord::api::Api;
use oxicord_api_types::v10::{
    channel::ApiMessage,
    gateway::{GatewayActivity, GatewayActivityType, GatewayIntents, GatewayUpdatePresence},
    user::PresenceStatus,
};
use oxicord_cache::{CacheConfig, InMemoryCache, ResourcePolicy};
use oxicord_gateway::{Gateway, GatewayBuilder, GatewayEvent};
use oxicord_rest::RestBuilder;
use oxicord_snowflake::ApplicationId;
use oxicord_utils::user_id_from_token;
use tracing::{error, info};

use crate::{
    api::start_api,
    app::App,
    config::Config,
    events::{ALLOWED_GATEWAY_EVENTS, handle_event},
    remote_logger::RemoteLogger,
    services::{ServiceContext, ServiceManager},
};

#[global_allocator]
static GLOBAL: MiMalloc = MiMalloc;

rust_intl::load!(default = "en");

#[tokio::main]
async fn main() -> Result<()> {
    let _guard = logger::init_logger();
    dotenvy::dotenv().unwrap();

    // Config
    let config = Config::init_from_env();
    let bot_id: ApplicationId = user_id_from_token(&config.discord_token)
        .expect("Invalid token")
        .cast();
    info!("Bot ID: {bot_id}");

    rustls::crypto::aws_lc_rs::default_provider()
        .install_default()
        .expect("Failed to install rustls crypto provider");

    // Discord API
    let rest = Arc::new(
        RestBuilder::default()
            .token(config.discord_token.clone())
            .build(),
    );
    let cache = Arc::new(InMemoryCache::with_config(
        CacheConfig::new()
            .with_users(ResourcePolicy::new().with_enabled(false))
            .with_messages(
                ResourcePolicy::new()
                    .with_per_channel_capacity(20)
                    .with_filter(|message: &ApiMessage| {
                        message.channel_id == config.chatbot_channel_id
                    }),
            ),
    ));
    let api = Api::with_cache(rest.clone(), cache.clone());

    // Orion API
    let http = Arc::new(
        reqwest::ClientBuilder::new()
            .timeout(std::time::Duration::from_secs(10))
            .build()?,
    );
    let orion_api = Arc::new(OrionApiClient::new(
        config.orion_api_token.clone(),
        http.clone(),
    ));

    // Services
    let service_ctx = ServiceContext::new(bot_id, api.clone(), http.clone());

    // Gateway
    let bot_info = api
        .get_bot_gateway()
        .await
        .expect("Failed to fetch gateway bot info");

    let gateway = GatewayBuilder::new(
        config.discord_token.clone(),
        GatewayIntents::GUILDS
            | GatewayIntents::GUILD_MESSAGES
            | GatewayIntents::GUILD_MEMBERS
            | GatewayIntents::MESSAGE_CONTENT,
    )
    .bot_info(&bot_info)
    .event_filter(ALLOWED_GATEWAY_EVENTS)
    .presence(
        // Bot status
        GatewayUpdatePresence::new(PresenceStatus::Online).with_activity(GatewayActivity::new(
            GatewayActivityType::Playing,
            Config::DOMAIN.to_string(),
        )),
    )
    .build()?;

    // App
    let app = Arc::new(App::new(
        bot_id,
        api.clone(),
        cache,
        gateway.handle(),
        Arc::new(CommandRegistry::new(features::commands())),
        Arc::new(ServiceManager::new(service_ctx)),
        Arc::new(RemoteLogger::new(api.clone()).expect("Failed to create remote logger")),
        orion_api,
    ));

    run_app(app, gateway).await
}

async fn run_app(app: Arc<App>, mut gateway: Gateway) -> Result<()> {
    // Register commands

    app.commands
        .register_global_commands(&app.api, app.application_id)
        .await
        .expect("Failed to register slash commands");

    // Services

    app.services.start();

    // API

    tokio::spawn({
        let app = app.clone();
        async move {
            start_api(app).await;
        }
    });

    // Gateway

    gateway.start()?;

    info!("Starting gateway connection");

    while let Some((shard_id, event)) = gateway.next().await {
        match event {
            Ok(GatewayEvent::Dispatch(dispatch)) => {
                app.discord_cache.apply_gateway_dispatch(&dispatch).await?;

                let app = Arc::clone(&app);

                tokio::spawn(async move {
                    handle_event(app, shard_id, dispatch.data()).await;
                });
            }
            Ok(_) => {}
            Err(error) => {
                error!(fatal = ?error.is_fatal(), "[{shard_id}] Error receiving gateway event: {error}");

                if error.is_fatal() {
                    break;
                }
            }
        }
    }

    Ok(())
}
