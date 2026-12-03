use app::admin::resources::{AnnouncementResource, UserResource};
use app::models::{Announcement, User};
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_password_confirmation_that_differs_is_rejected_and_never_written(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;

    let create = app
        .halogen()
        .create::<UserResource>()
        .acting_as(&admin)
        .await
        .assert_halogen();
    let confirmation = create.form_field("password_confirmation");
    assert_eq!(
        (&confirmation["label"], &confirmation["type"], &confirmation["hiddenOn"]),
        (&json!("Confirm password"), &json!("password"), &json!(["view"]))
    );

    let user = |confirmation: &str| {
        FormData::new()
            .set(User::name, "Pat")
            .set(User::email, "pat@example.com")
            .set(User::password, "correct horse")
            .set_virtual("password_confirmation", confirmation)
    };
    app.halogen()
        .store::<UserResource>(user("correct hoarse"))
        .acting_as(&admin)
        .await
        .assert_unprocessable()
        .assert_invalid_messages(&[(
            "password_confirmation",
            "The confirm password field must match password.",
        )]);
    app.assert_database_missing("users", json!({ "email": "pat@example.com" }))
        .await;

    app.halogen()
        .store::<UserResource>(user("correct horse"))
        .acting_as(&admin)
        .await
        .assert_redirect_contains("/edit");
    let pat = User::first_where(User::email.eq("pat@example.com"))
        .await?
        .expect("the user was created");
    assert!(laravel::hash::check("correct horse", pat.password.as_ref()).await);

    app.halogen()
        .edit::<UserResource>(pat.id)
        .acting_as(&admin)
        .await
        .assert_halogen()
        .assert_form_field_exists("password_confirmation")
        .missing("record.password_confirmation");
    app.halogen()
        .update::<UserResource>(
            pat.id,
            FormData::new()
                .set(User::name, "Pat")
                .set(User::email, "pat@example.com")
                .set(User::password, "battery staple")
                .set_virtual("password_confirmation", "nope"),
        )
        .acting_as(&admin)
        .await
        .assert_unprocessable()
        .assert_invalid(&["password_confirmation"]);
    Ok(())
}

#[laravel::test]
async fn unique_where_checks_only_the_rows_it_keeps_with_its_own_message(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    Announcement::create().title("Office closed").await?;
    Announcement::create()
        .title("Standup moved")
        .audience("team")
        .team("Ops")
        .await?;
    let store = |title: &str| {
        app.halogen()
            .store::<AnnouncementResource>(
                FormData::new()
                    .set(Announcement::title, title)
                    .set(Announcement::pinned, false),
            )
            .acting_as(&admin)
    };

    store("Office closed")
        .await
        .assert_unprocessable()
        .assert_invalid_messages(&[("title", "An announcement to everyone already has this title.")]);
    store("Standup moved").await.assert_redirect_contains("/edit");

    let closed = Announcement::first_where(Announcement::title.eq("Office closed"))
        .await?
        .expect("the announcement exists");
    app.halogen()
        .update::<AnnouncementResource>(
            closed.id,
            FormData::new()
                .set(Announcement::title, "Office closed")
                .set(Announcement::pinned, false),
        )
        .acting_as(&admin)
        .await
        .assert_redirect_to(format!("/admin/announcements/{}/edit", closed.id));
    Ok(())
}
