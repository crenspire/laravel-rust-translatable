# crenspire-translatable

<!-- crenspire:header -->
![Laravel Rust 0.4](https://img.shields.io/badge/Laravel%20Rust-0.4-ff2d20) ![Rust 1.99+](https://img.shields.io/badge/rust-1.99%2B-dea584) [![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

Also available for Laravel Go: [crenspire/laravel-go-translatable](https://github.com/crenspire/laravel-go-translatable).

<!-- crenspire:docs -->
**Documentation:** [crenspire.github.io/laravel-rust-translatable](https://crenspire.github.io/laravel-rust-translatable/)

Translatable model attributes for [Laravel Rust](https://github.com/laravel/rust-framework), in the spirit of `spatie/laravel-translatable`. It's the Rust counterpart of the Go package `github.com/crenspire/laravel-go-translatable`: same JSON shape, same environment variables.

> [!NOTE]
> Laravel Rust is in beta (0.x). This crate targets `laravel-rust` 0.4 and may need changes when the framework releases breaking changes.

## Installation

```shell
cargo add crenspire-translatable
```

Until the crate is published on crates.io, add it from GitHub instead:

```shell
cargo add crenspire-translatable --git https://github.com/crenspire/laravel-rust-translatable
```

```rust
Application::configure()
    .with_providers(|providers| {
        providers.add(crenspire_translatable::TranslatableServiceProvider);
    })
```

The crate has no tables; each translatable attribute is a JSON column of your own model.

## Configuration

| Variable | Default | Meaning |
| --- | --- | --- |
| `TRANSLATABLE_LOCALE` | `APP_LOCALE`, then `en` | Locale when the request names none. |
| `TRANSLATABLE_FALLBACK_LOCALE` | `APP_FALLBACK_LOCALE`, then the locale | Read when a translation is missing. |
| `TRANSLATABLE_FALLBACK_ANY` | `false` | When both are missing, read any translation. |
| `TRANSLATABLE_LOCALES` | any | Supported locales, comma-separated. Must include the fallback. |
| `TRANSLATABLE_RENDER` | `locale` | How `localized` renders: `locale` (one string) or `map`. |
| `TRANSLATABLE_MIDDLEWARE` | `true` | Add `SetLocale` to the `web` and `api` groups. |
| `TRANSLATABLE_QUERY` | `locale` | Query parameter that picks the locale; empty turns it off. |
| `TRANSLATABLE_ACCEPT_LANGUAGE` | `true` | Pick the locale from `Accept-Language` (needs `TRANSLATABLE_LOCALES`). |

The application refuses to boot with a locale that can't be a JSON path key, or a fallback outside `TRANSLATABLE_LOCALES`. The Go package's `TRANSLATABLE_SESSION_KEY` isn't supported yet.

## Translatable attributes

```rust
// migration
table.json("title");

// src/models/post.rs
use crenspire_translatable::Translations;

#[model]
pub struct Post {
    pub id: i64,
    #[serde(serialize_with = "crenspire_translatable::localized")]
    pub title: Translations,
}
```

```rust
let post = create!(Post { title: (Translations::of([("en", "Hello"), ("hi", "नमस्ते")])) }).await?;

post.title.get();            // current locale, else the fallback
post.title.get_in("hi-IN");  // hi-IN, else hi, else the fallback
post.title.exactly("fr");    // None: no fallback
post.title.has("hi");
post.title.all();            // &BTreeMap<String, String>
post.title.locales();

let mut title = post.title.clone();
title.set("fr", "Bonjour").forget(["hi"]);
update!(post { title }).await?;
```

To write one key in place, use the framework's JSON path updates: `post.update_values(values! { "title->hi": "नमस्ते" }).await?`.

## The current locale

`SetLocale` picks each request's locale from `?locale=`, then `Accept-Language`, ignoring locales outside `TRANSLATABLE_LOCALES`, and stores it in the request's context. Read it with `crenspire_translatable::locale()`, or set it yourself with `set_locale("hi")` (for example in a console command). A queued job starts with the dispatching request's context values, so it keeps the locale.

## JSON responses

`#[serde(serialize_with = "crenspire_translatable::localized")]` renders the field as one string in the current locale (`TRANSLATABLE_RENDER=locale`) or as the whole map (`map`). It only changes responses: the column is written through `Translations`' own encoding. Use `localized_option` for an `Option<Translations>` field. Without the attribute, the field always serializes as the map. Don't use it on a model you also deserialize, such as one you cache.

## Querying

```rust
use crenspire_translatable::*;

Post::query().filter(where_translation(Post::title, &locale(), "Hello"));
Post::query().filter(where_translation_in(Post::title, ["en", "hi"], "Hello"));
Post::query().filter(where_translation_contains(Post::title, "en", &search));
Post::query().filter(where_has_translation(Post::title, "hi"));
Post::query().filter(where_missing_translation(Post::title, "hi"));
Post::query().order_by(order_by_translation(Post::title, "en"));
```

They use the typed column's `path`, which each database compiles to its own JSON function.

## Validation

```rust
use crenspire_translatable::{AllowedLocales, RequireFallback, RequireLocales, Translations};

#[laravel::input]
pub struct StorePost {
    #[validate(RequireFallback, AllowedLocales::configured())]
    pub title: Translations,
}
```

- `RequireFallback` requires the fallback locale.
- `RequireLocales::new(["en", "hi"])` requires each locale.
- `AllowedLocales::configured()` rejects locales outside `TRANSLATABLE_LOCALES`; `AllowedLocales::new([...])` uses its own list.

## Testing

```shell
cargo test
```

The tests use an in-memory SQLite database.

## Roadmap

- Remembering the picked locale in the session
- Translatable slugs with `crenspire-sluggable`

## More packages

This package is one of crenspire's community packages for Laravel Rust. See them all at [github.com/crenspire](https://github.com/crenspire).

## License

MIT
