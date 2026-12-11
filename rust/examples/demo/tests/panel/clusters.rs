//! The Website cluster (T50.3): the publication's settings live under one item of the Administration
//! desk, the path `/admin/website`, its breadcrumb and a sub-navigation of the members that each role
//! may open. The Redirects plugin's resource and Check a link page, which a plugin crate can't file
//! under the magazine's cluster, live beside it.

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
async fn the_sub_navigation_lists_the_members_each_role_may_open(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    Setting::factory().create().await?;
    let masthead = Masthead::hire().await?;

    for user in [&masthead.editor, &masthead.author] {
        app.halogen()
            .tenant(&forge)
            .page::<SettingsPage>()
            .acting_as_staff(user)
            .await
            .assert_halogen()
            .equals(
                "subNavigation",
                json!([
                    { "label": "Settings", "icon": "settings", "url": format!("{WEBSITE}/settings"), "isActive": true },
                ]),
            );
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
