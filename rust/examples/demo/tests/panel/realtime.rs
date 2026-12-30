//! The panel's realtime (D28): with Reverb, every page tells the browser how to reach it and its
//! Content Security Policy lets the page connect. Without Reverb, as in the other tests, the page
//! connects to nothing and a list polls.

use app::models::Role;
use halogen::testing::prelude::*;
use laravel::Application;
use laravel::testing::prelude::*;
use serde_json::json;

use crate::support::{staff, with_reverb};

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
