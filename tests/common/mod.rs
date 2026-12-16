//! The test application: a `Post` with a translatable title, and a route that returns it.

#![allow(dead_code, reason = "each test crate uses a part of the helpers")]

use crenspire_translatable::{TranslatableServiceProvider, Translations};
use laravel::foundation::ApplicationBuilder;
use laravel::model::model;
use laravel::prelude::Json;
use laravel::testing::prelude::*;

laravel::db::migrations!(pub fn migrations = "tests/migrations");

/// A post with a translatable title that renders in the request's locale.
#[model]
pub struct Post {
    pub id: i64,
    #[serde(serialize_with = "crenspire_translatable::localized")]
    pub title: Translations,
}

pub async fn show(post: Post) -> Json<Post> {
    Json(post)
}

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("DB_CONNECTION", "sqlite"),
            ("DATABASE_URL", "sqlite::memory:"),
            ("TRANSLATABLE_LOCALE", "en"),
            ("TRANSLATABLE_FALLBACK_LOCALE", "en"),
            ("TRANSLATABLE_LOCALES", "en,hi,fr"),
        ])
        .with_providers(|providers| {
            providers.add(TranslatableServiceProvider);
        })
        .with_migrations(migrations())
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/posts/{post}", show);
            });
        })
        .refresh_database()
}

pub fn create() -> Application {
    configure().create()
}
