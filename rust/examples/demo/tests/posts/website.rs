//! A post on the website, outside the panels: a public post under its title's slug and its own, from its
//! publication time through its last day, with the publisher's JSON-LD from the publication's settings,
//! and a 404 for any other post and address.

use app::admin::pages::Settings;
use app::models::{Post, Role, User, Visibility};
use halogen_settings::Group;
use laravel::Application;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::{Timestamp, ToSpan};

use crate::support::forge;

#[laravel::test]
async fn the_website_shows_a_public_post_under_its_titles_slug_and_its_own(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let author =
        create!(User::factory().has(User::publications, &forge) { name: "Ann Tran", role: Role::Author }).await?;
    let public = create!(Post::factory().published() {
        publication: &forge,
        user: &author,
        title: "Async Rust in production",
        excerpt: Some("What a year of Tokio taught one team.".to_owned()),
        content: Some("<h2>The runtime held</h2><p>Three services moved in a quarter.</p>".to_owned()),
    })
    .await?;
    let last_day = create!(Post::factory().published() {
        publication: &forge,
        user: &author,
        title: "Rust 1.92 lands",
        expires_on: Some(laravel::now().date()),
    })
    .await?;

    let page = app.get("/read/forge/async-rust-in-production").await.assert_ok().text();
    for shown in [
        "<title>Async Rust in production · The Forge</title>",
        "What a year of Tokio taught one team.",
        "By Ann Tran",
        "<h2>The runtime held</h2><p>Three services moved in a quarter.</p>",
    ] {
        assert!(page.contains(shown), "the website shows {page}");
    }
    app.get(format!("/read/forge/{}", last_day.slug)).await.assert_ok();

    // The Anvil has no post of that slug.
    app.get(format!("/read/anvil/{}", public.slug)).await.assert_not_found();
    app.get(format!("/read/nowhere/{}", public.slug))
        .await
        .assert_not_found();

    let hidden = [
        create!(Post::factory() { publication: &forge, user: &author, title: "Unfinished" }).await?,
        create!(Post::factory().published() {
            publication: &forge,
            user: &author,
            title: "For members",
            visibility: Visibility::Members,
        })
        .await?,
        create!(Post::factory().published() {
            publication: &forge,
            user: &author,
            title: "For the staff",
            visibility: Visibility::Private,
        })
        .await?,
        create!(Post::factory().published() {
            publication: &forge,
            user: &author,
            title: "Out on Friday",
            published_at: Some(Timestamp::now() + 1.hour()),
        })
        .await?,
        create!(Post::factory().published() {
            publication: &forge,
            user: &author,
            title: "Last week's offer",
            expires_on: Some(laravel::now().date().saturating_sub(1.day())),
        })
        .await?,
    ];
    for post in hidden {
        app.get(format!("/read/forge/{}", post.slug)).await.assert_not_found();
    }

    // Any other address is a 404, outside the panels as inside them.
    app.get(format!("/forge/posts/{}", public.slug))
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn a_public_post_carries_the_publishers_json_ld_which_no_value_breaks_out_of(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let author = create!(User::factory().has(User::publications, &forge) { role: Role::Author }).await?;
    create!(Post::factory().published() { publication: &forge, user: &author, title: "Async Rust in production" })
        .await?;
    Settings::default().save().await?;
    let page = app.get("/read/forge/async-rust-in-production").await.assert_ok().text();
    assert!(
        !page.contains("application/ld+json"),
        "no JSON-LD while the settings have none: {page}"
    );

    Settings {
        structured_data: Some(
            r#"{"@context":"https://schema.org","@type":"NewsMediaOrganization","name":"The Forge</script><script>alert(1)</script>"}"#
                .to_owned(),
        ),
        ..Settings::default()
    }
    .save()
    .await?;
    let page = app.get("/read/forge/async-rust-in-production").await.assert_ok().text();
    let script = r#"<script type="application/ld+json">{"@context":"https://schema.org","@type":"NewsMediaOrganization","name":"The Forge\u003c/script\u003e\u003cscript\u003ealert(1)\u003c/script\u003e"}</script>"#;
    assert!(page.contains(script), "the website shows {page}");
    assert!(!page.contains("<script>alert(1)"), "{page}");
    Ok(())
}
