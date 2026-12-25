//! Prelude file for the commands.

pub(crate) use crate::framework::command_meta;
pub use crate::framework::*;
pub use async_trait::async_trait;
pub use oxicord::interactions::{AutocompleteContext, MessageComponentContext, SlashContext};
pub use oxicord_api_types::v10::{components::*, interactions::*};
pub use oxicord_builders::*;
pub use rust_intl::{t, t_ns};
pub use std::sync::Arc;

pub use crate::{
    Locale, LocaleProvider,
    app::App,
    config::{Config, Emojis, Palette},
    localization::*,
};
