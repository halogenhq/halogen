//! The host registry (T34.3): the demo's asset module, which the panel loads with the import map of
//! its shared modules, and the Calendar, a page that the host's React renders inside the panel's
//! layout with props typed by `CalendarProps`.

use app::models::{Meetup, Post, Role, User};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::{Dates, Timestamp, ToSpan, Weekday, civil};
use serde_json::{Value, json};

use crate::support::{Masthead, staff};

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
        "\"@halogenhq/core\":",
        "\"@halogenhq/core/registry\":\"http://localhost/vendor/halogen-react/runtime/halogen-core-registry.js?id=",
        "\"@inertiajs/core\":",
        "\"react\":",
        "\"react/jsx-runtime\":",
        "\"react-dom\":",
        "\"@inertiajs/react\":",
        "\"@halogenhq/react\":",
    ] {
        assert!(html.contains(specifier), "the import map maps {specifier}: {html}");
    }
    assert!(html.contains(r#"<link rel="modulepreload" href="/build/halogen-extensions.js?id="#));
    Ok(())
}

/// The day it is in Hanoi, the newsroom's zone, whose days the calendar shows.
fn today() -> laravel::Result<civil::Date> {
    Ok(laravel::now().in_tz("Asia/Ho_Chi_Minh")?.date())
}

/// The events of the month's grid, day by day.
fn events(page: &AssertableHalogenPage) -> Vec<Value> {
    page.prop("props.weeks")
        .and_then(Value::as_array)
        .expect("the month's weeks")
        .iter()
        .flat_map(|week| week.as_array().expect("a week's days").clone())
        .flat_map(|day| day["events"].as_array().expect("a day's events").clone())
        .collect()
}

#[laravel::test]
async fn the_calendar_shows_the_months_posts_and_meetups_on_their_days(app: Application) -> laravel::Result<()> {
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
    let month = today()?.format("%Y-%m");
    page.component("Calendar")
        .equals("title", "Calendar")
        .equals("props.month", month.as_str());
    let weeks = page
        .prop("props.weeks")
        .and_then(Value::as_array)
        .expect("the month's weeks");
    assert!((4..=6).contains(&weeks.len()), "a month spans four to six weeks");
    let days: Vec<&Value> = weeks
        .iter()
        .flat_map(|week| week.as_array().expect("a week's days"))
        .collect();
    assert_eq!(days.len(), weeks.len() * 7, "each week has seven days");
    let first: civil::Date = days[0]["date"].as_str().expect("a day's date").parse()?;
    assert_eq!(first.weekday(), Weekday::Monday, "the weeks start on Monday");
    for day in &days {
        let date = day["date"].as_str().expect("a day's date");
        assert_eq!(
            day["inMonth"],
            date.starts_with(&month),
            "{date} is in the month or not"
        );
    }

    let today = today()?.to_string();
    let day = days.iter().find(|day| day["date"] == today).expect("today's cell");
    let shown: Vec<_> = day["events"]
        .as_array()
        .expect("today's events")
        .iter()
        .map(|event| (event["kind"].clone(), event["title"].clone()))
        .collect();
    assert_eq!(
        shown,
        [
            (json!("post"), json!("Rust 1.92 lands")),
            (json!("meetup"), json!("Rust Hanoi"))
        ]
    );
    assert_eq!(events(&page).len(), 2, "no other day has an event");
    Ok(())
}

#[laravel::test]
async fn the_calendar_shows_each_event_on_its_day_in_the_readers_zone(app: Application) -> laravel::Result<()> {
    app.travel_to("2026-03-10T12:00:00Z".parse::<Timestamp>()?);
    let hanoi = staff(Role::Editor).await?;
    let berlin = create!(User::factory().editor() { timezone: Some("Europe/Berlin") }).await?;
    // 20:00 UTC on 4 March: 03:00 on 5 March in Hanoi, 21:00 on 4 March in Berlin.
    let starts_at: Timestamp = "2026-03-04T20:00:00Z".parse()?;
    create!(Meetup::factory() { title: "Rust Hanoi", starts_at: starts_at }).await?;

    for (user, shown) in [(&hanoi, "2026-03-05"), (&berlin, "2026-03-04")] {
        let page = app.get("/admin/calendar").acting_as(user).await.assert_halogen();
        page.equals("props.month", "2026-03");
        let days: Vec<String> = page
            .prop("props.weeks")
            .and_then(Value::as_array)
            .expect("the month's weeks")
            .iter()
            .flat_map(|week| week.as_array().expect("a week's days").clone())
            .filter(|day| !day["events"].as_array().expect("a day's events").is_empty())
            .filter_map(|day| day["date"].as_str().map(str::to_owned))
            .collect();
        assert_eq!(days, [shown], "{:?}", user.timezone);
    }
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
        let mut posts: Vec<String> = events(&page)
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
async fn each_event_links_to_the_page_its_reader_may_open(app: Application) -> laravel::Result<()> {
    let masthead = Masthead::hire().await?;
    let now = Timestamp::now();
    let post = create!(Post::factory().published() {
        user: &masthead.contributor,
        title: "A freelancer's piece",
        published_at: now,
    })
    .await?;
    let meetup = create!(Meetup::factory() { title: "Rust Hanoi", starts_at: now }).await?;
    let view = format!("http://localhost/admin/posts/{}", post.id);
    let edit = format!("{view}/edit");
    let organise = format!("http://localhost/admin/meetups/{}/edit", meetup.id);

    // Contributors open no View page, but edit their own post; only the community team organises meetups.
    for (user, post_url, meetup_url) in [
        (&masthead.editor, json!(view), json!(organise)),
        (&masthead.moderator, json!(view), json!(organise)),
        (&masthead.contributor, json!(edit), Value::Null),
        (&masthead.viewer, json!(view), Value::Null),
    ] {
        let page = app.get("/admin/calendar").acting_as(user).await.assert_halogen();
        let urls: Vec<_> = events(&page)
            .iter()
            .map(|event| (event["title"].clone(), event["url"].clone()))
            .collect();
        assert_eq!(
            urls,
            [
                (json!("A freelancer's piece"), post_url),
                (json!("Rust Hanoi"), meetup_url)
            ],
            "{:?}",
            user.role
        );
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
