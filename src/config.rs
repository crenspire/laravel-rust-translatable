//! The package's settings, read from `TRANSLATABLE_*` environment variables.

use std::fmt;
use std::str::FromStr;

use laravel::config::Section;

/// How [`localized`](crate::localized) renders [`Translations`](crate::Translations) in responses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Render {
    /// One string in the current locale, with the fallbacks applied: `"title": "Hello"`.
    #[default]
    Locale,
    /// Every translation: `"title": {"en": "Hello", "hi": "नमस्ते"}`.
    Map,
}

impl fmt::Display for Render {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Locale => "locale",
            Self::Map => "map",
        })
    }
}

impl FromStr for Render {
    type Err = InvalidRender;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value.trim().to_ascii_lowercase().as_str() {
            "locale" => Ok(Self::Locale),
            "map" => Ok(Self::Map),
            _ => Err(InvalidRender(value.to_owned())),
        }
    }
}

/// The error for a `TRANSLATABLE_RENDER` that isn't `locale` or `map`.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("`{0}` isn't a way to render translations: use `locale` or `map`")]
pub struct InvalidRender(pub String);

/// The package's configuration section.
///
/// An application may change the settings in code from `with_config`:
///
/// ```no_run
/// use crenspire_translatable::TranslatableConfig;
/// use laravel::Application;
///
/// Application::configure().with_config(|config, _| {
///     config.section_mut::<TranslatableConfig>().locales = vec!["en".into(), "hi".into()];
/// });
/// ```
#[derive(Debug, Clone, Section)]
pub struct TranslatableConfig {
    /// The locale when the request or context names none.
    #[env("TRANSLATABLE_LOCALE", "APP_LOCALE", default = "en")]
    pub locale: String,

    /// The locale read when a translation is missing. `None` means [`locale`](Self::locale).
    #[env("TRANSLATABLE_FALLBACK_LOCALE", "APP_FALLBACK_LOCALE")]
    pub fallback_locale: Option<String>,

    /// Whether to read any translation there is when both the locale and the fallback are
    /// missing, rather than an empty string.
    #[env("TRANSLATABLE_FALLBACK_ANY", default = false)]
    pub fallback_any: bool,

    /// The supported locales, such as `en,hi`. The [`SetLocale`](crate::SetLocale) middleware
    /// ignores others. Empty allows any locale.
    #[env("TRANSLATABLE_LOCALES", separator = ",")]
    pub locales: Vec<String>,

    /// How [`localized`](crate::localized) renders translations in responses.
    #[env("TRANSLATABLE_RENDER", default = Render::Locale)]
    pub render: Render,

    /// Whether to add [`SetLocale`](crate::SetLocale) to the `web` and `api` middleware groups.
    #[env("TRANSLATABLE_MIDDLEWARE", default = true)]
    pub middleware: bool,

    /// The query string parameter that picks the locale, as in `?locale=hi`. Empty turns it off.
    #[env("TRANSLATABLE_QUERY", default = "locale")]
    pub query_parameter: String,

    /// Whether to pick the locale from the `Accept-Language` header. It needs
    /// [`locales`](Self::locales) to match against.
    #[env("TRANSLATABLE_ACCEPT_LANGUAGE", default = true)]
    pub accept_language: bool,
}

impl TranslatableConfig {
    /// Returns the fallback locale: [`fallback_locale`](Self::fallback_locale), or the locale.
    #[must_use]
    pub fn fallback(&self) -> &str {
        self.fallback_locale
            .as_deref()
            .filter(|locale| !locale.is_empty())
            .unwrap_or(&self.locale)
    }

    /// Returns whether `locale` may be the current locale.
    #[must_use]
    pub fn supports(&self, locale: &str) -> bool {
        valid_locale(locale) && (self.locales.is_empty() || self.locales.iter().any(|known| known == locale))
    }

    /// Returns the running application's settings, or the defaults outside an application.
    pub(crate) fn current() -> Self {
        if laravel::context::Context::current().is_none() {
            return Self::default();
        }
        laravel::config().get::<Self>().cloned().unwrap_or_default()
    }

    /// Returns an error naming the variable to fix when the settings are inconsistent.
    pub(crate) fn check(&self) -> laravel::Result<()> {
        let all = [self.locale.as_str(), self.fallback()]
            .into_iter()
            .chain(self.locales.iter().map(String::as_str));
        for locale in all {
            if !valid_locale(locale) {
                return Err(laravel::abort_with(
                    500,
                    format!(
                        "The locale `{locale}` may hold only letters, digits, `_`, and `-`, since it's a JSON path key: check TRANSLATABLE_LOCALE, TRANSLATABLE_FALLBACK_LOCALE, and TRANSLATABLE_LOCALES."
                    ),
                ));
            }
        }
        if !self.locales.is_empty() && !self.locales.iter().any(|locale| locale == self.fallback()) {
            return Err(laravel::abort_with(
                500,
                format!(
                    "The fallback locale `{}` isn't one of TRANSLATABLE_LOCALES: add it to the list.",
                    self.fallback()
                ),
            ));
        }

        Ok(())
    }
}

/// Returns whether `locale` is a key that every database's JSON path accepts.
pub(crate) fn valid_locale(locale: &str) -> bool {
    !locale.is_empty()
        && locale
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}
