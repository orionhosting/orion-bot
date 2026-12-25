use oxicord::interactions::{MessageComponentContext, SlashContext};

use crate::{Locale, LocaleProvider, localization::from_discord_locale};

macro_rules! locale_provider {
    ($($context:ident),*) => {$(
        impl<'a> LocaleProvider for &$context<'a> {
            fn i18n_locale(&self) -> crate::Locale {
                match &self.interaction.locale {
                    Some(v) => from_discord_locale(v),
                    None => Locale::DEFAULT,
                }
            }
        }
    )*};
}

locale_provider!(SlashContext, MessageComponentContext);
