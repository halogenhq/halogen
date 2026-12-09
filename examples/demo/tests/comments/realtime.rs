//! The moderation queue in realtime: with Reverb, the Comments badge and the dashboard's count of
//! pending comments and queue table reload as comments change, on the comments' channel, in place
//! of the queue's polling. Without Reverb, the queue's table polls.

use app::models::Role;
use halogen::testing::prelude::*;
use laravel::Application;
use laravel::testing::prelude::*;

use crate::support::ActingAsStaff;
use crate::support::staff;

/// The application as it runs with Reverb.
fn with_reverb() -> Application {
    app::testing::configure()
        .with_envs([
            ("BROADCAST_CONNECTION", "reverb"),
            ("REVERB_APP_ID", "forge"),
            ("REVERB_APP_KEY", "forge-key"),
            ("REVERB_APP_SECRET", "forge-secret"),
            ("REVERB_HOST", "ws.theforge.test"),
            ("REVERB_PORT", "443"),
            ("REVERB_SCHEME", "https"),
        ])
        .create()
}

/// Assert that the prop `prop` of `page` reloads on the comments' channel.
fn assert_follows_comments(page: &AssertableHalogenPage, prop: &str) {
    let live = &page.page().metadata.live_props;
    let state = live.get(prop).unwrap_or_else(|| panic!("`{prop}` is live: {live:?}"));
    assert!(
        state
            .listeners
            .iter()
            .any(|listener| listener.channel.name == "halogen.admin.forge.comments"
                && listener.events == ["RecordsChanged"]),
        "{prop}: {state:?}"
    );
}

#[laravel::test(app = with_reverb)]
async fn the_badge_and_the_dashboards_pending_comments_follow_the_queue(app: Application) -> laravel::Result<()> {
    let admin = staff(Role::Admin).await?;

    let page = app.get("/admin/forge").acting_as_staff(&admin).await.assert_halogen();
    assert_follows_comments(&page, "navigationBadges");
    assert_follows_comments(&page, "widget:audience-overview");
    assert_follows_comments(&page, "widget:pending-comments");
    // A live widget reloads on its channel rather than on a timer.
    page.missing("dashboard.widgets.4.pollingInterval");
    Ok(())
}

#[laravel::test]
async fn without_reverb_the_queue_on_the_dashboard_polls(app: Application) -> laravel::Result<()> {
    let admin = staff(Role::Admin).await?;

    let page = app.get("/admin/forge").acting_as_staff(&admin).await.assert_halogen();
    page.equals("dashboard.widgets.4.pollingInterval", 30_000);
    assert!(page.page().metadata.live_props.is_empty());
    Ok(())
}
