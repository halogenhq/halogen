//! The Website cluster (T50.3): the publication's settings, and the Redirects plugin's resource and
//! Check a link page, which the panel files there with the plugin's configuration (T65.25), live
//! under one item of the Administration desk, the path `/admin/website`, its breadcrumb and a
//! sub-navigation of the members that each role may open.

use app::admin::pages::SettingsPage;
use app::models::{Role, Setting};
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;
use serde_json::json;

use crate::support::ActingAsStaff;
use crate::support::{Masthead, forge, staff};

const WEBSITE: &str = "http://localhost/admin/forge/website";

#[laravel::test]
async fn the_clusters_page_lives_under_its_path(app: Application) -> laravel::Result<()> {
    Setting::factory().create().await?;
    let editor = staff(Role::Editor).await?;

    app.get("/admin/forge/website/settings")
        .acting_as_staff(&editor)
        .await
        .assert_ok()
        .assert_halogen()
        .component("Halogen/Pages/Show")
        .equals("page.slug", "website/settings")
        .equals(
            "breadcrumbs",
            json!([{ "title": "Website", "url": WEBSITE }, { "title": "Settings" }]),
        );
    app.get("/admin/forge/settings")
        .acting_as_staff(&editor)
        .await
        .assert_status(404);
    Ok(())
}

#[laravel::test]
async fn the_plugins_resource_and_page_live_under_the_clusters_path(app: Application) -> laravel::Result<()> {
    let editor = staff(Role::Editor).await?;

    app.get("/admin/forge/website/redirects")
        .acting_as_staff(&editor)
        .await
        .assert_ok()
        .assert_halogen()
        .component("Halogen/Resources/Index")
        .equals("resource.slug", "website/redirects")
        .equals("resource.breadcrumbs.0", json!({ "title": "Website", "url": WEBSITE }));
    app.get("/admin/forge/website/check-link")
        .acting_as_staff(&editor)
        .await
        .assert_ok()
        .assert_halogen()
        .component("Halogen/Pages/Show")
        .equals("page.slug", "website/check-link");
    for path in ["/admin/forge/redirects", "/admin/forge/check-link"] {
        app.get(path).acting_as_staff(&editor).await.assert_status(404);
    }
    Ok(())
}

#[laravel::test]
async fn the_sub_navigation_lists_the_members_each_role_may_open(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    Setting::factory().create().await?;
    let masthead = Masthead::hire().await?;
    let settings =
        json!({ "label": "Settings", "icon": "settings", "url": format!("{WEBSITE}/settings"), "isActive": true });

    // Editors keep the website's links, and writers have no need of them.
    for (user, items) in [
        (
            &masthead.editor,
            json!([
                settings,
                { "label": "Redirects", "icon": "arrow-right-left", "url": format!("{WEBSITE}/redirects"), "isActive": false },
                { "label": "Check a link", "icon": "search", "url": format!("{WEBSITE}/check-link"), "isActive": false },
            ]),
        ),
        (&masthead.author, json!([settings])),
    ] {
        app.halogen()
            .tenant(&forge)
            .page::<SettingsPage>()
            .acting_as_staff(user)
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
            .acting_as_staff(user)
            .await
            .assert_redirect_to("/admin/forge/website/settings");
    }
    // Moderators look after the comments, and none of the website's pages.
    app.get("/admin/forge/website")
        .acting_as_staff(&masthead.moderator)
        .await
        .assert_status(403);
    Ok(())
}
