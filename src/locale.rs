//! The current locale, and the middleware that picks it for each request.

use laravel::context::{self, Context};
use laravel::http::{Middleware, Next, Request, Response};

use crate::config::{TranslatableConfig, valid_locale};

/// The hidden context value that holds the current locale.
const KEY: &str = "translatable.locale";

/// Makes `locale` the current locale for the rest of the request, command, or job. A queued job
/// starts with the values of the context that dispatched it, so it keeps the request's locale.
///
/// # Panics
///
/// Panics outside the application, as `laravel::context::add_hidden` does.
pub fn set_locale(locale: &str) {
    context::add_hidden(KEY, locale);
}

/// Returns the current locale: the one [`set_locale`] or the [`SetLocale`] middleware set, or
/// `TRANSLATABLE_LOCALE`. Outside the application it returns `en`.
#[must_use]
pub fn locale() -> String {
    if Context::current().is_some()
        && let Some(locale) = context::get_hidden::<String>(KEY).filter(|locale| valid_locale(locale))
    {
        return locale;
    }

    TranslatableConfig::current().locale
}

/// Returns the locale read when a translation is missing.
#[must_use]
pub fn fallback_locale() -> String {
    TranslatableConfig::current().fallback().to_owned()
}

/// A middleware that picks each request's locale from the first of these that names a supported
/// one:
///
/// 1. the query string parameter `TRANSLATABLE_QUERY`, as in `?locale=hi`;
/// 2. the `Accept-Language` header, matched against `TRANSLATABLE_LOCALES`.
///
/// The provider adds it to the `web` and `api` groups unless `TRANSLATABLE_MIDDLEWARE` is off.
#[derive(Debug, Clone, Copy, Default)]
pub struct SetLocale;

impl Middleware for SetLocale {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        let config = TranslatableConfig::current();

        let picked = query_value(request.uri().query().unwrap_or_default(), &config.query_parameter)
            .filter(|locale| config.supports(locale))
            .or_else(|| {
                (config.accept_language && !config.locales.is_empty())
                    .then(|| negotiate(request.header("accept-language").unwrap_or_default(), &config.locales))
                    .flatten()
            });
        if let Some(locale) = picked {
            set_locale(&locale);
        }

        Ok(next.run(request).await)
    }
}

/// Returns the value of the query string parameter `name`, or `None`.
fn query_value(query: &str, name: &str) -> Option<String> {
    if name.is_empty() {
        return None;
    }
    query.split('&').find_map(|pair| {
        let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
        (key == name && !value.is_empty()).then(|| value.to_owned())
    })
}

/// Returns the supported locale the `Accept-Language` header prefers most, matching `hi-IN` to
/// `hi` when only `hi` is supported.
pub(crate) fn negotiate(header: &str, supported: &[String]) -> Option<String> {
    let mut best: Option<(String, f32)> = None;
    for part in header.split(',') {
        let mut pieces = part.trim().split(';');
        let tag = pieces.next().unwrap_or_default().trim();
        let quality = pieces
            .find_map(|param| param.trim().strip_prefix("q=").and_then(|q| q.parse::<f32>().ok()))
            .unwrap_or(1.0);
        if best.as_ref().is_some_and(|(_, best)| quality <= *best) || quality <= 0.0 {
            continue;
        }
        if let Some(locale) = match_locale(tag, supported) {
            best = Some((locale, quality));
        }
    }

    best.map(|(locale, _)| locale)
}

/// Returns the supported locale that `tag` names, ignoring case and accepting the tag's language
/// alone.
fn match_locale(tag: &str, supported: &[String]) -> Option<String> {
    let tag = tag.replace('_', "-");
    let language = tag.split('-').next().unwrap_or_default().to_owned();
    [tag, language].into_iter().find_map(|candidate| {
        supported
            .iter()
            .find(|locale| locale.replace('_', "-").eq_ignore_ascii_case(&candidate))
            .cloned()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accept_language_picks_the_best_supported_locale() {
        let supported = vec!["en".to_owned(), "hi".to_owned()];

        assert_eq!(negotiate("hi-IN,hi;q=0.9,en;q=0.5", &supported).as_deref(), Some("hi"));
        assert_eq!(negotiate("fr, en;q=0.4", &supported).as_deref(), Some("en"));
        assert_eq!(negotiate("de", &supported), None);
    }

    #[test]
    fn query_values() {
        assert_eq!(query_value("page=2&locale=hi", "locale").as_deref(), Some("hi"));
        assert_eq!(query_value("locale=", "locale"), None);
        assert_eq!(query_value("locale=hi", ""), None);
    }
}
