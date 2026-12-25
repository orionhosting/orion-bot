use crate::prelude::*;

/// Help users troubleshoot errors with their servers.
pub struct TroubleshootCommand;

command_meta! {
    META = CommandMeta::builder("troubleshoot", t!("commands.troubleshoot.description"))
        .description_localizations(localize_key(|locale| t!(locale, "commands.troubleshoot.description")))
        .category("Informations")
        .installations(&[
            ApplicationIntegrationType::GuildInstall,
            ApplicationIntegrationType::UserInstall,
        ])
        .contexts(&[
            InteractionContextType::Guild,
            InteractionContextType::BotDm,
            InteractionContextType::PrivateChannel,
        ])
}

#[async_trait]
impl Command<App> for TroubleshootCommand {
    fn meta(&self) -> &CommandMeta {
        &META
    }

    async fn handle_command(&self, _app: Arc<App>, ctx: &SlashContext) -> CommandResult {
        let message = build_troubleshoot_menu(&ctx.i18n_locale(), "home")?;
        ctx.reply(message).await?;

        Ok(())
    }

    async fn handle_component(
        &self,
        _app: Arc<App>,
        ctx: &MessageComponentContext,
    ) -> CommandResult {
        let path = ctx.options().get_string(0).unwrap_or("home");
        let message = build_troubleshoot_menu(&ctx.i18n_locale(), path)?;
        ctx.update(message).await?;

        Ok(())
    }
}

/// Get the parent path of an option.
fn parent_path(path: &str) -> Option<String> {
    if path == "home" {
        return None;
    }
    let segments: Vec<&str> = path.split(".options.").collect();
    (segments.len() > 1).then(|| segments[..segments.len() - 1].join(".options."))
}

#[t_ns(namespace = "commands.troubleshoot")]
fn build_troubleshoot_menu(
    locale: &Locale,
    path: &str,
) -> Result<RestInteractionResponseMessage, CommandError> {
    let Some(data) = get_node_data(locale, path) else {
        return Err(CommandError::UnknownTroubleshootPath(path.to_string()));
    };

    let mut menu = StringSelectBuilder::new("troubleshoot-select");

    for (path_value, label) in data.options {
        menu = menu.option(StringSelectOptionBuilder::new(label, path_value));
    }

    // Put the return button unless we are in home (no parent path)
    if let Some(return_path) = parent_path(path) {
        menu = menu.option(StringSelectOptionBuilder::new(
            t!(locale, "return"),
            return_path,
        ));
    }

    let container = ContainerBuilder::new()
        .accent_color(Palette::PRIMARY.int)
        .text_display(format!("**{}**\n{}", data.title, data.message))
        .component(ActionRowBuilder::new().component(menu.build()));

    Ok(RestInteractionResponseMessage::new()
        .components_v2(vec![container])
        .disallow_mentions()
        .ephemeral(true))
}

/// Contains the localized strings.
#[derive(Default)]
struct NodeData {
    title: String,
    message: String,
    options: Vec<(&'static str, String)>,
}

impl NodeData {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    pub fn message(mut self, message: impl Into<String>) -> Self {
        self.message = message.into();
        self
    }

    pub fn options(mut self, options: Vec<(&'static str, String)>) -> Self {
        self.options = options;
        self
    }
}

#[t_ns(namespace = "commands.troubleshoot")]
fn get_node_data(locale: &Locale, path: &str) -> Option<NodeData> {
    // Route to submenus based on path prefix
    if path.starts_with("home.options.crash") {
        return get_crash_node_data(locale, path);
    }
    if path.starts_with("home.options.inaccessible") {
        return get_inaccessible_node_data(locale, path);
    }

    // Home menu
    match path {
        "home" => Some(
            NodeData::new()
                .title(t!(locale, "home.title", emoji = Emojis::LOGO))
                .message(t!(locale, "home.message",))
                .options(vec![
                    (
                        "home.options.crash.next",
                        t!(locale, "home.options.crash.label"),
                    ),
                    (
                        "home.options.inaccessible.next",
                        t!(locale, "home.options.inaccessible.label"),
                    ),
                ]),
        ),
        _ => None,
    }
}

#[t_ns(namespace = "commands.troubleshoot.home.options.crash.next")]
fn get_crash_node_data(locale: &Locale, path: &str) -> Option<NodeData> {
    match path.trim_start_matches("home.options.crash.next") {
        "" => Some(
            NodeData::new()
                .title(t!(locale, "title"))
                .message(t!(locale, "message"))
                .options(vec![
                    (
                        "home.options.crash.next.options.module_not_found",
                        t!(locale, "options.module_not_found.label"),
                    ),
                    (
                        "home.options.crash.next.options.port_in_use",
                        t!(locale, "options.port_in_use.label"),
                    ),
                    (
                        "home.options.crash.next.options.syntax_error",
                        t!(locale, "options.syntax_error.label"),
                    ),
                    (
                        "home.options.crash.next.options.insufficient_memory",
                        t!(locale, "options.insufficient_memory.label"),
                    ),
                    (
                        "home.options.crash.next.options.stay_starting_state",
                        t!(locale, "options.stay_starting_state.label"),
                    ),
                ]),
        ),
        ".options.module_not_found" => Some(
            NodeData::new()
                .title(format!(
                    "## {}",
                    t!(locale, "options.module_not_found.label")
                ))
                .message(t!(locale, "options.module_not_found.message")),
        ),
        ".options.port_in_use" => Some(
            NodeData::new()
                .title(format!("## {}", t!(locale, "options.port_in_use.label")))
                .message(t!(locale, "options.port_in_use.message")),
        ),
        ".options.syntax_error" => Some(
            NodeData::new()
                .title(format!("## {}", t!(locale, "options.syntax_error.label")))
                .message(t!(locale, "options.syntax_error.message")),
        ),
        ".options.insufficient_memory" => Some(
            NodeData::new()
                .title(format!(
                    "## {}",
                    t!(locale, "options.insufficient_memory.label")
                ))
                .message(t!(locale, "options.insufficient_memory.message")),
        ),
        ".options.stay_starting_state" => Some(
            NodeData::new()
                .title(format!(
                    "## {}",
                    t!(locale, "options.stay_starting_state.label")
                ))
                .message(t!(locale, "options.stay_starting_state.message")),
        ),
        _ => None,
    }
}

#[t_ns(namespace = "commands.troubleshoot.home.options.inaccessible")]
fn get_inaccessible_node_data(locale: &Locale, path: &str) -> Option<NodeData> {
    match path.trim_start_matches("home.options.inaccessible") {
        ".next" => Some(
            NodeData::new()
                .title(t!(locale, "next.title"))
                .message(t!(locale, "next.message"))
                .options(vec![
                    (
                        "home.options.inaccessible.next.options.502",
                        t!(locale, "next.options.502.label"),
                    ),
                    (
                        "home.options.inaccessible.next.options.404",
                        t!(locale, "next.options.404.label"),
                    ),
                    (
                        "home.options.inaccessible.next.options.domain_not_pointing",
                        t!(locale, "next.options.domain_not_pointing.label"),
                    ),
                ]),
        ),
        ".next.options.502" => Some(
            NodeData::new()
                .title(format!("## {}", t!(locale, "next.options.502.label")))
                .message(t!(locale, "next.options.502.message")),
        ),
        ".next.options.404" => Some(
            NodeData::new()
                .title(format!("## {}", t!(locale, "next.options.404.label")))
                .message(t!(locale, "next.options.404.message")),
        ),
        ".next.options.domain_not_pointing" => Some(
            NodeData::new()
                .title(format!(
                    "## {}",
                    t!(locale, "next.options.domain_not_pointing.label")
                ))
                .message(t!(locale, "next.options.domain_not_pointing.message",)),
        ),
        _ => None,
    }
}
