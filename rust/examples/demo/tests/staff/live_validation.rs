//! A staff member's email, which the form validates as the admin leaves it: one Precognition request
//! to the resource's own `store` route, which names the field and writes nothing.

use app::admin::resources::StaffResource;
use app::models::{Role, User};
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

use crate::support::staff;
use crate::support::{ActingAsStaff, forge};

#[laravel::test]
async fn a_taken_email_shows_its_error_before_the_save(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;
    let taken = staff(Role::Author).await?;
    let before = User::query().count().await?;

    let validate = |email: &str| {
        app.halogen()
            .tenant(&forge)
            .store::<StaffResource>(FormData::new().set(User::name, "").set(User::email, email))
            .acting_as_staff(&admin)
            .header("accept", "application/json")
            .header("precognition", "true")
            .header("precognition-validate-only", "email")
    };

    // Only the email is validated: the empty name waits for the save.
    let response = validate(&taken.email).await;
    response
        .assert_status(422)
        .assert_header("precognition", "true")
        .assert_json_path("errors.email.0", "The email has already been taken.");
    assert_eq!(
        response.json()["errors"].as_object().map(|errors| errors.len()),
        Some(1),
        "the request names the email alone"
    );

    validate("new.writer@theforge.test")
        .await
        .assert_no_content()
        .assert_header("precognition-success", "true");
    assert_eq!(
        User::query().count().await?,
        before,
        "a Precognition request writes nothing"
    );
    Ok(())
}
