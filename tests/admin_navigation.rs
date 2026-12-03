//! The sidebar: groups, sorted items, the panel's own items, resources left out of it, and badges that
//! load after the page (T23.1).

use app::admin::resources::TagResource;
use app::models::{Post, User};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

/// Each group's label and its items' labels, the group without a label first.
fn sidebar(page: &AssertableHalogenPage) -> Value {
    let groups = page.prop("panel.navigation").expect("the panel shares its navigation");
    let groups = groups.as_array().expect("the navigation is a list of groups");
    groups
        .iter()
        .map(|group| {
            let items: Vec<&Value> = group["items"]
                .as_array()
                .unwrap()
                .iter()
                .map(|item| &item["label"])
                .collect();
            json!([group.get("label"), items])
        })
        .collect()
}

#[laravel::test]
async fn resources_appear_in_their_groups_by_sort(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let dashboard = app.get("/admin").acting_as(&admin).await;
    let page = dashboard.assert_halogen();

    assert_eq!(
        sidebar(&page),
        json!([
            [null, ["Users"]],
            ["Content", ["Posts", "Categories", "Comments", "Reports"]],
            ["Community", ["Announcements", "Meetups", "Website"]],
            ["Account", ["Profile"]],
        ])
    );
    page.equals("panel.navigation.1.icon", "pen-line")
        .missing("panel.navigation.1.collapsible")
        .equals("panel.navigation.2.collapsible", true)
        .equals("panel.navigation.1.items.0.sort", 1)
        .equals("panel.navigation.2.items.2.url", "/")
        .equals("panel.navigation.2.items.2.activePattern", "/")
        .equals("panel.navigation.2.items.2.icon", "globe");
    Ok(())
}

#[laravel::test]
async fn a_resource_without_navigation_is_still_reachable(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    app.halogen()
        .index::<TagResource>()
        .acting_as(&admin)
        .await
        .assert_halogen()
        .component("Halogen/Resources/Index")
        .resource("tags");
    Ok(())
}

#[laravel::test]
async fn an_item_shows_only_to_the_users_its_ability_allows(app: Application) -> laravel::Result<()> {
    let ann = create!(User::factory() { email: "ann@author.test" }).await?;
    let dashboard = app.get("/admin").acting_as(&ann).await;
    let sidebar = sidebar(&dashboard.assert_halogen());
    assert!(!sidebar.to_string().contains("Website"), "{sidebar}");
    Ok(())
}

#[laravel::test]
async fn badges_load_after_the_page_and_count_what_the_user_may_see(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let ann = create!(User::factory() { email: "ann@author.test" }).await?;
    create!(Post::factory() { user: &admin }).await?;
    create!(Post::factory() { user: &ann }).await?;
    create!(Post::factory().published() { user: &ann }).await?;

    for (user, drafts) in [(&admin, "2"), (&ann, "1")] {
        let dashboard = app.get("/admin").acting_as(user).await;
        let page = dashboard.assert_halogen();
        page.missing("navigationBadges")
            .equals("panel.hasNavigationBadges", true)
            .reload_only(&["navigationBadges"])
            .await
            .equals(
                "navigationBadges",
                json!({ "/admin/posts": { "label": drafts, "color": "warning" } }),
            );
    }

    // Without a draft, the posts have no badge.
    let bob = create!(User::factory() { email: "bob@author.test" }).await?;
    let dashboard = app.get("/admin").acting_as(&bob).await;
    dashboard
        .assert_halogen()
        .reload_only(&["navigationBadges"])
        .await
        .equals("navigationBadges", json!({}));
    Ok(())
}
