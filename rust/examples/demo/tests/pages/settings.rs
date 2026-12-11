//! The Settings page (T34.1, T34.4): the publication's settings, a singular resource that
//! `#[halogen::page]` reads in `mount` and writes in `submit` under its policy, which viewers and
//! authors read without changing, with the tools in its header's menu, one without input and one with
//! a repeater that only admins run, and the test email beside the contact address, a form action that
//! sends from the address as the form holds it.

use app::admin::pages::{
    InviteStaff, InviteStaffInput, Invitee, PAGE_CACHE_GENERATION, PurgeCache, SendTestEmail, Settings, SettingsPage,
};
use app::models::{Role, Setting, User};
use halogen::Status;
use halogen::testing::prelude::*;
use laravel::auth::ResetPasswordEmail;
use laravel::cache;
use laravel::db::Json;
use laravel::mail::{self, Message};
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::json;

use crate::support::staff;
use crate::support::{ActingAsStaff, forge};

async fn publication() -> laravel::Result<Setting> {
    create!(Setting::factory() { tagline: "Software, written well." }).await
}

/// The names of the fields that a JSON response's errors name, in order.
#[track_caller]
fn error_names(response: &TestResponse) -> Vec<String> {
    response.assert_status(422);
    let errors = response.json()["errors"].clone();
    errors.as_object().expect("the errors").keys().cloned().collect()
}

fn settings(site_name: &str, structured_data: &str) -> FormData<Settings> {
    FormData::new()
        .set(Settings::site_name, site_name)
        .set(Settings::contact_email, "desk@example.com")
        .set(Settings::comments_enabled_by_default, true)
        .set(Settings::structured_data, Some(structured_data.to_owned()))
}

#[laravel::test]
async fn the_page_shows_the_publications_settings(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    publication().await?;
    let admin = staff(Role::Admin).await?;

    app.halogen()
        .tenant(&forge)
        .page::<SettingsPage>()
        .acting_as_staff(&admin)
        .await
        .assert_ok()
        .assert_halogen()
        .component("Halogen/Pages/Show")
        .equals("page.slug", "website/settings")
        .equals("page.title", "Settings")
        .equals("page.hasSubmit", true)
        .equals("page.form.components.0.component", "Section")
        .equals("page.form.components.0.inlineLabel", true)
        // A settings page reads down its headings, each beside its fields.
        .equals("page.form.components.0.aside", true)
        .equals("page.form.components.1.aside", true)
        .equals("page.form.components.0.children.0.name", "site_name")
        .missing("page.form.components.1.inlineLabel")
        .equals("page.form.components.1.children.0.name", "structured_data")
        .equals("page.form.components.1.children.0.component", "CodeEditor")
        .equals("page.form.components.1.children.0.language", "json")
        // The tools share one menu, the invitation first.
        .equals("page.headerActions.0.label", "Tools")
        .equals("page.headerActions.0.group.0.name", "invite-staff")
        .equals("page.headerActions.0.group.0.slideOver", true)
        .equals("page.headerActions.0.group.1.requiresConfirmation", true)
        .assert_page_action_enabled::<PurgeCache>()
        .assert_action_has_label::<PurgeCache>("Purge the website's cache")
        .assert_page_action_visible::<InviteStaff>()
        .missing("page.submitDenial")
        .equals("page.form.components.0.children.2.name", "contact_email")
        .equals(
            "page.form.components.0.children.2.hintActions.0.name",
            "send-test-email",
        )
        .equals("formActions.send-test-email", json!({}))
        .equals("record.site_name", "The Forge")
        .equals("record.tagline", "Software, written well.")
        .equals("record.structured_data", json!(null));
    Ok(())
}

#[laravel::test]
async fn the_page_leads_the_website_cluster_for_whom_it_lets_in(app: Application) -> laravel::Result<()> {
    publication().await?;
    let sidebar = async |role: Role| -> laravel::Result<String> {
        let page = app.get("/admin/forge").acting_as_staff(&staff(role).await?).await;
        Ok(page.assert_halogen().prop("panel.navigation").unwrap().to_string())
    };

    let navigation = sidebar(Role::Editor).await?;
    assert!(navigation.contains(r#""url":"/admin/forge/website""#), "{navigation}");
    assert!(navigation.contains(r#""label":"Administration""#), "{navigation}");
    assert!(!sidebar(Role::Moderator).await?.contains("/admin/forge/website"));
    app.get("/admin/forge/website")
        .acting_as_staff(&staff(Role::Author).await?)
        .await
        .assert_redirect_to("/admin/forge/website/settings");
    Ok(())
}

#[laravel::test]
async fn a_submit_saves_the_settings(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let setting = publication().await?;
    let editor = staff(Role::Editor).await?;
    let structured_data = r#"{"@type":"NewsMediaOrganization","name":"The Forge Weekly"}"#;

    app.halogen()
        .tenant(&forge)
        .submit::<SettingsPage>(settings("The Forge Weekly", structured_data))
        .acting_as_staff(&editor)
        .follow_redirects()
        .await
        .assert_halogen()
        .component("Halogen/Pages/Show")
        .assert_notified(Status::Success, "Saved.");
    app.assert_database_has(
        "settings",
        json!({ "id": setting.id, "site_name": "The Forge Weekly", "structured_data": structured_data }),
    )
    .await;
    Ok(())
}

#[laravel::test]
async fn an_invalid_submit_goes_back_with_the_errors(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let setting = publication().await?;
    let editor = staff(Role::Editor).await?;

    let refused = app
        .halogen()
        .tenant(&forge)
        .submit::<SettingsPage>(settings("", "{ not json"))
        .submitted_from(&app.halogen().tenant(&forge).page_url::<SettingsPage>())
        .acting_as_staff(&editor)
        .await;
    refused.assert_redirect_back_with_errors(&["site_name", "structured_data"]);
    // The errors show by their fields, without a toast.
    app.halogen()
        .tenant(&forge)
        .page::<SettingsPage>()
        .acting_as_staff(&editor)
        .with_cookies_from(&refused)
        .await
        .assert_halogen()
        .schema_page::<SettingsPage>()
        .assert_has_form_errors((Settings::site_name, Settings::structured_data))
        .assert_not_notified();
    app.assert_database_has("settings", json!({ "id": setting.id, "site_name": "The Forge" }))
        .await;
    Ok(())
}

#[laravel::test]
async fn a_precognition_request_validates_without_submitting(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let setting = publication().await?;
    let editor = staff(Role::Editor).await?;
    let precognition = |site_name: &str| {
        app.halogen()
            .tenant(&forge)
            .submit::<SettingsPage>(settings(site_name, "{}"))
            .acting_as_staff(&editor)
            .header("accept", "application/json")
            .header("precognition", "true")
    };

    precognition("The Anvil")
        .await
        .assert_no_content()
        .assert_header("precognition-success", "true");
    precognition("")
        .await
        .assert_status(422)
        .assert_header("precognition", "true");
    app.assert_database_has("settings", json!({ "id": setting.id, "site_name": "The Forge" }))
        .await;
    Ok(())
}

#[laravel::test]
async fn the_policy_guards_the_page_and_its_submit(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    publication().await?;
    for role in [Role::Contributor, Role::Moderator] {
        let user = staff(role).await?;
        app.halogen()
            .tenant(&forge)
            .page::<SettingsPage>()
            .acting_as_staff(&user)
            .await
            .assert_forbidden();
        app.halogen()
            .tenant(&forge)
            .submit::<SettingsPage>(settings("Nope", "{}"))
            .acting_as_staff(&user)
            .await
            .assert_forbidden();
    }

    // Viewers and authors read the settings, read-only under the reason, and change none: a submit
    // that the page doesn't offer them is refused with that reason, and the cache's purge shows
    // disabled with it, while the invitation, which only admins send, doesn't show.
    for role in [Role::Viewer, Role::Author] {
        let reader = staff(role).await?;
        app.halogen()
            .tenant(&forge)
            .page::<SettingsPage>()
            .acting_as_staff(&reader)
            .await
            .assert_ok()
            .assert_halogen()
            .missing("page.hasSubmit")
            .equals("page.submitDenial", "Only editors change the settings.")
            .equals("record.site_name", "The Forge")
            .assert_page_action_disabled::<PurgeCache>(Some("Only editors change the settings."))
            .assert_page_action_hidden::<InviteStaff>()
            .missing("formActions.send-test-email");
        app.halogen()
            .tenant(&forge)
            .submit::<SettingsPage>(settings("Nope", "{}"))
            .acting_as_staff(&reader)
            .await
            .assert_forbidden()
            .assert_see("Only editors change the settings.");
    }
    assert_eq!(Setting::current().await?.site_name, "The Forge");
    Ok(())
}

#[laravel::test]
async fn purging_the_cache_starts_a_new_generation_of_the_websites_pages(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    publication().await?;
    let editor = staff(Role::Editor).await?;
    let purge = || {
        app.halogen()
            .tenant(&forge)
            .call_page_action::<SettingsPage, PurgeCache>(())
            .acting_as_staff(&editor)
    };

    purge()
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "The website's cache was purged.");
    assert_eq!(cache::get::<i64>(PAGE_CACHE_GENERATION).await?, Some(1));
    purge().await.assert_redirect();
    assert_eq!(cache::get::<i64>(PAGE_CACHE_GENERATION).await?, Some(2));

    app.halogen()
        .tenant(&forge)
        .call_page_action::<SettingsPage, PurgeCache>(())
        .acting_as_staff(&staff(Role::Viewer).await?)
        .await
        .assert_forbidden();
    assert_eq!(cache::get::<i64>(PAGE_CACHE_GENERATION).await?, Some(2));
    Ok(())
}

#[laravel::test]
async fn a_test_email_goes_out_from_the_contact_address_before_it_is_saved(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    publication().await?;
    let editor = staff(Role::Editor).await?;
    let mail = mail::fake();
    let send = |from: &str| {
        app.halogen()
            .tenant(&forge)
            .call_page_form_action::<SettingsPage, SendTestEmail>(
                FormData::new()
                    .set(Settings::site_name, "The Forge")
                    .set(Settings::contact_email, from),
            )
            .acting_as_staff(&editor)
    };

    let refused = send("not an address").await;
    assert_eq!(error_names(&refused), ["contact_email"]);
    mail.assert_nothing_sent();

    send("desk@example.com")
        .await
        .assert_ok()
        .assert_json_path("notification.title", format!("Test email sent to {}.", editor.email))
        .assert_json_path("notification.status", "success");
    mail.assert_sent_where::<Message>(|sent| {
        sent.has_to(&editor.email) && sent.subject() == "A test email from The Forge"
    });
    assert_eq!(
        Setting::current().await?.contact_email,
        "newsroom@example.com",
        "the test writes no setting"
    );

    app.halogen()
        .tenant(&forge)
        .call_page_form_action::<SettingsPage, SendTestEmail>(
            FormData::new().set(Settings::contact_email, "desk@example.com"),
        )
        .acting_as_staff(&staff(Role::Viewer).await?)
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test]
async fn an_editor_sends_five_test_emails_an_hour(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    publication().await?;
    let editor = staff(Role::Editor).await?;
    let mail = mail::fake();
    let send = || {
        app.halogen()
            .tenant(&forge)
            .call_page_form_action::<SettingsPage, SendTestEmail>(
                FormData::new()
                    .set(Settings::site_name, "The Forge")
                    .set(Settings::contact_email, "desk@example.com"),
            )
            .acting_as_staff(&editor)
    };

    for _ in 0..5 {
        send().await.assert_ok();
    }
    send().await.assert_status(429).assert_header_present("retry-after");
    mail.assert_sent_times::<Message>(5);

    // The hour gives the attempts back one by one, every twelve minutes.
    app.travel(12.minutes());
    send().await.assert_ok();
    Ok(())
}

fn invitee(name: &str, email: &str, role: Role) -> Invitee {
    Invitee {
        name: name.into(),
        email: email.into(),
        role,
    }
}

fn invitation(staff: Vec<Invitee>) -> InviteStaffInput {
    InviteStaffInput { staff: Json(staff) }
}

#[laravel::test]
async fn an_admin_invites_staff_who_then_set_their_password(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    publication().await?;
    let admin = staff(Role::Admin).await?;
    let mail = mail::fake();

    app.halogen()
        .tenant(&forge)
        .call_page_action::<SettingsPage, InviteStaff>(invitation(vec![
            invitee("Hoa Nguyen", "Hoa@Example.com", Role::Author),
            invitee("Khoa Le", "khoa@example.com", Role::Moderator),
        ]))
        .acting_as_staff(&admin)
        .with_password_confirmed(&admin)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "2 colleagues invited.");
    let hoa = User::first_where(User::email.eq("hoa@example.com"))
        .await?
        .expect("invited");
    assert_eq!((hoa.role, hoa.email_verified_at), (Role::Author, None));
    let khoa = User::first_where(User::email.eq("khoa@example.com"))
        .await?
        .expect("invited");
    assert_eq!(khoa.role, Role::Moderator);
    let titles: Vec<i64> = khoa.publications().get().await?.iter().map(|title| title.id).collect();
    assert_eq!(titles, [forge.id], "the colleagues join the title that invites them");
    mail.assert_queued_times::<Message>(2);
    mail.assert_queued_where::<Message>(|queued| {
        queued.has_to("hoa@example.com")
            && queued
                .text()
                .is_some_and(|text| text.contains("/admin/forgot-password") && text.contains("as author"))
    });

    // The panel's password reset mails the invitee their link.
    app.post("/admin/forgot-password")
        .json(json!({ "email": "hoa@example.com" }))
        .submitted_from("/admin/forgot-password")
        .await
        .assert_redirect();
    mail.assert_queued_times::<ResetPasswordEmail>(1);
    Ok(())
}

#[laravel::test]
async fn each_invitee_is_validated_and_a_colleague_is_invited_once(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    publication().await?;
    let admin = staff(Role::Admin).await?;
    let colleague = staff(Role::Editor).await?;
    let invite = |staff: Vec<Invitee>| {
        app.halogen()
            .tenant(&forge)
            .call_page_action::<SettingsPage, InviteStaff>(invitation(staff))
            .acting_as_staff(&admin)
            .with_password_confirmed(&admin)
            .header("accept", "application/json")
    };
    let invited = async || User::query().count().await;

    let refused = invite(vec![
        invitee("Hoa", "hoa@example.com", Role::Author),
        invitee("", "not an address", Role::Author),
    ])
    .await;
    assert_eq!(error_names(&refused), ["staff.1.name", "staff.1.email"]);
    assert_eq!(invited().await?, 2);

    let taken = invite(vec![
        invitee("Hoa", "hoa@example.com", Role::Author),
        invitee("Hoa again", "HOA@example.com", Role::Author),
        invitee("Colleague", &colleague.email.to_uppercase(), Role::Editor),
    ])
    .await;
    assert_eq!(error_names(&taken), ["staff.1.email", "staff.2.email"]);
    assert_eq!(invited().await?, 2, "nobody is invited");

    assert_eq!(error_names(&invite(Vec::new()).await), ["staff"]);
    Ok(())
}

#[laravel::test]
async fn only_admins_invite_staff(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    publication().await?;
    let editor = staff(Role::Editor).await?;

    let page = app
        .halogen()
        .tenant(&forge)
        .page::<SettingsPage>()
        .acting_as_staff(&editor)
        .await
        .assert_halogen();
    page.assert_page_action_visible::<PurgeCache>()
        .assert_page_action_hidden::<InviteStaff>()
        .equals("formActions.send-test-email", json!({}));
    app.halogen()
        .tenant(&forge)
        .call_page_action::<SettingsPage, InviteStaff>(invitation(vec![invitee("Hoa", "hoa@example.com", Role::Admin)]))
        .acting_as_staff(&editor)
        .with_password_confirmed(&editor)
        .await
        .assert_forbidden();
    assert!(User::first_where(User::email.eq("hoa@example.com")).await?.is_none());
    Ok(())
}

#[laravel::test]
async fn inviting_staff_waits_for_the_admin_to_confirm_it_is_them(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    publication().await?;
    let admin = staff(Role::Admin).await?;

    let run = app
        .halogen()
        .tenant(&forge)
        .call_page_action::<SettingsPage, InviteStaff>(invitation(vec![invitee(
            "Hoa",
            "hoa@example.com",
            Role::Author,
        )]))
        .acting_as_staff(&admin)
        .header("x-inertia", "true")
        .header("referer", "http://localhost/admin/forge/website/settings")
        .await;
    run.assert_redirect_to("/admin/confirm-password");
    assert!(User::first_where(User::email.eq("hoa@example.com")).await?.is_none());
    app.get("/admin/confirm-password")
        .acting_as(&admin)
        .with_cookies_from(&run)
        .await
        .assert_halogen()
        .equals("cancelUrl", "http://localhost/admin/forge/website/settings");
    Ok(())
}
