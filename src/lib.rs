//! Translatable model attributes for [Laravel Rust](https://github.com/laravel/rust-framework), in
//! the spirit of `spatie/laravel-translatable`.
//!
//! A translatable attribute is a JSON column holding one string per locale, such as
//! `{"en": "Hello", "hi": "नमस्ते"}`, and a [`Translations`] field on the model. Register the
//! provider in `src/app.rs`:
//!
//! ```no_run
//! use laravel::Application;
//!
//! Application::configure().with_providers(|providers| {
//!     providers.add(crenspire_translatable::TranslatableServiceProvider);
//! });
//! ```
//!
//! ```no_run
//! use crenspire_translatable::Translations;
//! use laravel::model::model;
//!
//! #[model]
//! pub struct Post {
//!     pub id: i64,
//!     #[serde(serialize_with = "crenspire_translatable::localized")]
//!     pub title: Translations,
//! }
//!
//! # fn example(post: Post) {
//! let title = post.title.get(); // in the request's locale, or the fallback
//! # }
//! ```
//!
//! # Configuration
//!
//! [`TranslatableConfig`] reads these environment variables:
//!
//! | Variable | Default | Meaning |
//! | --- | --- | --- |
//! | `TRANSLATABLE_LOCALE` | `APP_LOCALE`, then `en` | Locale when the request names none. |
//! | `TRANSLATABLE_FALLBACK_LOCALE` | `APP_FALLBACK_LOCALE`, then the locale | Read when a translation is missing. |
//! | `TRANSLATABLE_FALLBACK_ANY` | `false` | When both are missing, read any translation. |
//! | `TRANSLATABLE_LOCALES` | any | Supported locales, comma-separated. Must include the fallback. |
//! | `TRANSLATABLE_RENDER` | `locale` | How [`localized`] renders: `locale` or `map`. |
//! | `TRANSLATABLE_MIDDLEWARE` | `true` | Add [`SetLocale`] to the `web` and `api` groups. |
//! | `TRANSLATABLE_QUERY` | `locale` | Query parameter that picks the locale; empty turns it off. |
//! | `TRANSLATABLE_ACCEPT_LANGUAGE` | `true` | Pick the locale from `Accept-Language`. |
//!
//! The package targets Laravel Rust 0.4, which is in beta, and may need changes when the framework
//! releases breaking changes.

#![warn(missing_docs)]

mod config;
mod locale;
mod query;
mod rules;
mod translations;

use laravel::config::{Config, Env};
use laravel::container::{Container, Registrar};
use laravel::foundation::ServiceProvider;

pub use self::config::{InvalidRender, Render, TranslatableConfig};
pub use self::locale::{SetLocale, fallback_locale, locale, set_locale};
pub use self::query::{
    order_by_translation, where_has_translation, where_missing_translation, where_translation,
    where_translation_contains, where_translation_in,
};
pub use self::rules::{AllowedLocales, RequireFallback, RequireLocales};
pub use self::translations::{Translations, localized, localized_option};

/// The package's service provider. Register it in `src/app.rs` with `with_providers`.
///
/// It reads [`TranslatableConfig`] from the environment, adds [`SetLocale`] to the `web` and `api`
/// middleware groups unless `TRANSLATABLE_MIDDLEWARE` is off, and refuses to boot with locales
/// that can't be JSON path keys or a fallback outside `TRANSLATABLE_LOCALES`.
#[derive(Debug, Clone, Copy, Default)]
pub struct TranslatableServiceProvider;

impl ServiceProvider for TranslatableServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }

    fn register(&self, app: &mut Registrar) {
        if app.config().section::<TranslatableConfig>().middleware {
            app.middleware().web(|web| {
                web.append(SetLocale);
            });
            app.middleware().api(|api| {
                api.append(SetLocale);
            });
        }
    }

    async fn boot(&self, app: &Container) -> laravel::Result<()> {
        app.config().section::<TranslatableConfig>().check()
    }
}
