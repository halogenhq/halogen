//! The panel's realtime (D28): with Reverb, every page tells the browser how to reach it and its
//! Content Security Policy lets the page connect, a list's records refresh on their resource's
//! channel, the bell's count on the user's own, the sidebar's badges on the title's navigation
//! channel, and the panel authorizes those private channels behind its own middleware, by the
//! resource's policy, to the user alone and to the title's staff. Without Reverb, as in the other
//! tests, the page connects to nothing and a list polls.

use app::models::{Role, User};
use halogen::testing::prelude::*;
use laravel::Application;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

use crate::support::{forge, staff};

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

/// The answer of The Forge's endpoint, under the panel, to `user`'s subscription to the private
/// channel `channel`.
async fn subscribe(app: &Application, user: &User, channel: &str) -> TestResponse {
    app.post("/admin/forge/broadcasting/auth")
        .json(json!({ "socket_id": "1234.5678", "channel_name": format!("private-{channel}") }))
        .acting_as_past_challenge(user)
        .await
}

#[laravel::test(app = with_reverb)]
async fn the_page_reaches_reverb_and_its_policy_lets_it_connect(app: Application) -> laravel::Result<()> {
    let editor = staff(Role::Editor).await?;
    let posts = app.get("/admin/forge/posts").acting_as_past_challenge(&editor).await;
    let policy = posts.header("content-security-policy").unwrap_or_default().to_owned();
    assert!(policy.contains("wss://ws.theforge.test:443"), "{policy}");
    let page = posts.assert_halogen();
    page.equals(
        "panel.broadcasting",
        json!({
            "key": "forge-key",
            "wsHost": "ws.theforge.test",
            "wsPort": 443,
            "forceTls": true,
            "authEndpoint": "/admin/forge/broadcasting/auth",
        }),
    )
    .equals("resource.table.live", json!({}));
    let live = &page.page().metadata.live_props;
    for prop in [
        "records",
        "can",
        "recordActions",
        "bulkActions",
        "recordVersions",
        "groups",
    ] {
        let state = live.get(prop).unwrap_or_else(|| panic!("`{prop}` is live: {live:?}"));
        assert_eq!(state.listeners[0].channel.name, "halogen.admin.forge.posts", "{prop}");
        assert_eq!(state.listeners[0].events, ["RecordsChanged"], "{prop}");
        assert_eq!(state.throttle, Some(2000), "{prop}");
    }
    let count = live
        .get("unreadDatabaseNotificationsCount")
        .expect("the bell's count is live");
    assert_eq!(count.listeners[0].channel.name, format!("halogen-user.{}", editor.id));
    Ok(())
}

#[laravel::test]
async fn without_reverb_the_page_connects_to_nothing_and_lists_poll(app: Application) -> laravel::Result<()> {
    let editor = staff(Role::Editor).await?;
    let page = app
        .get("/admin/forge/posts")
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen();
    page.missing("panel.broadcasting")
        .equals("resource.table.live", json!({}));
    assert!(
        page.page().metadata.live_props.is_empty(),
        "{:?}",
        page.page().metadata.live_props
    );
    Ok(())
}

#[laravel::test(app = with_reverb)]
async fn a_resources_channel_follows_its_policy(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let channel = |resource: &str| format!("halogen.admin.{}.{resource}", forge.slug);
    let response = subscribe(&app, &editor, &channel("posts")).await;
    response.assert_ok();
    let grant: Value = response.json();
    assert!(
        grant["auth"]
            .as_str()
            .is_some_and(|auth| auth.starts_with("forge-key:")),
        "{grant}"
    );

    // A plugin's resource follows its own policy: the Redirects plugin's lets editors read the links.
    let author = staff(Role::Author).await?;
    subscribe(&app, &author, &channel("website;redirects"))
        .await
        .assert_forbidden();
    subscribe(&app, &editor, &channel("website;redirects"))
        .await
        .assert_ok();
    subscribe(&app, &editor, &channel("redirects")).await.assert_forbidden();
    subscribe(&app, &editor, &channel("unknown")).await.assert_forbidden();
    Ok(())
}

#[laravel::test(app = with_reverb)]
async fn a_users_channel_is_their_own(app: Application) -> laravel::Result<()> {
    let editor = staff(Role::Editor).await?;
    let author = staff(Role::Author).await?;
    subscribe(&app, &author, &format!("halogen-user.{}", author.id))
        .await
        .assert_ok();
    subscribe(&app, &author, &format!("halogen-user.{}", editor.id))
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test(app = with_reverb)]
async fn the_navigation_channel_is_the_titles_staffs(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let author = staff(Role::Author).await?;
    let channel = format!("halogen-navigation.admin.{}", forge.slug);
    subscribe(&app, &author, &channel).await.assert_ok();
    subscribe(&app, &author, "halogen-navigation.admin.anvil")
        .await
        .assert_forbidden();
    app.post("/admin/broadcasting/auth")
        .json(json!({ "socket_id": "1234.5678", "channel_name": format!("private-{channel}") }))
        .acting_as_past_challenge(&author)
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test(app = with_reverb)]
async fn a_guest_subscribes_to_nothing(app: Application) {
    let response = app
        .post("/admin/broadcasting/auth")
        .json(json!({ "socket_id": "1234.5678", "channel_name": "private-halogen.admin.posts" }))
        .await;
    assert!(response.status() != 200, "{}", response.status());
}
