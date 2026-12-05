//! The API token on the Security tab, which an admin regenerates beside its field before a departing
//! writer's token stops working, and copies for a new colleague.

use app::admin::actions::RegenerateApiToken;
use app::admin::resources::StaffResource;
use app::models::{Role, User};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::Value;

use crate::support::staff;

/// The API token's field among the components of the Security tab, as `user` receives the edit page
/// of `member`.
fn api_token_field(page: &AssertableHalogenPage) -> Option<Value> {
    page.prop("resource.form.components.0.children.1.children")
        .and_then(Value::as_array)
        .and_then(|components| components.iter().find(|component| component["name"] == "api_token"))
        .cloned()
}

#[laravel::test]
async fn an_admin_regenerates_a_staff_members_api_token_in_the_form(app: Application) -> laravel::Result<()> {
    let admin = staff(Role::Admin).await?;
    let leaving = create!(User::factory().contributor() { api_token: "tok_old" }).await?;

    let page = app
        .halogen()
        .edit::<StaffResource>(leaving.id)
        .acting_as(&admin)
        .await
        .assert_halogen();
    page.equals("record.api_token", "tok_old")
        .equals("formActions.regenerate-api-token", json!({}));
    let field = api_token_field(&page).expect("the API token's field");
    assert_eq!(field["suffixActions"][0]["name"], "regenerate-api-token");
    assert_eq!(field["suffixActions"][0]["requiresConfirmation"], true);
    assert_eq!(
        field["suffixActions"][1]["transform"],
        json!({ "type": "copy", "field": "api_token" }),
        "the browser copies the token alone"
    );

    let response = app
        .halogen()
        .call_form_action::<StaffResource, RegenerateApiToken>(FormData::new().set(User::api_token, "tok_old"))
        .record(leaving.id)
        .acting_as(&admin)
        .await;
    response.assert_ok();
    let token = response.patch().state["api_token"]
        .as_str()
        .expect("a new token")
        .to_owned();
    assert_ne!(token, "tok_old");
    assert_eq!(token.len(), 40);
    assert_eq!(
        User::find_or_fail(leaving.id).await?.api_token.as_deref(),
        Some("tok_old"),
        "the action changes the form, and the save writes it"
    );

    app.halogen()
        .update::<StaffResource>(
            leaving.id,
            FormData::new()
                .set(User::name, &leaving.name)
                .set(User::email, &leaving.email)
                .set(User::role, leaving.role)
                .set(User::api_token, token.as_str()),
        )
        .acting_as(&admin)
        .await
        .assert_redirect();
    assert_eq!(User::find_or_fail(leaving.id).await?.api_token, Some(token));
    Ok(())
}

#[laravel::test]
async fn a_new_colleague_gets_a_token_on_the_create_page(app: Application) -> laravel::Result<()> {
    let admin = staff(Role::Admin).await?;
    app.halogen()
        .create::<StaffResource>()
        .acting_as(&admin)
        .await
        .assert_halogen()
        .equals("formActions.regenerate-api-token", json!({}));
    app.halogen()
        .call_form_action::<StaffResource, RegenerateApiToken>(FormData::new())
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_json_path_where::<String>("state.api_token", |token| token.len() == 40);
    Ok(())
}

#[laravel::test]
async fn only_admins_see_and_regenerate_api_tokens(app: Application) -> laravel::Result<()> {
    let editor = staff(Role::Editor).await?;
    let writer = create!(User::factory().author() { api_token: "tok_kept" }).await?;

    let page = app
        .halogen()
        .edit::<StaffResource>(writer.id)
        .acting_as(&editor)
        .await
        .assert_halogen();
    page.missing("record.api_token")
        .missing("formActions.regenerate-api-token");
    assert!(api_token_field(&page).is_none(), "the field is the admins'");

    app.halogen()
        .call_form_action::<StaffResource, RegenerateApiToken>(FormData::new())
        .record(writer.id)
        .acting_as(&editor)
        .await
        .assert_not_found();

    // A forged token in an editor's save is no field of theirs, so it writes nothing.
    app.halogen()
        .update_raw::<StaffResource>(
            writer.id,
            json!({
                "name": writer.name,
                "email": writer.email,
                "role": "author",
                "api_token": "tok_forged_by_an_editor_who_may_not",
            }),
        )
        .acting_as(&editor)
        .await
        .assert_redirect();
    assert_eq!(
        User::find_or_fail(writer.id).await?.api_token.as_deref(),
        Some("tok_kept")
    );
    Ok(())
}
