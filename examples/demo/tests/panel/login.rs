//! Logging in to the panel: the password check, the intended page, and the throttle.

use app::admin::resources::StaffResource;
use app::models::Role;
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

use crate::support::staff;

#[laravel::test]
async fn staff_log_in_through_the_panel(app: Application) -> laravel::Result<()> {
    let editor = staff(Role::Editor).await?;

    app.post("/admin/login")
        .json(json!({ "email": editor.email, "password": "wrong" }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["email"]);

    let login = app
        .post("/admin/login")
        .json(json!({ "email": editor.email, "password": "password" }))
        .await;
    login.assert_redirect_to("/admin");
    app.get("/admin").with_cookies_from(&login).await.assert_ok();
    Ok(())
}

#[laravel::test]
async fn logged_in_staff_skip_the_login_page_and_return_to_the_intended_page(app: Application) -> laravel::Result<()> {
    let admin = staff(Role::Admin).await?;
    app.get("/admin/login")
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin");

    let guest = app.halogen().index::<StaffResource>().await;
    guest.assert_redirect_to("/admin/login");
    app.post("/admin/login")
        .with_cookies_from(&guest)
        .json(json!({ "email": admin.email, "password": "password" }))
        .await
        .assert_redirect_to("/admin/staff");
    Ok(())
}

#[laravel::test]
async fn logins_are_throttled(app: Application) -> laravel::Result<()> {
    let editor = staff(Role::Editor).await?;
    for _ in 0..5 {
        app.post("/admin/login")
            .json(json!({ "email": editor.email, "password": "wrong" }))
            .await
            .assert_unprocessable();
    }
    app.post("/admin/login")
        .json(json!({ "email": editor.email, "password": "password" }))
        .await
        .assert_status(429);
    Ok(())
}
