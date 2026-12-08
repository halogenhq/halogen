//! The portal's way in: no login page of its own, so a guest goes to the magazine's `/login`, which takes them back
//! to the portal, in Vietnamese, while the staff panel's user menu links its writers there.

use app::models::{Role, User};
use app::policies::PortalPolicy;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

use crate::support::{ActingAsStaff, staff};

#[laravel::test]
async fn a_writer_logs_in_on_the_magazines_page_and_reads_the_portal_in_vietnamese(
    app: Application,
) -> laravel::Result<()> {
    let bao = create!(User::factory().contributor() { email: "bao@example.com", locale: "en" }).await?;

    let asked = app.get("/write").await;
    asked.assert_redirect_to("/login");
    let html = app.get("/login").with_cookies_from(&asked).await.assert_ok().text();
    assert!(html.contains(r#"<a href="http://localhost/write/register">"#), "{html}");

    app.post("/login")
        .with_cookies_from(&asked)
        .json(json!({ "email": "bao@example.com", "password": "wrong" }))
        .await
        .assert_invalid(&["email"]);
    let logged_in = app
        .post("/login")
        .with_cookies_from(&asked)
        .json(json!({ "email": "BAO@example.com", "password": "password" }))
        .await;
    logged_in.assert_redirect_to("/write");

    // The portal speaks Vietnamese whatever the writer chose for `/admin`.
    let portal = app.get("/write").with_cookies_from(&logged_in).await;
    portal
        .assert_halogen()
        .equals("panel.path", "/write")
        .equals("panel.locale", "vi")
        .equals("auth.user.name", bao.name.as_str());
    assert!(portal.text().contains(r#"<html lang="vi""#));
    Ok(())
}

#[laravel::test]
async fn the_portal_lets_in_the_writers_alone(app: Application) -> laravel::Result<()> {
    for role in [Role::Author, Role::Contributor] {
        let writer = staff(role).await?;
        app.get("/write").acting_as(&writer).await.assert_ok();
    }
    for role in [Role::Admin, Role::Editor, Role::Moderator, Role::Viewer] {
        let member = staff(role).await?;
        app.get("/write").acting_as(&member).await.assert_forbidden();
    }
    Ok(())
}

#[laravel::test]
async fn the_staff_panels_user_menu_links_its_writers_to_the_portal(app: Application) -> laravel::Result<()> {
    let item = json!({ "label": "Contributor portal", "url": "/write", "icon": "pen-line" });
    for role in [
        Role::Admin,
        Role::Editor,
        Role::Author,
        Role::Contributor,
        Role::Moderator,
        Role::Viewer,
    ] {
        let member = staff(role).await?;
        let page = app.get("/admin").acting_as_staff(&member).await;
        let menu = page
            .assert_halogen()
            .prop("panel.userMenu.groups.0")
            .cloned()
            .unwrap_or_default();
        let links = menu.as_array().is_some_and(|items| items.contains(&item));
        assert_eq!(links, PortalPolicy::view_portal(&member).allowed(), "{role:?}: {menu}");
    }
    Ok(())
}
