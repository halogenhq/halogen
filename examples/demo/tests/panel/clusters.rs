//! The Website cluster (T50.3): the redirects, the publication's settings and the page that checks a
//! reader's link share one item of the Administration desk, the path `/admin/website`, its breadcrumb
//! and a sub-navigation of the members that each role may open.

use app::admin::pages::SettingsPage;
use app::admin::plugins::redirects::{CheckLinkPage, RedirectResource};
use app::models::{Redirect, Role, Setting};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

use crate::support::ActingAsStaff;
use crate::support::{Masthead, forge, staff};

const WEBSITE: &str = "http://localhost/admin/forge/website";

#[laravel::test]
async fn the_clusters_pages_live_under_its_path(app: Application) -> laravel::Result<()> {
    Setting::factory().create().await?;
    let editor = staff(Role::Editor).await?;

    for (path, title) in [("settings", "Settings"), ("check-link", "Check a link")] {
        app.get(format!("/admin/forge/website/{path}"))
            .acting_as_staff(&editor)
            .await
            .assert_ok()
            .assert_halogen()
            .component("Halogen/Pages/Show")
            .equals("page.slug", format!("website/{path}"))
            .equals(
                "breadcrumbs",
                json!([{ "title": "Website", "url": WEBSITE }, { "title": title }]),
            );
        app.get(format!("/admin/forge/{path}"))
            .acting_as_staff(&editor)
            .await
            .assert_status(404);
    }
    Ok(())
}

#[laravel::test]
async fn the_clusters_resource_lives_under_its_path(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let old_feed = create!(Redirect::factory() { from_path: "/rss", to_path: "/feed" }).await?;

    app.halogen()
        .tenant(&forge)
        .index::<RedirectResource>()
        .acting_as_staff(&editor)
        .await
        .assert_halogen()
        .component("Halogen/Resources/Index")
        .equals("resource.slug", "website/redirects")
        .equals("resource.breadcrumbs", json!([{ "title": "Website", "url": WEBSITE }]))
        .equals("subNavigation.0.label", "Redirects")
        .equals("subNavigation.0.isActive", true)
        .assert_can_see_table_records([old_feed.id]);
    assert_eq!(
        app.halogen().tenant(&forge).edit_url::<RedirectResource>(old_feed.id),
        format!("/admin/forge/website/redirects/{}/edit", old_feed.id)
    );
    app.halogen()
        .tenant(&forge)
        .edit::<RedirectResource>(old_feed.id)
        .acting_as_staff(&editor)
        .await
        .assert_halogen()
        .component("Halogen/Resources/Edit")
        .equals("record.from_path", "/rss")
        .equals("resource.breadcrumbs.0", json!({ "title": "Website", "url": WEBSITE }));
    app.get("/admin/forge/redirects")
        .acting_as_staff(&editor)
        .await
        .assert_status(404);
    Ok(())
}

#[laravel::test]
async fn the_sub_navigation_lists_the_members_each_role_may_open(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    Setting::factory().create().await?;
    let masthead = Masthead::hire().await?;

    // The resource before the pages.
    app.halogen()
        .tenant(&forge)
        .page::<CheckLinkPage>()
        .acting_as_staff(&masthead.editor)
        .await
        .assert_halogen()
        .equals(
            "subNavigation",
            json!([
                { "label": "Redirects", "icon": "arrow-right-left", "url": format!("{WEBSITE}/redirects") },
                { "label": "Settings", "icon": "settings", "url": format!("{WEBSITE}/settings") },
                {
                    "label": "Check a link",
                    "icon": "search",
                    "url": format!("{WEBSITE}/check-link"),
                    "isActive": true,
                },
            ]),
        );
    // Authors read the settings, and leave the website's links to the editors.
    app.halogen()
        .tenant(&forge)
        .page::<SettingsPage>()
        .acting_as_staff(&masthead.author)
        .await
        .assert_halogen()
        .equals(
            "subNavigation",
            json!([
                { "label": "Settings", "icon": "settings", "url": format!("{WEBSITE}/settings"), "isActive": true },
            ]),
        );
    Ok(())
}

#[laravel::test]
async fn the_clusters_path_leads_to_the_first_member_the_user_may_open(app: Application) -> laravel::Result<()> {
    let masthead = Masthead::hire().await?;

    app.get("/admin/forge/website")
        .acting_as_staff(&masthead.editor)
        .await
        .assert_redirect_to("/admin/forge/website/redirects");
    app.get("/admin/forge/website")
        .acting_as_staff(&masthead.author)
        .await
        .assert_redirect_to("/admin/forge/website/settings");
    // Moderators look after the comments, and none of the website's pages.
    app.get("/admin/forge/website")
        .acting_as_staff(&masthead.moderator)
        .await
        .assert_status(403);
    Ok(())
}
