mod common;

use common::Post;
use crenspire_translatable::{
    Translations, order_by_translation, set_locale, where_has_translation, where_missing_translation,
    where_translation, where_translation_contains, where_translation_in,
};
use laravel::model::{create, update};
use laravel::testing::prelude::*;

fn hello() -> Translations {
    Translations::of([("en", "Hello"), ("hi", "नमस्ते")])
}

#[laravel::test(app = common::create)]
async fn translations_read_the_current_locale_with_fallback(_app: Application) {
    let mut title = hello();

    assert_eq!(title.get(), "Hello");
    assert_eq!(title.get_in("hi-IN"), "नमस्ते");
    assert_eq!(title.get_in("fr"), "Hello");
    assert_eq!(title.exactly("fr"), None);

    set_locale("hi");
    assert_eq!(title.get(), "नमस्ते");

    title.set("fr", "Bonjour").forget(["hi"]);
    assert_eq!(title.locales(), ["en", "fr"]);
}

#[laravel::test(app = common::create)]
async fn translations_round_trip_through_the_database(_app: Application) -> laravel::Result<()> {
    let mut post = create!(Post { title: hello() }).await?;

    let mut title = post.title.clone();
    title.set("fr", "Bonjour");
    update!(post { title }).await?;

    let fresh = Post::find_or_fail(post.id).await?;
    assert_eq!(fresh.title.exactly("fr"), Some("Bonjour"));
    assert_eq!(fresh.title.exactly("hi"), Some("नमस्ते"));

    Ok(())
}

#[laravel::test(app = common::create)]
async fn query_conditions(_app: Application) -> laravel::Result<()> {
    let hello = create!(Post { title: hello() }).await?;
    let bye = create!(Post {
        title: (Translations::of([("en", "Goodbye")]))
    })
    .await?;

    let found = Post::query()
        .filter(where_translation(Post::title, "hi", "नमस्ते"))
        .get()
        .await?;
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].id, hello.id);

    let found = Post::query()
        .filter(where_translation_in(Post::title, ["hi", "en"], "Goodbye"))
        .get()
        .await?;
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].id, bye.id);

    let found = Post::query()
        .filter(where_missing_translation(Post::title, "hi"))
        .get()
        .await?;
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].id, bye.id);

    let found = Post::query()
        .filter(where_has_translation(Post::title, "hi"))
        .get()
        .await?;
    assert_eq!(found.len(), 1);

    let found = Post::query()
        .filter(where_translation_contains(Post::title, "en", "good"))
        .get()
        .await?;
    assert_eq!(found.len(), 1);

    let found = Post::query()
        .order_by(order_by_translation(Post::title, "en"))
        .get()
        .await?;
    assert_eq!(found[0].id, bye.id);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn json_renders_the_requests_locale(app: Application) -> laravel::Result<()> {
    let post = create!(Post { title: hello() }).await?;
    let path = format!("/posts/{}", post.id);

    app.get(&path).await.assert_ok().assert_json_path("title", "Hello");
    app.get(format!("{path}?locale=hi"))
        .await
        .assert_json_path("title", "नमस्ते");
    app.get(format!("{path}?locale=de"))
        .await
        .assert_json_path("title", "Hello");
    app.get(&path)
        .header("accept-language", "hi-IN,hi;q=0.9,en;q=0.5")
        .await
        .assert_json_path("title", "नमस्ते");

    Ok(())
}

fn map_app() -> Application {
    common::configure().with_env("TRANSLATABLE_RENDER", "map").create()
}

#[laravel::test(app = map_app)]
async fn the_map_rendering(app: Application) -> laravel::Result<()> {
    let post = create!(Post { title: hello() }).await?;

    app.get(format!("/posts/{}", post.id))
        .await
        .assert_json_path("title.hi", "नमस्ते");

    Ok(())
}

#[laravel::test]
async fn a_fallback_outside_the_supported_locales_stops_the_application() {
    let error = common::configure()
        .with_env("TRANSLATABLE_LOCALES", "hi")
        .create()
        .boot()
        .await
        .expect_err("booting should fail")
        .to_string();

    assert!(error.contains("TRANSLATABLE_LOCALES"), "got {error}");
}
