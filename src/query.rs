//! Conditions and orders that read one locale of a translatable column.
//!
//! Each reads the column's JSON key with the framework's `column->key` path, which every database
//! compiles to its own JSON function:
//!
//! ```no_run
//! use crenspire_translatable::{Translations, order_by_translation, where_translation};
//! # use laravel::model::model;
//! # #[model] pub struct Post { pub id: i64, pub title: Translations }
//!
//! # async fn example() -> laravel::Result<()> {
//! let posts = Post::query()
//!     .filter(where_translation(Post::title, "hi", "नमस्ते"))
//!     .order_by(order_by_translation(Post::title, "en"))
//!     .get()
//!     .await?;
//! # Ok(()) }
//! ```
//!
//! A locale that isn't a valid JSON path key (letters, digits, `_`, and `-`) fails the query.

use laravel::db::{self, Condition, Order};
use laravel::model::Column;

use crate::translations::Translations;

/// Matches the rows whose column is `value` in `locale`.
pub fn where_translation<M>(column: Column<M, Translations>, locale: &str, value: &str) -> Condition {
    column.path(locale).eq(value.to_owned())
}

/// Matches the rows whose column is `value` in any of `locales`. No locales match no rows.
pub fn where_translation_in<'a, M>(
    column: Column<M, Translations>,
    locales: impl IntoIterator<Item = &'a str>,
    value: &str,
) -> Condition {
    db::any(
        locales
            .into_iter()
            .map(|locale| where_translation(column, locale, value)),
    )
}

/// Matches the rows whose column contains `text` in `locale`, for search boxes. `%` and `_` in
/// `text` match only themselves.
pub fn where_translation_contains<M>(column: Column<M, Translations>, locale: &str, text: &str) -> Condition {
    column.path(locale).contains(text)
}

/// Matches the rows whose column has a translation in `locale`.
pub fn where_has_translation<M>(column: Column<M, Translations>, locale: &str) -> Condition {
    column.path(locale).is_not_null()
}

/// Matches the rows whose column has no translation in `locale`, to find work for translators.
pub fn where_missing_translation<M>(column: Column<M, Translations>, locale: &str) -> Condition {
    column.path(locale).is_null()
}

/// Sorts by the column's translation in `locale`.
pub fn order_by_translation<M>(column: Column<M, Translations>, locale: &str) -> Order {
    column.path(locale).asc()
}
