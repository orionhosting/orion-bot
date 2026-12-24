use std::sync::Arc;

use crate::framework::CommandError;
use anyhow::Result;
use oxicord::interactions::{AutocompleteContext, MessageComponentContext, SlashContext};
use oxicord_api_types::v10::interactions::{
    ApiInteraction, InteractionResponseType, InteractionType, RestCreateInteractionResponseBody,
    RestInteractionResponseMessage,
};
use oxicord_builders::EmbedBuilder;
use rust_intl::{t, t_ns};
use tracing::{Instrument, error, info, warn};

use crate::{
    Locale,
    app::App,
    config::{Config, Emojis, Palette},
    localization::from_discord_locale,
};

pub async fn handle(app: Arc<App>, interaction: &ApiInteraction) -> Result<()> {
    let api = &app.api.clone();

    match interaction.kind {
        InteractionType::ApplicationCommand => {
            handle_command(app, SlashContext::new(interaction, api)?).await
        }
        InteractionType::ApplicationCommandAutocomplete => {
            handle_autocomplete(app, AutocompleteContext::new(interaction, api)?).await
        }
        InteractionType::MessageComponent => {
            handle_component(app, MessageComponentContext::new(interaction, api)?).await
        }
        _ => {}
    }

    Ok(())
}

/// Handle a slash interaction.
async fn handle_command(app: Arc<App>, ctx: SlashContext<'_>) {
    let command_name = ctx.command_name();
    info!(
        command = %command_name,
        user_id = ?ctx.user.id,
        guild_id = ?ctx.guild_id(),
        "Slash command",
    );

    let Some(command) = app.commands.get(&command_name) else {
        warn!("Unknown command: {command_name}");
        let err = CommandError::UnknownCommand(command_name.to_string());
        send_error_response(&app, ctx.interaction, ctx.has_sent_initial_response(), &err).await;
        return;
    };

    if command.meta().owner_only && !Config::is_bot_owner(ctx.user_id()) {
        let err = CommandError::NotOwner;
        send_error_response(&app, ctx.interaction, ctx.has_sent_initial_response(), &err).await;
        return;
    }

    let logger = app.remote_logger.clone();
    let message = format!(
        "`{} ({})` has used `/{}`",
        ctx.user.username, ctx.user.id, command_name
    );

    tokio::spawn(
        async move {
            if let Err(e) = logger.send_log(message).await {
                error!(error = %e, "Failed to send remote log");
            }
        }
        .in_current_span(),
    );

    if let Err(e) = command.handle_command(app.clone(), &ctx).await {
        error!(command = %command_name, error = %e, "Command execution failed");
        send_error_response(&app, ctx.interaction, ctx.has_sent_initial_response(), &e).await;
    }
}

/// Handle an autocomplete interaction.
async fn handle_autocomplete(app: Arc<App>, ctx: AutocompleteContext<'_>) {
    let command_name = ctx.command_name();

    let Some(command) = app.commands.get(&command_name) else {
        return;
    };

    if let Err(e) = command.handle_autocomplete(app, &ctx).await {
        error!(command = %command_name, error = %e, "Autocomplete failed");
    }
}

/// Handle a component interaction.
async fn handle_component(app: Arc<App>, ctx: MessageComponentContext<'_>) {
    let custom_id = ctx.custom_id();
    let command_name = match custom_id.split_once('-') {
        Some((cmd, _)) => cmd,
        None => custom_id,
    };

    let Some(command) = app.commands.get(command_name) else {
        warn!("Unknown command for component interaction: {command_name}");
        return;
    };

    info!(
        command = %command_name,
        custom_id = %custom_id,
        user_id = ?ctx.user_id(),
        "Component interaction",
    );

    // Owner check
    if command.meta().owner_only && !Config::is_bot_owner(ctx.user_id()) {
        let err = CommandError::NotOwner;
        send_error_response(&app, ctx.interaction, ctx.has_sent_initial_response(), &err).await;
        return;
    }

    if let Err(e) = command.handle_component(app.clone(), &ctx).await {
        error!(command = %command_name, error = %e, "Component interaction failed");
        send_error_response(&app, ctx.interaction, ctx.has_sent_initial_response(), &e).await;
    }
}

/// Send an ephemeral error reply.
#[t_ns(namespace = "events.interaction_create")]
async fn send_error_response(
    app: &App,
    interaction: &ApiInteraction,
    has_responded: bool,
    err: &CommandError,
) {
    warn!("Command error: {:?}", err);

    // Real errors are sent to the logs channel
    if !matches!(
        err,
        CommandError::NotOwner | CommandError::UnknownCommand(_)
    ) {
        let logger = app.remote_logger.clone();
        tokio::spawn(
            async move {
                if let Err(e) = logger
                    .send_warning("A command error occurred, check the logs")
                    .await
                {
                    error!(error = %e, "Failed to send remote warning");
                }
            }
            .in_current_span(),
        );
    }

    let locale = interaction
        .locale
        .as_deref()
        .map_or(Locale::DEFAULT, from_discord_locale);

    let content = match err {
        CommandError::NotOwner => t!(locale, "err_missing_permissions"),
        CommandError::UnknownCommand(_) => err.to_string(),
        _ => t!(locale, "/common.errors.err_unknown"),
    };

    let message = RestInteractionResponseMessage::new()
        .embeds(vec![
            EmbedBuilder::new()
                .color(Palette::DANGER.int)
                .description(format!("{} {content}", Emojis::WARN))
                .build(),
        ])
        .ephemeral(true);

    let result = if has_responded {
        app.api
            .create_interaction_followup(interaction.application_id, &interaction.token, message)
            .await
            .map(|_| ())
            .map_err(anyhow::Error::from)
    } else {
        let body = RestCreateInteractionResponseBody::new(
            InteractionResponseType::ChannelMessageWithSource,
        )
        .data(message);
        app.api
            .create_interaction_response(interaction.id, &interaction.token, body)
            .await
            .map(|_| ())
            .map_err(anyhow::Error::from)
    };

    if let Err(e) = result {
        error!(error = %e, "Failed to send error response");
    }
}
