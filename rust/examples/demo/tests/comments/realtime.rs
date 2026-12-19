//! The moderation queue in realtime: with Reverb, the queue and the dashboard's count of pending comments and
//! queue table reload as comments change, on the comments' channel, which the panel's moderation feeds, and on
//! the title's channel of the website's comments, which the website feeds. The Comments badge reloads with the
//! sidebar's others on the title's navigation channel, and on the website's. Without Reverb, the dashboard's
//! queue table and the queue poll.

use std::collections::BTreeMap;

use app::admin::actions::Approve;
use app::admin::resources::CommentResource;
use app::models::{Role, User};
use halogen::PanelColumn;
use halogen::testing::AssertableHalogenPage;
use halogen::testing::prelude::*;
use laravel::Application;
use laravel::broadcast;
use laravel::foundation::Providers;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

use crate::support::{draft, forge, pending_comment, staff};

const REVERB: [(&str, &str); 7] = [
    ("BROADCAST_CONNECTION", "reverb"),
    ("REVERB_APP_ID", "forge"),
    ("REVERB_APP_KEY", "forge-key"),
    ("REVERB_APP_SECRET", "forge-secret"),
    ("REVERB_HOST", "ws.theforge.test"),
    ("REVERB_PORT", "443"),
    ("REVERB_SCHEME", "https"),
];

/// The application as it runs with Reverb.
fn with_reverb() -> Application {
    app::testing::configure().with_envs(REVERB).create()
}

/// The same, with a plugin's column on each resource.
fn with_reverb_and_a_plugins_column() -> Application {
    app::testing::configure()
        .with_envs(REVERB)
        .with_providers(|providers| {
            *providers = Providers::default();
            providers.add(app::admin::panel().resources_with(|_, additions| {
                additions.add_column(PanelColumn::new("audits", audits).label("Audits"))
            }));
            providers.add(app::write::panel());
        })
        .create()
}

async fn audits(_slug: &str, keys: &[String], _user: Option<&User>) -> laravel::Result<BTreeMap<String, Value>> {
    Ok(keys.iter().map(|key| (key.clone(), json!(0))).collect())
}

/// Assert that the prop `prop` of `page` reloads on the channel `channel` for the event `event`.
fn assert_follows(page: &AssertableHalogenPage, prop: &str, channel: &str, event: &str) {
    let live = &page.page().metadata.live_props;
    let state = live.get(prop).unwrap_or_else(|| panic!("`{prop}` is live: {live:?}"));
    assert!(
        state
            .listeners
            .iter()
            .any(|listener| listener.channel.name == channel && listener.events == [event]),
        "{prop} on {channel}: {state:?}"
    );
}

/// Assert that the prop `prop` of `page` reloads as the panel moderates comments and as the website saves one.
fn assert_follows_comments(page: &AssertableHalogenPage, prop: &str) {
    assert_follows(page, prop, "halogen.admin.forge.comments", "RecordsChanged");
    assert_follows(page, prop, "comments.forge", "CommentPosted");
}

#[laravel::test(app = with_reverb)]
async fn the_badge_and_the_dashboards_pending_comments_follow_the_queue(app: Application) -> laravel::Result<()> {
    let admin = staff(Role::Admin).await?;

    let page = app
        .get("/admin/forge")
        .acting_as_past_challenge(&admin)
        .await
        .assert_halogen();
    assert_follows(
        &page,
        "navigationBadges",
        "halogen-navigation.admin.forge",
        "halogen.navigation-badges",
    );
    assert_follows(&page, "navigationBadges", "comments.forge", "CommentPosted");
    let badges = &page.page().metadata.live_props["navigationBadges"];
    assert!(
        badges
            .listeners
            .iter()
            .all(|listener| !listener.channel.name.starts_with("halogen.")),
        "no badge opens its resource's channel: {badges:?}"
    );
    assert_follows_comments(&page, "widget:audience-overview");
    assert_follows_comments(&page, "widget:pending-comments");
    // A live widget reloads on its channel rather than on a timer.
    page.missing("dashboard.widgets.4.pollingInterval");
    Ok(())
}

#[laravel::test]
async fn a_moderation_tells_the_titles_navigation_and_names_nothing(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let comment = pending_comment(&draft(&staff(Role::Author).await?, "Hello").await?).await?;
    let broadcasts = broadcast::fake();

    app.halogen()
        .tenant(&forge)
        .call_action::<CommentResource, Approve>(comment.id, ())
        .acting_as_past_challenge(&moderator)
        .from("/admin/forge/comments")
        .await
        .assert_redirect();

    let told = broadcasts.broadcast_named("halogen.navigation-badges");
    assert!(!told.is_empty(), "the Comments badge counts the queue");
    for sent in &told {
        assert_eq!(
            sent.payload,
            json!({}),
            "every badge counts again under its viewer's checks"
        );
        assert_eq!(sent.channels, ["private-halogen-navigation.admin.forge"]);
    }
    Ok(())
}

#[laravel::test(app = with_reverb)]
async fn the_queue_counts_a_readers_comment_as_the_website_saves_it(app: Application) -> laravel::Result<()> {
    let moderator = staff(Role::Moderator).await?;

    // The queue scrolls infinitely, so its tabs' and Pending's counts are live, and the event tells it to
    // reload its rows.
    let page = app
        .get("/admin/forge/comments")
        .acting_as_past_challenge(&moderator)
        .await
        .assert_halogen();
    assert_follows_comments(&page, "tabCounts");
    assert_follows_comments(&page, "actionBadges");
    // A live list reloads on its channels rather than on a timer, as a live widget does.
    page.missing("resource.table.pollingInterval")
        .missing("resource.table.pollingToggle");
    Ok(())
}

#[laravel::test(app = with_reverb_and_a_plugins_column)]
async fn the_queue_still_follows_the_website_once_a_plugin_adds_a_column(app: Application) -> laravel::Result<()> {
    let moderator = staff(Role::Moderator).await?;

    let page = app
        .get("/admin/forge/comments")
        .acting_as_past_challenge(&moderator)
        .await
        .assert_halogen();
    assert_follows_comments(&page, "tabCounts");
    Ok(())
}

#[laravel::test(app = with_reverb)]
async fn the_websites_comments_channel_answers_the_titles_staff_alone(app: Application) -> laravel::Result<()> {
    let viewer = staff(Role::Viewer).await?;
    let subscribe = |endpoint: &str, channel: &str| {
        app.post(endpoint)
            .json(json!({ "socket_id": "1234.5678", "channel_name": channel }))
            .acting_as_past_challenge(&viewer)
    };

    // Everyone on The Forge's staff reads its queue, at The Forge's endpoint alone.
    subscribe("/admin/forge/broadcasting/auth", "private-comments.forge")
        .await
        .assert_ok();
    subscribe("/admin/broadcasting/auth", "private-comments.forge")
        .await
        .assert_forbidden();
    subscribe("/admin/forge/broadcasting/auth", "private-comments.anvil")
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test]
async fn without_reverb_the_queue_on_the_dashboard_polls(app: Application) -> laravel::Result<()> {
    let admin = staff(Role::Admin).await?;

    let page = app
        .get("/admin/forge")
        .acting_as_past_challenge(&admin)
        .await
        .assert_halogen();
    page.equals("dashboard.widgets.4.pollingInterval", 30_000);
    assert!(page.page().metadata.live_props.is_empty());

    let moderator = staff(Role::Moderator).await?;
    app.get("/admin/forge/comments")
        .acting_as_past_challenge(&moderator)
        .await
        .assert_halogen()
        .equals("resource.table.pollingInterval", 30_000)
        .equals("resource.table.pollingToggle", true);
    Ok(())
}
