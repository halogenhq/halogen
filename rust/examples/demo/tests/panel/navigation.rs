//! The sidebar: the magazine's four desks with their sorted items, the panel's own items, the Activity
//! page's item under Administration (T53.5), Categories under Posts (T50.7), the archive of posts
//! beside them (T50.6), the Website cluster's one item (T50.3), the resources left out of it, the
//! items each role may see (T23.1), the Calendar's badge and the sidebar's collapsed state (T23.6);
//! and beside it the resources that the command palette offers Create for on every page (T42.10).

use app::admin::resources::TagResource;
use app::models::Role;
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

use crate::support::Masthead;
use crate::support::{ActingAsStaff, forge};

/// Each group's label and its items' labels, with a parent's children after its label.
fn sidebar(page: &AssertableHalogenPage) -> Value {
    let groups = page.prop("panel.navigation").expect("the panel shares its navigation");
    let groups = groups.as_array().expect("the navigation is a list of groups");
    groups
        .iter()
        .map(|group| {
            let items: Vec<Value> = group["items"].as_array().unwrap().iter().map(label).collect();
            json!([group.get("label"), items])
        })
        .collect()
}

fn label(item: &Value) -> Value {
    match item.get("children").and_then(Value::as_array) {
        Some(children) => json!([item["label"], children.iter().map(label).collect::<Vec<_>>()]),
        None => item["label"].clone(),
    }
}

#[laravel::test]
async fn resources_appear_in_their_desks_by_sort(app: Application) -> laravel::Result<()> {
    let masthead = Masthead::hire().await?;
    let dashboard = app.get("/admin/forge").acting_as_staff(&masthead.admin).await;
    let page = dashboard.assert_halogen();

    // The Redirects plugin's resource leads the sidebar, since a plugin can't take the magazine's group,
    // and admins and the board review the day's changes from the Administration desk.
    assert_eq!(
        sidebar(&page),
        json!([
            [null, ["Redirects"]],
            [
                "Newsroom",
                [
                    ["Posts", ["Categories"]],
                    "Archived posts",
                    "New post",
                    "Comments",
                    "Media"
                ]
            ],
            ["Events", ["Meetups", "Venues", "Calendar"]],
            ["Audience", ["Overview", "Subscribers", "Issues"]],
            [
                "Administration",
                [
                    "Staff",
                    "Website",
                    "Check a link",
                    "Analytics",
                    "Activity",
                    "Search Console"
                ]
            ],
        ])
    );
    page.equals("panel.navigation.1.icon", "newspaper")
        .equals("panel.navigation.1.collapsible", true)
        .equals("panel.navigation.2.collapsible", true)
        .equals("panel.navigation.3.collapsible", true)
        .missing("panel.navigation.3.collapsed")
        .equals("panel.navigation.4.collapsible", true)
        .equals("panel.navigation.4.collapsed", true)
        .equals("panel.navigation.1.items.0.sort", 1)
        .equals("panel.navigation.1.items.0.children.0.url", "/admin/forge/categories")
        .equals("panel.navigation.1.items.0.children.0.icon", "folder")
        .equals("panel.navigation.1.items.1.url", "/admin/forge/archived-posts")
        .equals(
            "panel.navigation.1.items.2.url",
            "http://localhost/admin/forge/posts/create",
        )
        .missing("panel.navigation.1.items.2.shouldOpenUrlInNewTab")
        .equals("panel.navigation.4.items.1.url", "/admin/forge/website")
        .equals("panel.navigation.4.items.1.icon", "globe")
        .equals("panel.navigation.4.items.3.url", "https://analytics.theforge.example")
        .equals("panel.navigation.4.items.3.icon", "chart-line")
        .equals("panel.navigation.4.items.3.shouldOpenUrlInNewTab", true)
        .equals(
            "panel.navigation.4.items.4.url",
            "http://localhost/admin/forge/activity",
        )
        .equals("panel.navigation.4.items.4.icon", "activity");
    Ok(())
}

#[laravel::test]
async fn each_role_sees_the_items_it_may_open(app: Application) -> laravel::Result<()> {
    let masthead = Masthead::hire().await?;
    let expected = [
        (
            Role::Author,
            json!([
                [
                    "Newsroom",
                    [["Posts", ["Categories"]], "Archived posts", "New post", "Comments"]
                ],
                ["Events", ["Meetups", "Venues", "Calendar"]],
                ["Audience", ["Issues"]],
                ["Administration", ["Staff", "Website"]],
            ]),
        ),
        (
            Role::Contributor,
            json!([
                ["Newsroom", ["Posts", "Archived posts", "New post", "Comments"]],
                ["Events", ["Meetups", "Venues", "Calendar"]],
                ["Audience", ["Issues"]],
                ["Administration", ["Staff"]],
            ]),
        ),
        (
            Role::Moderator,
            json!([
                ["Newsroom", [["Posts", ["Categories"]], "Archived posts", "Comments"]],
                ["Events", ["Meetups", "Venues", "Calendar"]],
                ["Audience", ["Overview", "Subscribers", "Issues"]],
            ]),
        ),
    ];
    let mut seen = Vec::new();
    for (role, member) in masthead.members() {
        if expected.iter().any(|(expected_role, _)| *expected_role == role) {
            let dashboard = app.get("/admin/forge").acting_as_staff(member).await;
            seen.push((role, sidebar(&dashboard.assert_halogen())));
        }
    }
    assert_eq!(seen, expected);
    Ok(())
}

#[laravel::test]
async fn a_resource_without_navigation_is_still_reachable(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let masthead = Masthead::hire().await?;
    app.halogen()
        .tenant(&forge)
        .index::<TagResource>()
        .acting_as_staff(&masthead.editor)
        .await
        .assert_halogen()
        .component("Halogen/Resources/Index")
        .resource::<TagResource>();
    Ok(())
}

#[laravel::test]
async fn the_sidebar_stays_collapsed_as_its_cookie_says(app: Application) -> laravel::Result<()> {
    let masthead = Masthead::hire().await?;
    // The browser writes the cookie in plain text, which the panel reads as it is.
    app.get("/admin/forge")
        .acting_as_staff(&masthead.editor)
        .cookie("sidebar_state", "false")
        .await
        .assert_halogen()
        .equals("panel.sidebar", json!({ "isCollapsed": true }));
    for open in [Some("true"), None] {
        let request = app.get("/admin/forge").acting_as_staff(&masthead.editor);
        let request = match open {
            Some(open) => request.cookie("sidebar_state", open),
            None => request,
        };
        request.await.assert_halogen().equals("panel.sidebar", json!({}));
    }
    Ok(())
}

#[laravel::test]
async fn the_first_paint_shows_categories_under_posts(app: Application) -> laravel::Result<()> {
    let masthead = Masthead::hire().await?;
    let html = app
        .get("/admin/forge")
        .acting_as_staff(&masthead.editor)
        .await
        .assert_ok()
        .text();
    assert!(html.contains(r#"<div class="item">Posts</div><div class="item child">Categories</div>"#));
    Ok(())
}

#[laravel::test]
async fn the_palette_offers_create_for_what_each_role_may_create(app: Application) -> laravel::Result<()> {
    let masthead = Masthead::hire().await?;
    let creatable = |page: &AssertableHalogenPage| -> Vec<(String, String)> {
        let resources = page
            .prop("panel.creatableResources")
            .expect("the panel shares what the user may create");
        let text = |value: &Value| value.as_str().expect("a string").to_owned();
        resources
            .as_array()
            .expect("a list of resources")
            .iter()
            .map(|resource| (text(&resource["modelLabel"]), text(&resource["url"])))
            .collect()
    };
    let create = |label: &str, url: &str| (label.to_owned(), url.to_owned());

    // An editor on the comments queue starts a post from there.
    let queue = app.get("/admin/forge/comments").acting_as_staff(&masthead.editor).await;
    let editor = creatable(&queue.assert_halogen());
    assert!(editor.contains(&create("post", "/admin/forge/posts/create")));
    // Categories are simple: Create opens the list's modal.
    assert!(editor.contains(&create("category", "/admin/forge/categories?create=1")));
    // The archive creates no posts, the media library takes uploads rather than a form, and a slot of
    // a programme is added under its meetup.
    assert_eq!(editor.iter().filter(|(label, _)| label == "post").count(), 1);
    assert!(
        !editor
            .iter()
            .any(|(label, _)| label == "image" || label == "agenda item")
    );

    let queue = app
        .get("/admin/forge/comments")
        .acting_as_staff(&masthead.moderator)
        .await;
    let moderator = creatable(&queue.assert_halogen());
    assert!(moderator.contains(&create("comment", "/admin/forge/comments/create")));
    assert!(
        !moderator
            .iter()
            .any(|(label, _)| label == "post" || label == "category")
    );
    Ok(())
}
