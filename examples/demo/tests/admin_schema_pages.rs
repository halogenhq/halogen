//! Schema pages (T34.1): the profile page, a singular resource that `#[halogen::page]` reads in `mount`
//! and writes in `submit`, under its policy, with an action in its header.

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
        .equals("page.form.components.0.children.1.component", "TextEntry")
        .equals("page.headerActions.0.name", "regenerate-api-token")
        .equals("page.headerActions.0.requiresConfirmation", true)
        .equals("record", json!({ "name": "Ada", "email": "ada@example.test" }));
    Ok(())
}

#[laravel::test]
async fn the_page_has_a_sidebar_item(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/admin")
        .acting_as(&user)
        .await
        .assert_halogen()
        .equals("panel.navigation.3.label", "Account")
        .equals("panel.navigation.3.items.0.label", "Profile")
        .equals("panel.navigation.3.items.0.url", "/admin/profile")
        .equals("panel.navigation.3.items.0.activePattern", "/admin/profile")
        .equals("panel.navigation.3.items.0.icon", "user-cog");
    Ok(())
}

#[laravel::test]
async fn a_submit_hands_the_validated_data_to_the_page(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { name: "Ada", email: "ada@example.test" }).await?;

    app.halogen()
        .submit::<ProfilePage>(
            FormData::new()
                .set(Profile::name, "Ada Lovelace")
                .set(Profile::email, "forged@example.test"),
        )
        .acting_as(&user)
        .follow_redirects()
        .await
        .assert_halogen()
        .component("Halogen/Pages/Show")
        .assert_notified(Status::Success, "Profile saved.");
    // The email is an entry, which submits nothing: the page receives the mounted one.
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
        .missing("panel.navigation.3");
    Ok(())
}

#[laravel::test]
async fn a_precognition_request_validates_without_submitting(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { name: "Ada" }).await?;
    let precognition = |name: &str| {
        app.halogen()
            .submit::<ProfilePage>(FormData::new().set(Profile::name, name))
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
