//! A new colleague added on Staff's Create page is invited, as from the Settings page: the resource's
//! `create_record` calls the invitation in place of the insert, inside the path that still validates,
//! writes the beats, dispatches `RecordCreated` and redirects as any create.

use app::admin::resources::{StaffInput, StaffResource};
use app::models::{Category, Role, User};
use halogen::events::RecordCreated;
use halogen::testing::prelude::*;
use halogen::testing::{FieldPath, assert_write_event};
use laravel::event;
use laravel::mail::{self, Message};
use laravel::model::create;
use laravel::testing::prelude::*;

use crate::support::{forge, staff};

/// A new colleague's name, email and role, which the invitation needs.
fn colleague(name: &str, email: &str, role: Role) -> FormData<User> {
    FormData::new()
        .set(User::name, name)
        .set(User::email, email)
        .set(User::role, role)
}

#[laravel::test]
async fn a_colleague_added_on_the_create_page_is_invited_and_sets_their_own_password(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;
    let news = create!(Category::factory() { name: "News", slug: "news" })
        .recycle(&forge)
        .await?;

    // The create page asks who they are, their role and their beats; the rest is theirs to fill in.
    app.halogen()
        .tenant(&forge)
        .create::<StaffResource>()
        .acting_as_past_challenge(&admin)
        .await
        .assert_halogen()
        .resource::<StaffResource>()
        .assert_form_field_visible(User::name)
        .assert_form_field_visible(FieldPath::relationship(User::categories))
        .assert_form_field_hidden(User::password)
        .assert_form_field_hidden(User::bio);

    let mail = mail::fake();
    let events = event::fake();
    // A password sent anyway is no field of the create page, so nobody else's typing becomes theirs.
    app.halogen()
        .tenant(&forge)
        .store::<StaffResource>(
            colleague("Hoa Nguyen", "Hoa@Example.com", Role::Moderator)
                .set_relationship(User::categories, [news.id])
                .set(User::password, "chosen-by-the-admin")
                .set(StaffInput::password_confirmation, "chosen-by-the-admin"),
        )
        .acting_as_past_challenge(&admin)
        .await
        .assert_redirect_contains("/edit");

    let hoa = User::first_where(User::email.eq("hoa@example.com"))
        .await?
        .expect("the colleague was invited");
    assert_eq!((hoa.role, hoa.email_verified_at), (Role::Moderator, None));
    assert!(!laravel::hash::check("chosen-by-the-admin", hoa.password.as_ref()).await);
    let beats: Vec<i64> = hoa.categories().get().await?.iter().map(|beat| beat.id).collect();
    assert_eq!(
        beats,
        [news.id],
        "the generated path writes the beats after the invitation"
    );
    let titles: Vec<i64> = hoa.publications().get().await?.iter().map(|title| title.id).collect();
    assert_eq!(titles, [forge.id], "the colleague joins the title that invites them");
    mail.assert_queued_times::<Message>(1);
    mail.assert_queued_where::<Message>(|queued| {
        queued.has_to("hoa@example.com")
            && queued
                .text()
                .is_some_and(|text| text.contains("/admin/forgot-password") && text.contains("as Moderator"))
    });
    assert_write_event::<RecordCreated>(&events, |event| event.resource == "staff" && event.key == json!(hoa.id));
    Ok(())
}

#[laravel::test]
async fn an_invitation_that_cant_go_out_leaves_no_account(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;
    let before = User::query().count().await?;
    let mail = mail::fake();

    // A name across two lines can't head an email, so the invitation fails after the account's insert,
    // and the create's transaction takes the account back with it.
    app.halogen()
        .tenant(&forge)
        .store::<StaffResource>(colleague("Hoa\nNguyen", "hoa@example.com", Role::Author))
        .acting_as_past_challenge(&admin)
        .submitted_from("/admin/forge/staff/create")
        .await
        .assert_redirect();
    assert_eq!(User::query().count().await?, before);
    app.assert_database_missing("users", json!({ "email": "hoa@example.com" }))
        .await;
    mail.assert_nothing_sent();
    Ok(())
}
