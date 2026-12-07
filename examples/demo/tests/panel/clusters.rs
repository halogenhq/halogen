//! The Website cluster (T50.3): the publication's settings and the page that checks a reader's link
//! share one item of the Administration desk, the path `/admin/website`, its breadcrumb and a
//! sub-navigation of the members that each role may open.

use app::admin::pages::SettingsPage;
use app::admin::plugins::redirects::CheckLinkPage;
use app::models::{Role, Setting};
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;
use serde_json::json;

use crate::support::{Masthead, staff};

#[laravel::test]
async fn the_clusters_pages_live_under_its_path(app: Application) -> laravel::Result<()> {
    Setting::factory().create().await?;
    let editor = staff(Role::Editor).await?;

    for (path, title) in [("settings", "Settings"), ("check-link", "Check a link")] {
        app.get(format!("/admin/website/{path}"))
            .acting_as(&editor)
            .await
            .assert_ok()
            .assert_halogen()
            .component("Halogen/Pages/Show")
            .equals("page.slug", format!("website/{path}"))
            .equals(
                "breadcrumbs",
                json!([{ "title": "Website", "url": "http://localhost/admin/website" }, { "title": title }]),
            );
        app.get(format!("/admin/{path}"))
            .acting_as(&editor)
            .await
            .assert_status(404);
    }
    Ok(())
}

#[laravel::test]
async fn the_sub_navigation_lists_the_members_each_role_may_open(app: Application) -> laravel::Result<()> {
    Setting::factory().create().await?;
    let masthead = Masthead::hire().await?;

    app.halogen()
        .page::<CheckLinkPage>()
        .acting_as(&masthead.editor)
        .await
        .assert_halogen()
        .equals(
            "subNavigation",
            json!([
                { "label": "Settings", "icon": "settings", "url": "http://localhost/admin/website/settings" },
                { "label": "Check a link", "icon": "search", "url": "http://localhost/admin/website/check-link", "isActive": true },
            ]),
        );
    // Authors read the settings, and leave the website's links to the editors.
    app.halogen()
        .page::<SettingsPage>()
        .acting_as(&masthead.author)
        .await
        .assert_halogen()
        .equals(
            "subNavigation",
            json!([
                { "label": "Settings", "icon": "settings", "url": "http://localhost/admin/website/settings", "isActive": true },
            ]),
        );
    Ok(())
}

#[laravel::test]
async fn the_clusters_path_leads_to_the_first_member_the_user_may_open(app: Application) -> laravel::Result<()> {
    let masthead = Masthead::hire().await?;

    app.get("/admin/website")
        .acting_as(&masthead.editor)
        .await
        .assert_redirect_to("/admin/website/settings");
    // Moderators look after the comments, and none of the website's pages.
    app.get("/admin/website")
        .acting_as(&masthead.moderator)
        .await
        .assert_status(403);
    Ok(())
}
