//! The command framework.

use std::sync::Arc;

use oxicord::interactions::{AutocompleteContext, MessageComponentContext, SlashContext};

mod error;
mod meta;
mod registry;

use async_trait::async_trait;

pub use error::*;
pub use meta::*;
pub use registry::*;

/// Every command implements this trait.
///
/// `App` is your app, which is passed to every handler.
#[async_trait]
pub trait Command<App: Send + Sync + 'static>: Send + Sync {
    /// Returns the command metadata.
    fn meta(&self) -> &CommandMeta;

    /// Handle a chat input command.
    async fn handle_command(&self, app: Arc<App>, ctx: &SlashContext) -> CommandResult;

    /// Handle autocomplete.
    async fn handle_autocomplete(&self, app: Arc<App>, ctx: &AutocompleteContext) -> CommandResult {
        let _ = app;
        let _ = ctx;
        Ok(())
    }

    /// Handle a component interaction.
    async fn handle_component(
        &self,
        app: Arc<App>,
        ctx: &MessageComponentContext,
    ) -> CommandResult {
        let _ = app;
        let _ = ctx;
        Ok(())
    }
}
