//! The sidebar: the magazine's four desks with their sorted items, the panel's own item, the
//! resources left out of it, and the items each role may see (T23.1).

use app::admin::resources::TagResource;
use app::models::Role;
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

use crate::support::Masthead;

/// Each group's label and its items' labels.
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
async fn resources_appear_in_their_desks_by_sort(app: Application) -> laravel::Result<()> {
    let masthead = Masthead::hire().await?;
    let dashboard = app.get("/admin").acting_as(&masthead.admin).await;
    let page = dashboard.assert_halogen();

    assert_eq!(
        sidebar(&page),
        json!([
            ["Newsroom", ["Posts", "Comments", "Categories", "Calendar"]],
            ["Events", ["Meetups", "Venues"]],
            ["Audience", ["Subscribers", "Issues"]],
            [
                "Administration",
                [
                    "Staff",
                    "Redirects",
                    "Settings",
                    "Check a link",
                    "Analytics",
                    "Search Console"
                ]
            ],
        ])
    );
    page.equals("panel.navigation.0.icon", "newspaper")
        .equals("panel.navigation.0.collapsible", true)
        .equals("panel.navigation.1.collapsible", true)
        .equals("panel.navigation.2.collapsible", true)
        .equals("panel.navigation.3.collapsible", true)
        .equals("panel.navigation.0.items.0.sort", 1)
        .equals("panel.navigation.3.items.4.url", "https://analytics.theforge.example")
        .equals("panel.navigation.3.items.4.icon", "chart-line");
    Ok(())
}

#[laravel::test]
async fn each_role_sees_the_items_it_may_open(app: Application) -> laravel::Result<()> {
    let masthead = Masthead::hire().await?;
    let expected = [
        (
            Role::Author,
            json!([
                ["Newsroom", ["Posts", "Comments", "Categories", "Calendar"]],
                ["Events", ["Meetups", "Venues"]],
                ["Audience", ["Issues"]],
                ["Administration", ["Staff"]],
            ]),
        ),
        (
            Role::Contributor,
            json!([
                ["Newsroom", ["Posts", "Comments", "Calendar"]],
                ["Events", ["Meetups", "Venues"]],
                ["Audience", ["Issues"]],
                ["Administration", ["Staff"]],
            ]),
        ),
        (
            Role::Moderator,
            json!([
                ["Newsroom", ["Posts", "Comments", "Categories", "Calendar"]],
                ["Events", ["Meetups", "Venues"]],
                ["Audience", ["Subscribers", "Issues"]],
            ]),
        ),
    ];
    let mut seen = Vec::new();
    for (role, member) in masthead.members() {
        if expected.iter().any(|(expected_role, _)| *expected_role == role) {
            let dashboard = app.get("/admin").acting_as(member).await;
            seen.push((role, sidebar(&dashboard.assert_halogen())));
        }
    }
    assert_eq!(seen, expected);
    Ok(())
}

#[laravel::test]
async fn a_resource_without_navigation_is_still_reachable(app: Application) -> laravel::Result<()> {
    let masthead = Masthead::hire().await?;
    app.halogen()
        .index::<TagResource>()
        .acting_as(&masthead.editor)
        .await
        .assert_halogen()
        .component("Halogen/Resources/Index")
        .resource("tags");
    Ok(())
}
