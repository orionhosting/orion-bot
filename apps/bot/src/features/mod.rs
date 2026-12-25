pub mod account;
pub mod admin;
pub mod chatbot;
pub mod docs;
pub mod help;
pub mod status;
pub mod troubleshoot;

use std::sync::Arc;

use crate::framework::Command;

use crate::app::App;

/// All commands.
pub fn commands() -> Vec<Arc<dyn Command<App>>> {
    vec![
        Arc::new(status::commands::ping::PingCommand),
        Arc::new(help::commands::help::HelpCommand),
        Arc::new(account::commands::account::AccountCommand),
        Arc::new(docs::commands::docs::DocsCommand),
        Arc::new(troubleshoot::commands::troubleshoot::TroubleshootCommand),
        Arc::new(admin::commands::config::ConfigCommand),
        Arc::new(admin::commands::user::UserCommand),
        Arc::new(admin::commands::panels::PanelsCommand),
    ]
}
