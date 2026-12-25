use std::{collections::HashMap, sync::Arc};

use anyhow::Result;
use oxicord::api::Api;
use oxicord_api_types::v10::interactions::RestCreateApplicationCommandBody;
use oxicord_builders::SlashCommandBuilder;
use oxicord_snowflake::{ApplicationId, GuildId};
use tracing::info;

use super::{Command, CommandMeta};

/// The global commands registry.
pub struct CommandRegistry<App: Send + Sync + 'static> {
    commands: HashMap<&'static str, Arc<dyn Command<App>>>,
}

impl<App: Send + Sync + 'static> CommandRegistry<App> {
    /// Build a registry.
    pub fn new(commands: Vec<Arc<dyn Command<App>>>) -> Self {
        let mut map = HashMap::new();

        for cmd in commands {
            map.insert(cmd.meta().name, cmd);
        }

        Self { commands: map }
    }

    pub fn get(&self, name: &str) -> Option<Arc<dyn Command<App>>> {
        self.commands.get(name).cloned()
    }

    pub fn all(&self) -> impl Iterator<Item = Arc<dyn Command<App>>> + '_ {
        self.commands.values().cloned()
    }

    /// Register all slash commands (global + guilds).
    pub async fn register_global_commands(
        &self,
        api: &Api,
        application_id: ApplicationId,
    ) -> Result<()> {
        let mut global_cmds: Vec<RestCreateApplicationCommandBody> = Vec::new();
        let mut guild_cmds: HashMap<GuildId, Vec<RestCreateApplicationCommandBody>> =
            HashMap::new();

        for cmd in self.all() {
            let meta = cmd.meta();

            match &meta.guilds {
                None => global_cmds.push(build_discord_command(meta)),
                Some(guild_ids) => {
                    for id in guild_ids {
                        guild_cmds
                            .entry(*id)
                            .or_default()
                            .push(build_discord_command(meta));
                    }
                }
            }
        }

        let global_count = global_cmds.len();
        info!("Registering {} global slash commands...", global_count);
        api.bulk_set_application_commands(application_id, global_cmds)
            .await?;
        info!("Registered {} global slash commands", global_count);

        for (guild_id, cmds) in guild_cmds {
            let count = cmds.len();
            api.bulk_set_guild_application_commands(
                application_id,
                guild_id,
                cmds.into_iter().map(|c| c.into()).collect(),
            )
            .await?;
            info!("Registered {} guild commands in guild {}", count, guild_id);
        }

        Ok(())
    }
}

fn build_discord_command(meta: &CommandMeta) -> RestCreateApplicationCommandBody {
    let mut builder = SlashCommandBuilder::new(meta.name, &meta.description)
        .integration_types(meta.installations.to_vec())
        .contexts(meta.contexts.to_vec())
        .options(meta.options.to_vec());

    if let Some(l) = &meta.description_localizations {
        builder = builder.description_localizations(l.clone());
    }

    builder.build()
}
