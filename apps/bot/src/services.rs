use std::sync::Arc;

use oxicord::api::Api;
use oxicord_snowflake::ApplicationId;

use crate::features::{
    chatbot::ChatbotService, docs::service::DocumentationService, status::service::StatusService,
};

#[derive(Clone)]
pub struct ServiceContext {
    pub application_id: ApplicationId,
    pub api: Api,
    pub http: Arc<reqwest::Client>,
}

impl ServiceContext {
    pub fn new(application_id: ApplicationId, api: Api, http: Arc<reqwest::Client>) -> Self {
        Self {
            application_id,
            api,
            http,
        }
    }
}

pub struct ServiceManager {
    pub status: StatusService,
    pub chatbot: ChatbotService,
    pub documentation: DocumentationService,
}

impl ServiceManager {
    pub fn new(ctx: ServiceContext) -> Self {
        Self {
            status: StatusService::new(ctx.clone()),
            chatbot: ChatbotService::new(),
            documentation: DocumentationService::new(ctx),
        }
    }

    /// Called once the bot is ready.
    pub fn start(&self) {
        self.status.start();
        self.chatbot.start();
    }
}
