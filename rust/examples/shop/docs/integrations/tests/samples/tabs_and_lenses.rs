//! The migrations of docs/prologue/upgrade/0-8.md.

use app::models::{Screen, User};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::Value;

#[path = "../../../../database/migrations/2026_12_26_090000_name_tabs_and_lenses_apart.rs"]
mod migration;
#[path = "name_tabs_and_lenses_together.rs"]
mod undo;

#[laravel::test(app = app::testing::create)]
async fn a_screen_saved_in_0_7_opens_with_its_tab(
    app: Application,
) -> laravel::Result<()> {
    let owner = User::factory().staff().create().await?;
    let before = json!({ "title": "Today", "parts": [
        { "type": "table", "resource": "orders", "read": "pending" },
        { "type": "stats", "stats": [{
            "label": "To restock",
            "resource": "products",
            "read": "low-stock",
            "aggregate": "count",
        }] },
    ] });
    let saved = create!(Screen {
        user_id: owner.id,
        panel: "/admin".to_owned(),
        title: "Today".to_owned(),
        screen: before.clone(),
        shared: false,
        pinned: false,
    })
    .await?;

    laravel::db::transaction(async |tx| migration::migrate(tx).await).await?;

    let page = app
        .get(format!("/admin/screens/{}", saved.id))
        .acting_as(&owner)
        .await
        .assert_halogen();
    let list = page.prop("view.parts.0.listUrl").and_then(Value::as_str);
    assert!(
        list.is_some_and(|url| url.ends_with("/admin/orders?tab=pending")),
        "{list:?}"
    );
    let screen = Screen::find_or_fail(saved.id).await?;
    assert_eq!(screen.screen["parts"][1]["stats"][0]["lens"], "low-stock");

    laravel::db::transaction(async |tx| undo::migrate(tx).await).await?;
    assert_eq!(*Screen::find_or_fail(saved.id).await?.screen, before);
    Ok(())
}
