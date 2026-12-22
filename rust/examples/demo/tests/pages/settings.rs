//! The Settings page (T34.1, T34.4, P66 T66.4): the publication's settings, a group of the Settings
//! plugin whose store the page reads and writes under its policy, which viewers and authors read
//! without changing, with the tools in its header's menu, one without input and one with a repeater
//! that only admins run, and the test email beside the contact address, a form action that sends from
//! the address as the form holds it. A submit saves in the panel's transaction, and a roles plugin's
//! hook answers the page's own submit check ahead of it.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use app::admin::pages::{
    InviteStaff, InviteStaffInput, Invitee, PAGE_CACHE_GENERATION, PurgeCache, RebuildSearchIndex, SendTestEmail,
    Settings, SettingsPage,
};
use app::admin::resources::PostResource;
use app::models::{DatabaseNotification, Post, Role, User};
use halogen::testing::ActivityEvent;
use halogen::testing::prelude::*;
use halogen::{Notification, Panel, PolicyAbility, Status};
use halogen_settings::Group;
use laravel::auth::ResetPasswordEmail;
use laravel::cache;
use laravel::db::Json;
use laravel::foundation::Providers;
use laravel::mail::{self, Message};
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;
use laravel::{notification, queue};
use serde_json::{Value, json};

use crate::support::{anvil, draft, forge, names, staff};

async fn publication() -> laravel::Result<()> {
    Settings {
        tagline: Some("Software, written well.".to_owned()),
        ..Settings::default()
    }
    .save()
    .await
}

async fn site_name() -> laravel::Result<String> {
    Ok(Settings::load().await?.site_name)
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
async fn an_invalid_submit_goes_back_with_the_errors(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    publication().await?;
    let editor = staff(Role::Editor).await?;

    let refused = app
        .halogen()
        .tenant(&forge)
        .submit::<SettingsPage>(settings("", "{ not json"))
        .submitted_from(&app.halogen().tenant(&forge).page_url::<SettingsPage>())
        .acting_as_past_challenge(&editor)
        .await;
    refused.assert_redirect_back_with_errors(&["site_name", "structured_data"]);
    // The errors show by their fields, without a toast.
    app.halogen()
        .tenant(&forge)
        .page::<SettingsPage>()
        .acting_as_past_challenge(&editor)
        .with_cookies_from(&refused)
        .await
        .assert_halogen()
        .schema_page::<SettingsPage>()
        .assert_has_form_errors((Settings::site_name, Settings::structured_data))
        .assert_not_notified();
    assert_eq!(site_name().await?, "The Forge");
    Ok(())
}

#[laravel::test]
async fn a_precognition_request_validates_without_submitting(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    publication().await?;
    let editor = staff(Role::Editor).await?;
    let precognition = |site_name: &str| {
        app.halogen()
            .tenant(&forge)
            .submit::<SettingsPage>(settings(site_name, "{}"))
            .acting_as_past_challenge(&editor)
            .precognitive()
    };

    precognition("The Anvil").await.assert_successful_precognition();
    precognition("")
        .await
        .assert_status(422)
        .assert_header("precognition", "true");
    assert_eq!(site_name().await?, "The Forge");
    Ok(())
}

#[laravel::test]
async fn a_save_that_another_overtook_writes_nothing_and_brings_theirs(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    publication().await?;
    let editor = staff(Role::Editor).await?;
    let url = app.halogen().tenant(&forge).page_url::<SettingsPage>();
    let open = || {
        app.halogen()
            .tenant(&forge)
            .page::<SettingsPage>()
            .acting_as_past_challenge(&editor)
    };
    let save = |site_name: &str, version: &Value| {
        app.halogen()
            .tenant(&forge)
            .submit::<SettingsPage>(settings(site_name, "{}").version(version.clone()))
            .acting_as_past_challenge(&editor)
            .from(&url)
    };
    let opened = open().await.assert_halogen().prop("record.version").cloned();
    let opened = opened.expect("the page's record has a version");

    save("The Anvil", &opened).await.assert_redirect_to(&url);
    let late = save("The Kiln", &opened).follow_redirects().await.assert_halogen();
    late.flash("conflict.theirs.site_name", "The Anvil")
        .missing_flash("toasts");
    // The page reads the group's row. The group's `load` would answer this test's second read from its first,
    // which the request's memo keeps for as long as the test runs.
    open().await.assert_halogen().equals("record.site_name", "The Anvil");

    // The merged save carries the version that the conflict brought.
    let current = &late.page().flash["conflict"]["version"];
    save("The Kiln", current).await.assert_redirect_to(&url);
    open().await.assert_halogen().equals("record.site_name", "The Kiln");
    Ok(())
}

/// The admin panel's `database_transactions` runs its pages' writes in a transaction, as its
/// resources' writes: the submit's update joins one that the panel opened.
#[laravel::test]
async fn a_submit_saves_in_the_panels_transaction(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    publication().await?;
    let editor = staff(Role::Editor).await?;
    let joined = Arc::new(AtomicUsize::new(0));
    let counted = Arc::clone(&joined);
    laravel::db::listen(move |query| {
        let sql = query.sql.to_lowercase().replace(['"', '`'], "");
        if query.joined_transaction && sql.starts_with("update") && names(&sql, "halogen_settings") {
            counted.fetch_add(1, Ordering::SeqCst);
        }
    });

    app.halogen()
        .tenant(&forge)
        .submit::<SettingsPage>(settings("The Anvil", "{}"))
        .acting_as_past_challenge(&editor)
        .await
        .assert_redirect();
    assert_eq!(site_name().await?, "The Anvil");
    assert_eq!(joined.load(Ordering::SeqCst), 1);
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
            .acting_as_past_challenge(&user)
            .await
            .assert_forbidden();
        app.halogen()
            .tenant(&forge)
            .submit::<SettingsPage>(settings("Nope", "{}"))
            .acting_as_past_challenge(&user)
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
            .acting_as_past_challenge(&reader)
            .await
            .assert_ok()
            .assert_halogen()
            .missing("page.submit")
            .equals("page.submitDenial", "Only editors change the settings.")
            .equals("record.site_name", "The Forge")
            .assert_page_action_disabled::<PurgeCache>(Some("Only editors change the settings."))
            .assert_page_action_hidden::<InviteStaff>()
            .missing("formActions.send-test-email");
        app.halogen()
            .tenant(&forge)
            .submit::<SettingsPage>(settings("Nope", "{}"))
            .acting_as_past_challenge(&reader)
            .await
            .assert_forbidden()
            .assert_see("Only editors change the settings.");
    }
    assert_eq!(site_name().await?, "The Forge");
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
            .acting_as_past_challenge(&editor)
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
        .acting_as_past_challenge(&staff(Role::Viewer).await?)
        .await
        .assert_forbidden();
    assert_eq!(cache::get::<i64>(PAGE_CACHE_GENERATION).await?, Some(2));
    Ok(())
}

/// Rebuilding the search index runs from the page's header on the search queue, as one job on no record that puts
/// every post of the title back, and none of its sister title's, then tells the editor how many it holds. The page
/// follows the run while it goes, and a second rebuild meanwhile is refused.
#[laravel::test]
async fn the_search_index_is_rebuilt_on_the_queue_for_the_titles_posts(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    publication().await?;
    let editor = staff(Role::Editor).await?;
    let posts = [draft(&editor, "One").await?, draft(&editor, "Two").await?];
    let elsewhere = create!(Post::factory() { title: "Elsewhere" })
        .recycle(&anvil().await?)
        .await?;
    let queue = queue::fake();
    let notifications = notification::fake();
    let rebuild = || {
        app.halogen()
            .tenant(&forge)
            .call_page_action::<SettingsPage, RebuildSearchIndex>(())
            .acting_as_past_challenge(&editor)
            .follow_redirects()
    };

    rebuild()
        .await
        .assert_halogen()
        .assert_notified(Status::Info, "Rebuild the search index is running in the background.")
        .equals("queuedRuns.0.label", "Rebuild the search index")
        .equals("queuedRuns.0.records", 0);
    rebuild()
        .await
        .assert_halogen()
        .assert_notified(Status::Warning, "Rebuild the search index is running already.");
    assert_eq!(queue.batches().len(), 1, "the refused rebuild queues nothing");
    assert_eq!(queue.batches()[0].queue(), Some("search"));

    let (jobs, finished) = queue.queued_page_run::<SettingsPage, DatabaseNotification>();
    for job in jobs {
        app.job(job).await.assert_succeeded();
    }
    app.callback(finished).finally().await?;
    let panel = app.halogen().tenant(&forge);
    for post in &posts {
        panel
            .assert_activity_logged::<PostResource>(&post.id, |entry| {
                entry.event == ActivityEvent::Action("reindexed".into())
            })
            .await;
    }
    panel.assert_activity_not_logged::<PostResource>(&elsewhere.id).await;
    notifications.assert_database_notification_sent::<Notification>(&editor, |notification| {
        notification.title == "The search index holds the title's 2 posts." && notification.status == Status::Success
    });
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
            .acting_as_past_challenge(&editor)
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
        Settings::load().await?.contact_email,
        "newsroom@example.com",
        "the test writes no setting"
    );

    app.halogen()
        .tenant(&forge)
        .call_page_form_action::<SettingsPage, SendTestEmail>(
            FormData::new().set(Settings::contact_email, "desk@example.com"),
        )
        .acting_as_past_challenge(&staff(Role::Viewer).await?)
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test]
async fn a_mail_and_a_job_read_in_the_language_of_the_editor_who_sends_them(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    publication().await?;
    let minh = create!(User::factory().has(User::publications, &forge).editor() { locale: "vi" }).await?;
    draft(&minh, "One").await?;
    let (mail, queue, notifications) = (mail::fake(), queue::fake(), notification::fake());
    let panel = app.halogen().tenant(&forge);

    panel
        .call_page_form_action::<SettingsPage, SendTestEmail>(
            FormData::new()
                .set(Settings::site_name, "The Forge")
                .set(Settings::contact_email, "desk@example.com"),
        )
        .acting_as_past_challenge(&minh)
        .await
        .assert_ok();
    mail.assert_sent_where::<Message>(|sent| sent.subject() == "Email thử từ The Forge");

    panel
        .call_page_action::<SettingsPage, RebuildSearchIndex>(())
        .acting_as_past_challenge(&minh)
        .await;
    let (jobs, finished) = queue.queued_page_run::<SettingsPage, DatabaseNotification>();
    for job in jobs {
        app.job(job).await.assert_succeeded();
    }
    app.callback(finished).finally().await?;
    notifications.assert_database_notification_sent::<Notification>(&minh, |notification| {
        notification.title == "Chỉ mục tìm kiếm có 1 bài viết của ấn phẩm."
    });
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
            .acting_as_past_challenge(&editor)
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
        .acting_as_past_challenge(&admin)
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
                .is_some_and(|text| text.contains("/admin/forgot-password") && text.contains("as Author"))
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
            .acting_as_past_challenge(&admin)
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
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen();
    page.assert_page_action_visible::<PurgeCache>()
        .assert_page_action_hidden::<InviteStaff>()
        .equals("formActions.send-test-email", json!({}));
    app.halogen()
        .tenant(&forge)
        .call_page_action::<SettingsPage, InviteStaff>(invitation(vec![invitee("Hoa", "hoa@example.com", Role::Admin)]))
        .acting_as_past_challenge(&editor)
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
        .acting_as_past_challenge(&admin)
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

/// Lets the authors save the settings and keeps the editors from it, against the page's own `authorize_submit`.
async fn grants(user: &User, ability: PolicyAbility) -> laravel::Result<Option<bool>> {
    Ok((ability.name() == "SettingsPage::authorize_submit").then_some(user.role == Role::Author))
}

fn granting() -> Application {
    app::testing::configure()
        .with_providers(|providers| {
            *providers = Providers::default();
            providers.add(app::admin::panel().authorize_with(grants));
            providers.add(app::write::panel());
        })
        .create()
}

#[laravel::test(app = granting)]
async fn a_hook_answers_the_pages_own_submit_check(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    publication().await?;
    let (author, editor) = (staff(Role::Author).await?, staff(Role::Editor).await?);

    app.halogen()
        .tenant(&forge)
        .submit::<SettingsPage>(settings("The Anvil", "{}"))
        .acting_as_past_challenge(&author)
        .await
        .assert_redirect();
    assert_eq!(site_name().await?, "The Anvil");
    app.halogen()
        .tenant(&forge)
        .submit::<SettingsPage>(settings("The Kiln", "{}"))
        .acting_as_past_challenge(&editor)
        .await
        .assert_forbidden();
    assert_eq!(site_name().await?, "The Anvil");

    let panel = laravel::resolve::<Panel<User>>().await?;
    let submit = panel
        .abilities()
        .into_iter()
        .find(|ability| ability.ability().name() == "SettingsPage::authorize_submit")
        .expect("the page lists its own submit check");
    assert_eq!(submit.label(), "Settings");
    assert!(!submit.ability().takes_record());
    Ok(())
}
