use crate::prelude::*;
use orion_api::OrionError;

/// View a user account.
pub struct UserCommand;

command_meta! {
    META = CommandMeta::builder("user", "Get a user's Orion account info".into())
        .category("Private")
        .owner_only(true)
        .guilds([Config::get().support_guild_id.get()])
        .options([
            SlashCommandOptionBuilder::user("user", "The user to look up")
                .required(true)
        ])
}

#[async_trait]
impl Command<App> for UserCommand {
    fn meta(&self) -> &CommandMeta {
        &META
    }

    async fn handle_command(&self, app: Arc<App>, ctx: &SlashContext) -> CommandResult {
        let user_id = ctx.options().require_user("user")?.id;

        ctx.defer_reply(true).await?;

        // get user from Orion API
        let user = app.orion_api.get_user(user_id.get().to_string()).await;

        match user {
            Ok(user) => {
                // The user has an account, build the container

                let container = ContainerBuilder::new()
                    .accent_color(Palette::PRIMARY.int)
                    .text_display(format!("## {} Orion Account", Emojis::LOGO))
                    .text_display(format!(
                        "\n> Discord ID: `{}`\
                            \n> Orion ID: `{}`\
                            \n> Panel ID: `{}`",
                        user.discord_id, user.id, user.panel_id
                    ))
                    .text_display(format!(
                        "\n> Username: `{}`\
                            \n> Credits: `{}`",
                        user.username, user.credits,
                    ))
                    .text_display(format!(
                        "\n> Referral code: `{}`\
                            \n> Referral usage: `{}`\
                            \n> Referral reward: `{}` credits",
                        user.referral_code, user.referral_usage, user.referral_gains,
                    ))
                    .text_display(format!(
                        "\n> Last dashboard login: <t:{}:R>",
                        user.last_login_at / 1000,
                    ));

                ctx.edit_reply_with(|r| r.components_v2(vec![container]))
                    .await?;
            }
            Err(OrionError::Api { status: 404, .. }) => {
                // 404 means the user does not have an account

                ctx.edit_reply_with(|r| r.content("This user does not have an Orion account"))
                    .await?;
            }
            Err(e) => {
                return Err(e.into());
            }
        }

        Ok(())
    }
}
