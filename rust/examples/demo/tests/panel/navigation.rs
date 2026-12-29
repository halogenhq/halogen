//! The sidebar: the magazine's four desks with their sorted items, the panel's own items, the Activity
//! page's item under Administration (T53.5), Categories under Posts (T50.7), the archive of posts
//! beside them (T50.6), the Website cluster's one item (T50.3), the resources left out of it, the
//! items each role may see (T23.1), the meetups' badge and the sidebar's collapsed state (T23.6);
//! beside it the resources that the command palette offers Create for on every page (T42.10); the saved
//! screens, in the assistant's group after the desks for every member whom it admits (T56.8); and the Website
//! cluster's sub-navigation and path, which lead each role to the members it may open: the
//! publication's settings, and the Redirects plugin's resource and Check a link page, which the panel
//! files there with the plugin's configuration (T65.25).

use std::io;

use app::admin::pages::SettingsPage;
use app::models::{Role, User};
use halogen::testing::AssertableHalogenPage;
use halogen::testing::prelude::*;
use halogen::{Badge, NavigationItem};
use laravel::foundation::Providers;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

use crate::support::{Masthead, forge};

const WEBSITE: &str = "/admin/forge/website";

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
    let dashboard = app.get("/admin/forge").acting_as_past_challenge(&masthead.admin).await;
    let page = dashboard.assert_halogen();

    // The Website cluster groups Redirects and Check a link under one sidebar item, and the Operations cluster the
    // queue's pages. The saved screens follow the desks, in the assistant's group.
    assert_eq!(
        sidebar(&page),
        json!([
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
            ["Events", ["Meetups", "Venues", "Topics", "Photos"]],
            ["Audience", ["Overview", "Subscribers", "Issues"]],
            [
                "Administration",
                [
                    "Staff",
                    "Backups",
                    "Website",
                    "Health",
                    "Operations",
                    "Analytics",
                    "Activity",
                    "Search Console"
                ]
            ],
            ["Assistant", ["Screens"]],
        ])
    );
    page.equals("panel.navigation.0.icon", "newspaper")
        .equals("panel.navigation.0.collapsible", true)
        .equals("panel.navigation.1.collapsible", true)
        .equals("panel.navigation.2.collapsible", true)
        .missing("panel.navigation.2.collapsed")
        .equals("panel.navigation.3.collapsible", true)
        .equals("panel.navigation.3.collapsed", true)
        .equals(
            "panel.navigation.0.items.0",
            json!({
                "label": "Posts",
                "url": "/admin/forge/posts",
                "icon": "newspaper",
                "activePattern": "/admin/forge/posts*",
                "sort": 1,
                "children": [{
                    "label": "Categories",
                    "url": "/admin/forge/categories",
                    "icon": "folder",
                    "activePattern": "/admin/forge/categories*",
                    "sort": 3,
                }],
            }),
        )
        .equals("panel.navigation.0.items.1.url", "/admin/forge/archived-posts")
        .equals("panel.navigation.0.items.1.icon", "archive")
        .equals(
            "panel.navigation.0.items.2.url",
            "http://localhost/admin/forge/posts/create",
        )
        .equals("panel.navigation.0.items.2.activePattern", "/admin/forge/posts/create")
        .missing("panel.navigation.0.items.2.openUrlInNewTab")
        .equals("panel.navigation.3.items.1.url", "/admin/forge/backups")
        .equals("panel.navigation.3.items.2.url", "/admin/forge/website")
        .equals("panel.navigation.3.items.2.icon", "globe")
        .equals("panel.navigation.3.items.3.url", "/admin/forge/health")
        .equals("panel.navigation.3.items.4.url", "/admin/forge/operations")
        .equals("panel.navigation.3.items.4.icon", "server-cog")
        .equals("panel.navigation.3.items.5.url", "https://analytics.google.com/")
        .equals("panel.navigation.3.items.5.icon", "chart-line")
        .equals("panel.navigation.3.items.5.openUrlInNewTab", true)
        .equals("panel.navigation.3.items.6.url", "/admin/forge/activity")
        .equals("panel.navigation.3.items.6.icon", "activity");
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
                ["Events", ["Meetups", "Venues"]],
                ["Audience", ["Issues"]],
                ["Administration", ["Staff", "Website"]],
                ["Assistant", ["Screens"]],
            ]),
        ),
        (
            Role::Contributor,
            json!([
                ["Newsroom", ["Posts", "Archived posts", "New post", "Comments"]],
                ["Events", ["Meetups", "Venues"]],
                ["Audience", ["Issues"]],
                ["Administration", ["Staff"]],
                ["Assistant", ["Screens"]],
            ]),
        ),
        (
            Role::Moderator,
            json!([
                ["Newsroom", [["Posts", ["Categories"]], "Archived posts", "Comments"]],
                ["Events", ["Meetups", "Venues", "Photos"]],
                ["Audience", ["Overview", "Subscribers", "Issues"]],
                ["Assistant", ["Screens"]],
            ]),
        ),
    ];
    let mut seen = Vec::new();
    for (role, member) in masthead.members() {
        if expected.iter().any(|(expected_role, _)| *expected_role == role) {
            let dashboard = app.get("/admin/forge").acting_as_past_challenge(member).await;
            seen.push((role, sidebar(&dashboard.assert_halogen())));
        }
    }
    assert_eq!(seen, expected);
    Ok(())
}

#[laravel::test]
async fn a_members_sidebar_follows_their_role_and_not_their_other_attributes(app: Application) -> laravel::Result<()> {
    let mut author = Masthead::hire().await?.author;
    let first = app
        .get("/admin/forge/comments")
        .acting_as_past_challenge(&author)
        .await
        .assert_halogen();
    let page = first.page();
    let kept: Vec<&str> = page.metadata.once_props.keys().map(String::as_str).collect();
    let again = |author: &User| {
        app.get("/admin/forge/comments")
            .acting_as_past_challenge(author)
            .header("x-inertia", "true")
            .header("x-inertia-version", &page.version)
            .header("x-inertia-except-once-props", kept.join(","))
    };

    // Nothing in the sidebar reads the author's bio.
    author.update().bio(Some("Writes on databases.".to_owned())).await?;
    again(&author)
        .await
        .assert_halogen()
        .missing("panel.navigation")
        .missing("panel.creatableResources")
        .missing("panel.userMenu");

    // A contributor files no post, and has no need of the website's pages.
    author.update().role(Role::Contributor).await?;
    let demoted = again(&author).await.assert_halogen();
    assert_eq!(
        sidebar(&demoted),
        json!([
            ["Newsroom", ["Posts", "Archived posts", "New post", "Comments"]],
            ["Events", ["Meetups", "Venues"]],
            ["Audience", ["Issues"]],
            ["Administration", ["Staff"]],
            ["Assistant", ["Screens"]],
        ])
    );
    // Both roles see the same user menu.
    demoted.missing("panel.userMenu");
    Ok(())
}

#[laravel::test]
async fn the_sidebar_stays_collapsed_as_its_cookie_says(app: Application) -> laravel::Result<()> {
    let masthead = Masthead::hire().await?;
    // The browser writes the cookie in plain text, which the panel reads as it is.
    app.get("/admin/forge")
        .acting_as_past_challenge(&masthead.editor)
        .cookie("sidebar_state", "false")
        .await
        .assert_halogen()
        .equals("panel.sidebar", json!({ "isCollapsed": true }));
    for open in [Some("true"), None] {
        let request = app.get("/admin/forge").acting_as_past_challenge(&masthead.editor);
        let request = match open {
            Some(open) => request.cookie("sidebar_state", open),
            None => request,
        };
        request.await.assert_halogen().equals("panel.sidebar", json!({}));
    }
    Ok(())
}

#[laravel::test]
async fn the_first_paint_draws_the_posts_icon_and_shows_categories_under_them(app: Application) -> laravel::Result<()> {
    let masthead = Masthead::hire().await?;
    let html = app
        .get("/admin/forge")
        .acting_as_past_challenge(&masthead.editor)
        .await
        .assert_ok()
        .text();
    // Lucide's newspaper ends with its picture.
    let newspaper = r#"<rect height="4" rx="1" width="8" x="10" y="6"/></svg>Posts</div>"#;
    assert!(html.contains(&format!(r#"{newspaper}<div class="item child">Categories</div>"#)));
    Ok(())
}

#[laravel::test]
async fn the_first_paint_titles_the_posts_list(app: Application) -> laravel::Result<()> {
    let masthead = Masthead::hire().await?;
    let html = app
        .get("/admin/forge/posts")
        .acting_as_past_challenge(&masthead.editor)
        .await
        .assert_ok()
        .text();
    assert!(html.contains(r#"<div class="title"><bdi>Posts</bdi></div>"#), "{html}");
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
    let queue = app
        .get("/admin/forge/comments")
        .acting_as_past_challenge(&masthead.editor)
        .await;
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
        .acting_as_past_challenge(&masthead.moderator)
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

#[laravel::test]
async fn the_sub_navigation_lists_the_members_each_role_may_open(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let masthead = Masthead::hire().await?;
    let settings =
        json!({ "label": "Settings", "icon": "settings", "url": format!("{WEBSITE}/settings"), "isActive": true });

    // Editors keep the website's links, and writers have no need of them.
    for (user, items) in [
        (
            &masthead.editor,
            json!([
                settings,
                { "label": "Redirects", "icon": "arrow-right-left", "url": format!("{WEBSITE}/redirects") },
                { "label": "Check a link", "icon": "search", "url": format!("{WEBSITE}/check-link") },
            ]),
        ),
        (&masthead.author, json!([settings])),
    ] {
        app.halogen()
            .tenant(&forge)
            .page::<SettingsPage>()
            .acting_as_past_challenge(user)
            .await
            .assert_halogen()
            .equals("subNavigation", items);
    }
    Ok(())
}

#[laravel::test]
async fn the_clusters_path_leads_to_the_first_member_the_user_may_open(app: Application) -> laravel::Result<()> {
    let masthead = Masthead::hire().await?;

    for user in [&masthead.editor, &masthead.author] {
        app.get("/admin/forge/website")
            .acting_as_past_challenge(user)
            .await
            .assert_redirect_to("/admin/forge/website/settings");
    }
    // Moderators look after the comments, and none of the website's pages.
    app.get("/admin/forge/website")
        .acting_as_past_challenge(&masthead.moderator)
        .await
        .assert_status(403);
    Ok(())
}

fn with_a_count_that_is_down() -> Application {
    app::testing::configure()
        .with_providers(|providers| {
            *providers = Providers::default();
            providers.add(
                app::admin::panel()
                    .navigation_item(
                        NavigationItem::new("Tips")
                            .url("/tips")
                            .badge_with(|_: User| async { Err(io::Error::other("the tips are down").into()) }),
                    )
                    .navigation_item(
                        NavigationItem::new("Letters")
                            .url("/letters")
                            .badge_with(|_: User| async { Ok(Some(Badge::new(3))) }),
                    ),
            );
            providers.add(app::write::panel());
        })
        .create()
}

#[laravel::test(app = with_a_count_that_is_down)]
async fn a_badge_that_fails_is_reported_and_the_others_show(app: Application) -> laravel::Result<()> {
    let masthead = Masthead::hire().await?;
    let dashboard = app.get("/admin/forge").acting_as_past_challenge(&masthead.admin).await;
    let badges = app
        .get("/admin/forge")
        .header("X-Inertia", "true")
        .header("X-Inertia-Version", &dashboard.assert_halogen().page().version)
        .header("X-Inertia-Partial-Component", "Halogen/Dashboard")
        .header("X-Inertia-Partial-Data", "navigationBadges")
        .acting_as_past_challenge(&masthead.admin)
        .await;
    badges.assert_ok().assert_reported::<io::Error>();
    badges
        .assert_halogen_partial_reload()
        .equals("navigationBadges", json!({ "/letters": { "label": "3" } }));
    Ok(())
}
