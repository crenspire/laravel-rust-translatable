//! Validation rules for translatable form fields.

use std::collections::BTreeMap;

use laravel::validation::{Field, Message, RuleError, ValidationRule};

use crate::config::{TranslatableConfig, valid_locale};

/// Requires a translation in the fallback locale, so every model can always be shown in some
/// language:
///
/// ```no_run
/// use crenspire_translatable::{AllowedLocales, RequireFallback, Translations};
///
/// #[laravel::input]
/// pub struct StorePost {
///     #[validate(RequireFallback, AllowedLocales::configured())]
///     pub title: Translations,
/// }
/// ```
///
/// It checks missing fields too.
#[derive(Debug, Clone, Copy, Default)]
pub struct RequireFallback;

impl ValidationRule for RequireFallback {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        RequireLocales::new([TranslatableConfig::current().fallback()])
            .validate(field)
            .await
    }

    fn implicit(&self) -> bool {
        true
    }
}

/// Requires a translation in each of its locales.
#[derive(Debug, Clone, Default)]
pub struct RequireLocales(Vec<String>);

impl RequireLocales {
    /// Requires `locales`.
    #[must_use]
    pub fn new<L: Into<String>>(locales: impl IntoIterator<Item = L>) -> Self {
        Self(locales.into_iter().map(Into::into).collect())
    }
}

impl ValidationRule for RequireLocales {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let translations = translations_of(field)?;
        let missing: Vec<&str> = self
            .0
            .iter()
            .filter(|locale| {
                translations
                    .get(*locale)
                    .is_none_or(|value| value.as_deref().is_none_or(|value| value.trim().is_empty()))
            })
            .map(String::as_str)
            .collect();
        if missing.is_empty() {
            return Ok(());
        }

        Err(field.reject(
            Message::new("The :attribute field needs a translation in :locales.").with("locales", missing.join(", ")),
        ))
    }

    fn implicit(&self) -> bool {
        true
    }
}

/// Rejects translations in locales outside its list.
#[derive(Debug, Clone, Default)]
pub struct AllowedLocales(Option<Vec<String>>);

impl AllowedLocales {
    /// Allows `locales`.
    #[must_use]
    pub fn new<L: Into<String>>(locales: impl IntoIterator<Item = L>) -> Self {
        Self(Some(locales.into_iter().map(Into::into).collect()))
    }

    /// Allows `TRANSLATABLE_LOCALES`, or any valid locale when it is empty.
    #[must_use]
    pub const fn configured() -> Self {
        Self(None)
    }
}

impl ValidationRule for AllowedLocales {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let translations = translations_of(field)?;
        let allowed = match &self.0 {
            Some(locales) => locales.clone(),
            None => TranslatableConfig::current().locales,
        };
        let rejected = translations
            .keys()
            .find(|locale| !valid_locale(locale) || !allowed.is_empty() && !allowed.contains(*locale));
        match rejected {
            Some(locale) => Err(field.reject(
                Message::new("The :attribute field has a translation in :locale, which isn't a supported language.")
                    .with("locale", locale.clone()),
            )),
            None => Ok(()),
        }
    }
}

/// Reads the field as an object of translations. A missing field reads as none.
fn translations_of(field: &Field<'_>) -> Result<BTreeMap<String, Option<String>>, RuleError> {
    let Some(value) = field.value else {
        return Ok(BTreeMap::new());
    };

    let reject = || field.reject("The :attribute field must be an object of translations, such as {\"en\": \"...\"}.");
    let Some(object) = value.as_object() else {
        return Err(reject());
    };
    object
        .iter()
        .map(|(locale, text)| {
            if text.is_null() {
                Ok((locale.clone(), None))
            } else if let Some(text) = text.as_str() {
                Ok((locale.clone(), Some(text.to_owned())))
            } else {
                Err(reject())
            }
        })
        .collect()
}
