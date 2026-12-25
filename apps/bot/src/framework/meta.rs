use std::collections::HashMap;

use oxicord_api_types::v10::interactions::{
    ApiApplicationCommandOption, ApplicationIntegrationType, InteractionContextType,
};
use oxicord_snowflake::GuildId;

/// Macro to lazily define your command metadata statically.
/// The value will be lazy locked.
macro_rules! command_meta {
    ($vis:vis $name:ident = $builder:expr) => {
        $vis static $name: std::sync::LazyLock<CommandMeta> =
            std::sync::LazyLock::new(|| $builder.build());
    };
}

pub(crate) use command_meta;

/// Static metadata for a command.
#[derive(Debug, Clone)]
pub struct CommandMeta {
    pub name: &'static str,
    pub description: String,
    pub description_localizations: Option<HashMap<String, String>>,
    #[allow(unused)]
    pub category: &'static str,
    pub installations: &'static [ApplicationIntegrationType],
    pub contexts: &'static [InteractionContextType],
    pub guilds: Option<Vec<GuildId>>,
    pub owner_only: bool,
    pub options: Vec<ApiApplicationCommandOption>,
}

/// Builder for [`CommandMeta`].
/// ```ignore
/// command_meta! {
///     META = CommandMeta::builder("ping", "Pong!")
///         .category(categories::Informations);
/// }
/// ```
///
/// Defaults:
/// - Only available in guilds
/// - "general" category
pub struct CommandMetaBuilder {
    name: &'static str,
    description: String,
    description_localizations: Option<HashMap<String, String>>,
    category: &'static str,
    installations: &'static [ApplicationIntegrationType],
    contexts: &'static [InteractionContextType],
    guilds: Option<Vec<u64>>,
    owner_only: bool,
    options: Vec<ApiApplicationCommandOption>,
}

impl CommandMeta {
    pub fn builder(name: &'static str, description: String) -> CommandMetaBuilder {
        CommandMetaBuilder {
            name,
            description,
            description_localizations: None,
            category: "general",
            installations: &[ApplicationIntegrationType::GuildInstall],
            contexts: &[InteractionContextType::Guild],
            guilds: None,
            owner_only: false,
            options: Vec::new(),
        }
    }
}

impl CommandMetaBuilder {
    pub fn category(mut self, category: &'static str) -> Self {
        self.category = category;
        self
    }

    pub fn description_localizations(mut self, descriptions: HashMap<String, String>) -> Self {
        self.description_localizations = Some(descriptions);
        self
    }

    pub fn installations(mut self, installations: &'static [ApplicationIntegrationType]) -> Self {
        self.installations = installations;
        self
    }

    pub fn contexts(mut self, contexts: &'static [InteractionContextType]) -> Self {
        self.contexts = contexts;
        self
    }

    pub fn guilds(mut self, guilds: impl Into<Vec<u64>>) -> Self {
        self.guilds = Some(guilds.into());
        self
    }

    pub fn owner_only(mut self, owner_only: bool) -> Self {
        self.owner_only = owner_only;
        self
    }

    pub fn options<I, T>(mut self, options: I) -> Self
    where
        I: IntoIterator<Item = T>,
        T: Into<ApiApplicationCommandOption>,
    {
        self.options = options.into_iter().map(Into::into).collect();
        self
    }

    pub fn build(self) -> CommandMeta {
        CommandMeta {
            name: self.name,
            description: self.description,
            description_localizations: self.description_localizations,
            category: self.category,
            installations: self.installations,
            contexts: self.contexts,
            guilds: self
                .guilds
                .map(|vec| vec.into_iter().map(|id| GuildId::new(id)).collect()),
            owner_only: self.owner_only,
            options: self.options,
        }
    }
}
