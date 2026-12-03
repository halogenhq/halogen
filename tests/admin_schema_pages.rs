//! Schema pages (T34.1): the profile page, a singular resource that `#[halogen::page]` reads in `mount`
//! and writes in `submit`, under its policy, with an action in its header, and which leads the user
//! menu as the panel's profile (T14.3).

use app::admin::pages::{Profile, ProfilePage, RegenerateApiToken};
use app::models::User;
use halogen::Status;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test]
async fn the_page_shows_its_form_with_the_mounted_data(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { name: "Ada", email: "ada@example.test" }).await?;

    app.halogen()
        .page::<ProfilePage>()
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_halogen()
        .component("Halogen/Pages/Show")
        .equals("page.slug", "profile")
        .equals("page.title", "Profile")
        .equals("page.hasSubmit", true)
        .equals("page.form.components.0.component", "Section")
        .equals("page.form.components.0.children.0.name", "name")
        .equals("page.form.components.0.children.1.name", "email")
        .equals("page.form.components.0.children.2.name", "current_password")
        .equals("page.headerActions.0.name", "regenerate-api-token")
        .equals("page.headerActions.0.requiresConfirmation", true)
        .equals("record", json!({ "name": "Ada", "email": "ada@example.test" }))
        .equals("isProfile", true);
    Ok(())
}

#[laravel::test]
async fn the_profile_leads_the_user_menu_instead_of_the_sidebar(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    let dashboard = app.get("/admin").acting_as(&user).await;
    let page = dashboard.assert_halogen();
    page.equals("panel.userMenuItems.0.label", "Profile")
        .equals("panel.userMenuItems.0.url", "/admin/profile")
        .equals("panel.userMenuItems.0.icon", "circle-user")
        .equals("panel.userMenuItems.1.label", "Documentation");
    let sidebar = page.prop("panel.navigation").unwrap().to_string();
    assert!(!sidebar.contains("/admin/profile"), "{sidebar}");
    Ok(())
}

#[laravel::test]
async fn a_submit_hands_the_validated_data_to_the_page(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { name: "Ada", email: "ada@example.test" }).await?;

    app.halogen()
        .submit::<ProfilePage>(
            FormData::new()
                .set(Profile::name, "Ada Lovelace")
                .set(Profile::email, "ada@example.test"),
        )
        .acting_as(&user)
        .follow_redirects()
        .await
        .assert_halogen()
        .component("Halogen/Pages/Show")
        .assert_notified(Status::Success, "Profile saved.");
    app.assert_database_has(
        "users",
        json!({ "id": user.id, "name": "Ada Lovelace", "email": "ada@example.test" }),
    )
    .await;
    Ok(())
}

#[laravel::test]
async fn an_invalid_submit_goes_back_with_the_errors(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { name: "Ada" }).await?;
    let page = app.halogen().page_url::<ProfilePage>();

    app.halogen()
        .submit::<ProfilePage>(FormData::new().set(Profile::name, ""))
        .submitted_from(&page)
        .acting_as(&user)
        .await
        .assert_redirect_back_with_errors(&["name"]);
    app.assert_database_has("users", json!({ "id": user.id, "name": "Ada" }))
        .await;
    Ok(())
}

#[laravel::test]
async fn the_policy_guards_the_page_and_its_submit(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { email: "reader@readonly.test" }).await?;

    app.halogen()
        .page::<ProfilePage>()
        .acting_as(&user)
        .await
        .assert_forbidden();
    app.halogen()
        .submit::<ProfilePage>(FormData::new().set(Profile::name, "Nope"))
        .acting_as(&user)
        .await
        .assert_forbidden();
    app.get("/admin")
        .acting_as(&user)
        .await
        .assert_halogen()
        .equals("panel.userMenuItems.0.label", "Documentation");
    Ok(())
}

#[laravel::test]
async fn a_precognition_request_validates_without_submitting(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { name: "Ada" }).await?;
    let precognition = |name: &str| {
        app.halogen()
            .submit::<ProfilePage>(
                FormData::new()
                    .set(Profile::name, name)
                    .set(Profile::email, user.email.as_str()),
            )
            .acting_as(&user)
            .header("accept", "application/json")
            .header("precognition", "true")
    };

    precognition("Grace")
        .await
        .assert_no_content()
        .assert_header("precognition-success", "true");
    precognition("")
        .await
        .assert_status(422)
        .assert_header("precognition", "true");
    app.assert_database_has("users", json!({ "id": user.id, "name": "Ada" }))
        .await;
    Ok(())
}

#[laravel::test]
async fn a_header_action_runs_for_the_users_it_authorizes(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { api_token: None }).await?;

    app.halogen()
        .call_page_action::<ProfilePage, RegenerateApiToken>(())
        .acting_as(&user)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "API token regenerated.");
    let token = User::find_or_fail(user.id).await?.api_token;
    assert_eq!(token.map(|token| token.len()), Some(40));
    Ok(())
}

#[laravel::test]
async fn a_denied_header_action_is_hidden_and_forbidden(app: Application) -> laravel::Result<()> {
    let author = create!(User::factory() { email: "writer@author.test", api_token: None }).await?;

    app.halogen()
        .page::<ProfilePage>()
        .acting_as(&author)
        .await
        .assert_halogen()
        .missing("page.headerActions");
    app.halogen()
        .call_page_action::<ProfilePage, RegenerateApiToken>(())
        .acting_as(&author)
        .await
        .assert_forbidden();
    assert_eq!(User::find_or_fail(author.id).await?.api_token, None);
    Ok(())
}
