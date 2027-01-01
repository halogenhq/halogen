//! A staff member's Contact details page, beside their profile: the editors keep a colleague's
//! address and time zone current, writers their own, and a moderator, who opens no staff record, sees
//! none of it. A save from either page that another save overtook writes nothing.

use app::admin::pages::{Contact, ContactDetailsPage};
use app::admin::resources::StaffResource;
use app::models::{Role, User};
use halogen::Status;
use halogen::testing::prelude::*;
use laravel::testing::TestRequest;
use laravel::testing::prelude::*;
use serde_json::Value;

use crate::support::{forge, staff};

fn contact(email: &str, timezone: Option<&str>) -> FormData<Contact> {
    FormData::new()
        .set(Contact::email, email)
        .set(Contact::timezone, timezone.map(str::to_owned))
}

#[laravel::test]
async fn an_editor_keeps_a_colleagues_contact_details_current(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let author = staff(Role::Author).await?;

    let shown = app
        .halogen()
        .tenant(&forge)
        .record_page::<ContactDetailsPage>(author.id)
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen();
    shown
        .component("Halogen/Pages/Show")
        .equals("page.submit", true)
        .equals("record.email", author.email.as_str())
        .equals("breadcrumbs.1.title", author.name.as_str());
    let labels: Vec<&str> = shown
        .prop("subNavigation")
        .and_then(|items| items.as_array())
        .expect("the member's sub-navigation")
        .iter()
        .filter_map(|item| item["label"].as_str())
        .collect();
    // The Access page is the admins'.
    assert_eq!(labels, ["View", "Edit", "Contact details"]);

    app.halogen()
        .tenant(&forge)
        .submit_record_page::<ContactDetailsPage>(author.id, contact("desk@theforge.dev", Some("Asia/Tokyo")))
        .acting_as_past_challenge(&editor)
        .follow_redirects()
        .await
        .assert_halogen()
        .component("Halogen/Pages/Show")
        .assert_notified(Status::Success, "Saved");
    let saved = User::find_or_fail(author.id).await?;
    assert_eq!(saved.email, "desk@theforge.dev");
    assert_eq!(saved.timezone.as_deref(), Some("Asia/Tokyo"));
    assert_eq!(saved.role, Role::Author, "the profile's other fields stay as they were");
    Ok(())
}

#[laravel::test]
async fn a_colleagues_address_is_refused(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let author = staff(Role::Author).await?;
    let colleague = staff(Role::Viewer).await?;

    app.halogen()
        .tenant(&forge)
        .submit_record_page::<ContactDetailsPage>(author.id, contact(&colleague.email, None))
        .acting_as_past_challenge(&editor)
        .submitted_from(&format!("/admin/forge/staff/{}/contact-details", author.id))
        .await
        .assert_redirect_back_with_errors(&["email"]);
    app.halogen()
        .tenant(&forge)
        .submit_record_page::<ContactDetailsPage>(author.id, contact(&colleague.email, None))
        .acting_as_past_challenge(&editor)
        .header("accept", "application/json")
        .await
        .assert_unprocessable()
        .assert_json_path("errors.email.0", "This email is already in use");
    // Their own address, unchanged, is no colleague's.
    app.halogen()
        .tenant(&forge)
        .submit_record_page::<ContactDetailsPage>(author.id, contact(&author.email, Some("Asia/Tokyo")))
        .acting_as_past_challenge(&editor)
        .await
        .assert_redirect();
    let kept = User::find_or_fail(author.id).await?;
    assert_eq!(
        (kept.email.as_str(), kept.timezone.as_deref()),
        (author.email.as_str(), Some("Asia/Tokyo"))
    );
    Ok(())
}

#[laravel::test]
async fn a_writer_changes_their_own_details_and_reaches_no_one_elses(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let author = staff(Role::Author).await?;
    let colleague = staff(Role::Author).await?;

    app.halogen()
        .tenant(&forge)
        .submit_record_page::<ContactDetailsPage>(author.id, contact("me@theforge.dev", Some("Europe/Berlin")))
        .acting_as_past_challenge(&author)
        .await
        .assert_redirect();
    assert_eq!(User::find_or_fail(author.id).await?.email, "me@theforge.dev");

    // A colleague's record is outside a writer's staff list, so it isn't there to open.
    app.halogen()
        .tenant(&forge)
        .record_page::<ContactDetailsPage>(colleague.id)
        .acting_as_past_challenge(&author)
        .await
        .assert_not_found();
    app.halogen()
        .tenant(&forge)
        .submit_record_page::<ContactDetailsPage>(colleague.id, contact("taken@theforge.dev", None))
        .acting_as_past_challenge(&author)
        .await
        .assert_not_found();
    assert_eq!(User::find_or_fail(colleague.id).await?.email, colleague.email);
    Ok(())
}

#[laravel::test]
async fn a_viewer_reads_the_details_and_a_moderator_opens_none(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let author = staff(Role::Author).await?;

    // A viewer reads them read-only, under the staff policy's reason, and can't save them.
    let viewer = staff(Role::Viewer).await?;
    app.halogen()
        .tenant(&forge)
        .record_page::<ContactDetailsPage>(author.id)
        .acting_as_past_challenge(&viewer)
        .await
        .assert_halogen()
        .missing("page.submit")
        .equals("page.submitDenial", "You can't edit staff");
    app.halogen()
        .tenant(&forge)
        .submit_record_page::<ContactDetailsPage>(author.id, contact("viewer@theforge.dev", None))
        .acting_as_past_challenge(&viewer)
        .await
        .assert_forbidden();

    let moderator = staff(Role::Moderator).await?;
    app.halogen()
        .tenant(&forge)
        .record_page::<ContactDetailsPage>(author.id)
        .acting_as_past_challenge(&moderator)
        .await
        .assert_forbidden();
    assert_eq!(User::find_or_fail(author.id).await?.email, author.email);
    Ok(())
}

/// The version of the record that `page` shows `user`: the form's `record.$version`.
async fn version_on(user: &User, page: TestRequest) -> String {
    page.acting_as_past_challenge(user)
        .await
        .assert_halogen()
        .prop("record.$version")
        .and_then(Value::as_str)
        .map(str::to_owned)
        .expect("the form's record has a version")
}

#[laravel::test]
async fn the_contact_details_and_the_profile_never_overwrite_each_others_saves(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let colleague = staff(Role::Editor).await?;
    let author = staff(Role::Author).await?;
    let page = format!("/admin/forge/staff/{}/contact-details", author.id);
    let opened = version_on(
        &editor,
        app.halogen()
            .tenant(&forge)
            .record_page::<ContactDetailsPage>(author.id),
    )
    .await;
    let profile = version_on(
        &colleague,
        app.halogen().tenant(&forge).edit::<StaffResource>(author.id),
    )
    .await;
    assert_eq!(opened, profile, "both pages show the record's one version");

    // A colleague moves the writer to another address on the profile first.
    app.halogen()
        .tenant(&forge)
        .update::<StaffResource>(
            author.id,
            FormData::new()
                .set(User::name, &author.name)
                .set(User::email, "moved@theforge.dev")
                .set(User::role, Role::Author)
                .version(profile),
        )
        .acting_as_past_challenge(&colleague)
        .await
        .assert_redirect();

    // The editor's save from the page that opened before writes nothing, and the page merges the address.
    let current = version_on(
        &editor,
        app.halogen()
            .tenant(&forge)
            .record_page::<ContactDetailsPage>(author.id),
    )
    .await;
    app.halogen()
        .tenant(&forge)
        .submit_record_page::<ContactDetailsPage>(
            author.id,
            contact("desk@theforge.dev", Some("Asia/Tokyo")).version(opened),
        )
        .acting_as_past_challenge(&editor)
        .from(&page)
        .follow_redirects()
        .await
        .assert_halogen()
        .component("Halogen/Pages/Show")
        .flash("conflict.version", current.as_str())
        .flash("conflict.theirs.email", "moved@theforge.dev")
        .missing_flash("toasts");
    let kept = User::find_or_fail(author.id).await?;
    assert_eq!(
        (kept.email.as_str(), kept.timezone.as_deref()),
        ("moved@theforge.dev", None)
    );

    // The merged save, from the current version, goes through, which leaves the profile opened before it stale.
    app.halogen()
        .tenant(&forge)
        .submit_record_page::<ContactDetailsPage>(
            author.id,
            contact("moved@theforge.dev", Some("Asia/Tokyo")).version(current.clone()),
        )
        .acting_as_past_challenge(&editor)
        .await
        .assert_redirect();
    assert_eq!(
        User::find_or_fail(author.id).await?.timezone.as_deref(),
        Some("Asia/Tokyo")
    );
    app.halogen()
        .tenant(&forge)
        .update::<StaffResource>(
            author.id,
            FormData::new()
                .set(User::name, "Renamed")
                .set(User::email, "moved@theforge.dev")
                .set(User::role, Role::Author)
                .version(current),
        )
        .acting_as_past_challenge(&colleague)
        .from(&app.halogen().tenant(&forge).edit_url::<StaffResource>(author.id))
        .follow_redirects()
        .await
        .assert_halogen()
        .flash("conflict.theirs.timezone", "Asia/Tokyo");
    assert_eq!(User::find_or_fail(author.id).await?.name, author.name);
    Ok(())
}
