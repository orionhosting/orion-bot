use std::convert::Infallible;

use orion_api::OrionError;
use oxicord::{
    api::ApiError,
    interactions::{InteractionResponseError, OptionError},
};
use oxicord_rest::RestError;
use thiserror::Error;

/// The result of a command handler.
pub type CommandResult = Result<(), CommandError>;

/// Everything that can make a command fail.
#[derive(Debug, Error)]
pub enum CommandError {
    #[error("the user is not an owner")]
    NotOwner,
    #[error("unknown command: `{0}`")]
    UnknownCommand(String),
    #[error("interaction has no channel")]
    MissingChannel,
    #[error("unknown troubleshoot path: `{0}`")]
    UnknownTroubleshootPath(String),
    #[error("invalid command option: {0}")]
    Option(#[from] OptionError),
    #[error("failed to respond to the interaction: {0}")]
    InteractionResponse(#[from] InteractionResponseError),
    #[error("Discord request failed: {0}")]
    Rest(#[from] RestError),
    #[error("Discord API call failed: {0}")]
    Api(#[from] ApiError<Infallible>),
    #[error("Orion API request failed: {0}")]
    Orion(#[from] OrionError),
    #[error("failed to fetch the documentation: {0}")]
    Documentation(#[from] reqwest::Error),
}
