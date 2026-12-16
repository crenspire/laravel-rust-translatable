//! The `Translations` column type.

use std::collections::BTreeMap;

use laravel::db;
use serde::{Deserialize, Serialize, Serializer};

use crate::config::{Render, TranslatableConfig};
use crate::locale::locale;

/// A translatable attribute: one string per locale, stored in a JSON column as
/// `{"en": "Hello", "hi": "नमस्ते"}`.
///
/// Back it with `table.json(..)` in the migration and use it as a model field:
///
/// ```no_run
/// use crenspire_translatable::Translations;
/// use laravel::model::model;
///
/// #[model]
/// pub struct Post {
///     pub id: i64,
///     pub title: Translations,
/// }
/// ```
///
/// A `Translations` field also works in a `#[laravel::input]` form, where it validates as the
/// JSON object it is.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, db::Json)]
#[serde(transparent)]
pub struct Translations(BTreeMap<String, String>);

impl Translations {
    /// Returns translations with none set.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns translations from locale and value pairs:
    ///
    /// ```
    /// use crenspire_translatable::Translations;
    ///
    /// let title = Translations::of([("en", "Hello"), ("hi", "नमस्ते")]);
    /// assert_eq!(title.exactly("hi"), Some("नमस्ते"));
    /// ```
    #[must_use]
    pub fn of<L: Into<String>, V: Into<String>>(pairs: impl IntoIterator<Item = (L, V)>) -> Self {
        let mut translations = Self::new();
        for (locale, value) in pairs {
            translations.set(locale, value);
        }
        translations
    }

    /// Returns the translation in the current locale, or in the fallback locale when that one is
    /// missing.
    #[must_use]
    pub fn get(&self) -> String {
        self.get_in(&locale())
    }

    /// Returns the translation in `locale`. When it is missing, tries the locale's language alone
    /// (`hi` for `hi-IN`), then the fallback locale, then, with `TRANSLATABLE_FALLBACK_ANY`, any
    /// translation. Returns an empty string when none applies.
    #[must_use]
    pub fn get_in(&self, locale: &str) -> String {
        let config = TranslatableConfig::current();

        self.lookup(locale, config.fallback(), config.fallback_any)
            .unwrap_or_default()
            .to_owned()
    }

    /// Returns the translation in `locale` without any fallback.
    #[must_use]
    pub fn exactly(&self, locale: &str) -> Option<&str> {
        self.0.get(locale).map(String::as_str).filter(|value| !value.is_empty())
    }

    /// Returns whether there is a translation in `locale`.
    #[must_use]
    pub fn has(&self, locale: &str) -> bool {
        self.exactly(locale).is_some()
    }

    /// Sets the translation in `locale`. An empty value forgets it.
    pub fn set(&mut self, locale: impl Into<String>, value: impl Into<String>) -> &mut Self {
        let (locale, value) = (locale.into(), value.into());
        if value.is_empty() {
            self.0.remove(&locale);
        } else {
            self.0.insert(locale, value);
        }
        self
    }

    /// Removes the translations in `locales`.
    pub fn forget<'a>(&mut self, locales: impl IntoIterator<Item = &'a str>) -> &mut Self {
        for locale in locales {
            self.0.remove(locale);
        }
        self
    }

    /// Returns every translation, keyed by locale.
    #[must_use]
    pub const fn all(&self) -> &BTreeMap<String, String> {
        &self.0
    }

    /// Returns the locales there are translations in, sorted.
    #[must_use]
    pub fn locales(&self) -> Vec<&str> {
        self.0.keys().map(String::as_str).collect()
    }

    /// Returns whether there are no translations.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    fn lookup(&self, locale: &str, fallback: &str, any: bool) -> Option<&str> {
        let language = locale.replace('_', "-");
        let language = language.split('-').next().unwrap_or_default();

        self.exactly(locale)
            .or_else(|| self.exactly(language))
            .or_else(|| self.exactly(fallback))
            .or_else(|| {
                any.then(|| self.0.values().find(|value| !value.is_empty()).map(String::as_str))
                    .flatten()
            })
    }
}

impl From<BTreeMap<String, String>> for Translations {
    fn from(map: BTreeMap<String, String>) -> Self {
        Self(map.into_iter().filter(|(_, value)| !value.is_empty()).collect())
    }
}

/// Serializes translations as `TRANSLATABLE_RENDER` says: with `locale`, one string in the current
/// locale; with `map`, every translation. Put it on a model field for JSON responses:
///
/// ```no_run
/// use crenspire_translatable::Translations;
/// use laravel::model::model;
///
/// #[model]
/// pub struct Post {
///     pub id: i64,
///     #[serde(serialize_with = "crenspire_translatable::localized")]
///     pub title: Translations,
/// }
/// ```
///
/// The model's columns are written to the database through `Translations`' own encoding, so this
/// only changes responses. It reads the locale from the request's context; outside the application
/// it writes the map. A model that is also deserialized from its JSON, such as one stored in the
/// cache, should not use it.
///
/// # Errors
///
/// Returns the serializer's error.
pub fn localized<S: Serializer>(translations: &Translations, serializer: S) -> Result<S::Ok, S::Error> {
    if laravel::context::Context::current().is_none() || TranslatableConfig::current().render == Render::Map {
        return translations.serialize(serializer);
    }

    serializer.serialize_str(&translations.get())
}

/// [`localized`] for an `Option<Translations>` field.
///
/// # Errors
///
/// Returns the serializer's error.
pub fn localized_option<S: Serializer>(translations: &Option<Translations>, serializer: S) -> Result<S::Ok, S::Error> {
    match translations {
        Some(translations) => localized(translations, serializer),
        None => serializer.serialize_none(),
    }
}
