//! The host registry (T34.3): the demo's asset module, which the panel loads with the import map of
//! its shared modules, and the Calendar, a page that the host's React renders inside the panel's
//! layout with props typed by `CalendarProps`.

use app::models::{Meetup, Post, Role};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::{Dates, Timestamp, ToSpan, today};
use serde_json::{Value, json};

use crate::support::staff;

#[laravel::test]
async fn the_panel_loads_the_asset_module_with_its_shared_modules(app: Application) -> laravel::Result<()> {
    let editor = staff(Role::Editor).await?;

    let html = app.get("/admin").acting_as(&editor).await.text();
    let map = html
        .find(r#"<script type="importmap" nonce=""#)
        .expect("the page has an import map");
    let script = html
        .find(r#"<script type="module""#)
        .expect("the page loads Halogen's script");
    assert!(map < script, "the import map precedes every module script: {html}");
    for specifier in [
        "\"react\":",
        "\"react/jsx-runtime\":",
        "\"react-dom\":",
        "\"@inertiajs/react\":",
        "\"@halogenhq/react\":",
        "\"@halogenhq/react/registry\":\"http://localhost/vendor/halogen/runtime/halogen-registry.js?id=",
    ] {
        assert!(html.contains(specifier), "the import map maps {specifier}: {html}");
    }
    assert!(html.contains(r#"<link rel="modulepreload" href="/build/halogen-extensions.js" nonce=""#));

    app.get("/admin").acting_as(&editor).await.assert_halogen().equals(
        "panel.assetModules",
        ["/build/halogen-extensions.js", "/build/redirects.js"],
    );
    Ok(())
}

#[laravel::test]
async fn the_calendar_shows_the_months_posts_and_meetups(app: Application) -> laravel::Result<()> {
    let editor = staff(Role::Editor).await?;
    let now = Timestamp::now();
    create!(Post::factory().published() { title: "Rust 1.92 lands", published_at: now }).await?;
    create!(Post::factory().published() { title: "An old story", published_at: now - (400 * 24).hours() }).await?;
    create!(Post::factory() { title: "A draft" }).await?;
    create!(Meetup::factory() { title: "Rust Hanoi", starts_at: now }).await?;

    let page = app
        .get("/admin/calendar")
        .acting_as(&editor)
        .await
        .assert_ok()
        .assert_halogen();
    page.component("Calendar")
        .equals("title", "Calendar")
        .equals("props.month", today().format("%Y-%m"));
    let events: Vec<_> = page
        .prop("props.events")
        .and_then(Value::as_array)
        .expect("the month's events")
        .iter()
        .map(|event| (event["kind"].clone(), event["title"].clone()))
        .collect();
    assert_eq!(
        events,
        [
            (json!("post"), json!("Rust 1.92 lands")),
            (json!("meetup"), json!("Rust Hanoi"))
        ]
    );
    Ok(())
}

#[laravel::test]
async fn the_calendar_shows_writers_their_own_posts_that_are_still_out(app: Application) -> laravel::Result<()> {
    let (editor, author) = (staff(Role::Editor).await?, staff(Role::Author).await?);
    let now = Timestamp::now();
    create!(Post::factory().published() { user: &author, title: "Mine", published_at: now }).await?;
    create!(Post::factory().published() { user: &editor, title: "The editor's", published_at: now }).await?;
    // Unpublished since: it keeps its publication time, but is no longer out.
    create!(Post::factory() { user: &author, title: "Withdrawn", published_at: now }).await?;

    for (user, expected) in [(&author, vec!["Mine"]), (&editor, vec!["Mine", "The editor's"])] {
        let page = app.get("/admin/calendar").acting_as(user).await.assert_halogen();
        let mut posts: Vec<String> = page
            .prop("props.events")
            .and_then(Value::as_array)
            .expect("the month's events")
            .iter()
            .filter(|event| event["kind"] == "post")
            .filter_map(|event| event["title"].as_str().map(str::to_owned))
            .collect();
        posts.sort();
        assert_eq!(posts, expected);
    }
    Ok(())
}

#[laravel::test]
async fn the_calendar_has_a_sidebar_item_in_the_newsroom(app: Application) -> laravel::Result<()> {
    let editor = staff(Role::Editor).await?;

    let page = app.get("/admin").acting_as(&editor).await.assert_halogen();
    let newsroom = page
        .prop("panel.navigation")
        .and_then(Value::as_array)
        .and_then(|groups| groups.iter().find(|group| group["label"] == "Newsroom"))
        .expect("the Newsroom group")
        .clone();
    let calendar = newsroom["items"]
        .as_array()
        .and_then(|items| items.iter().find(|item| item["label"] == "Calendar"))
        .expect("the Calendar item");
    assert_eq!(
        (&calendar["url"], &calendar["icon"]),
        (&json!("/admin/calendar"), &json!("calendar"))
    );
    Ok(())
}

#[laravel::test]
async fn a_guest_is_sent_to_log_in(app: Application) -> laravel::Result<()> {
    app.get("/admin/calendar").await.assert_redirect_to("/admin/login");
    Ok(())
}

#[laravel::test]
async fn the_calendar_counts_the_meetups_of_the_week_in_its_badge(app: Application) -> laravel::Result<()> {
    let author = staff(Role::Author).await?;
    let now = Timestamp::now();
    create!(Meetup::factory() { title: "Rust Hanoi", starts_at: now }).await?;
    create!(Meetup::factory() { title: "Async Saigon", starts_at: now + 48.hours() }).await?;
    create!(Meetup::factory() { title: "Next month", starts_at: now + (30 * 24).hours() }).await?;

    app.get("/admin")
        .acting_as(&author)
        .await
        .assert_halogen()
        .equals("panel.hasNavigationBadges", true)
        .reload_only(&["navigationBadges"])
        .await
        .equals(
            "navigationBadges./admin/calendar",
            json!({ "label": "2", "tooltip": "Meetups this week" }),
        );
    Ok(())
}
