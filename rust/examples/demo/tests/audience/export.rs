//! The mailing list as a workbook, for the newsletter's mailing service: a workbook can't stream, so
//! the export runs over a queue batch, and the file reaches only the member of the team who asked for
//! it, on the panel's private disk, for the panel's two days of retention, after which its link says
//! that it expired and the schedule's prune deletes it. A second click on Export starts no second
//! workbook.

use std::sync::Mutex;

use app::admin::resources::{PostResource, SubscriberExportOptions, SubscriberResource};
use app::models::{Role, Subscriber};
use halogen::Notification;
use halogen::events::ExportDownloaded;
use halogen::export::ExportJobs;
use halogen::testing::prelude::*;
use halogen::testing::{ExportChoice, assert_security_event};
use laravel::model::create;
use laravel::queue::Job;
use laravel::stream::TryStreamExt;
use laravel::testing::prelude::*;
use laravel::{event, notification, queue, storage};

use crate::support::{anvil, forge, staff};

#[laravel::test]
async fn only_the_member_who_exported_the_list_gets_its_workbook(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let colleague = staff(Role::Moderator).await?;
    create!(Subscriber::factory() { email: "ann@example.com", first_name: "Ann" })
        .recycle(&forge)
        .await?;
    let notifications = notification::fake();
    let events = event::fake();

    app.halogen()
        .tenant(&forge)
        .export::<SubscriberResource>()
        .acting_as_past_challenge(&moderator)
        .await
        .assert_redirect();

    let link = Mutex::new(String::new());
    notifications
        .assert_database_notification_sent::<Notification>(&moderator, |notification| {
            let action = &notification.actions[0];
            *link.lock().unwrap() = action.url.clone().unwrap_or_default();
            notification.title == "Export ready"
                && notification.body.as_deref() == Some("1 row exported")
                && action.label == "Download"
                && action.open_url_in_new_tab
        })
        .assert_database_notification_not_sent::<Notification>(&colleague);
    let link = link.into_inner().unwrap();
    assert!(
        link.contains("/admin/forge/subscribers/exports/") && link.ends_with(".xlsx"),
        "{link}"
    );

    let file = app.get(link.as_str()).acting_as_past_challenge(&moderator).await;
    file.assert_ok().assert_download("subscribers.xlsx").assert_header(
        "content-type",
        "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
    );
    assert!(file.text().starts_with("PK"), "a workbook is a zip archive");
    // A download that stops halfway goes on from where it stopped.
    let rest = app
        .get(link.as_str())
        .acting_as_past_challenge(&moderator)
        .header("range", "bytes=0-1")
        .await;
    rest.assert_status(206).assert_download("subscribers.xlsx");
    assert_eq!(rest.text(), "PK");
    app.get(link.as_str())
        .acting_as_past_challenge(&colleague)
        .await
        .assert_not_found();
    assert_security_event::<ExportDownloaded>(&events, |event| {
        event.resource == "subscribers"
            && event.actor == json!(moderator.id)
            && event.file.as_ref().is_some_and(|file| link.ends_with(file.as_str()))
    });
    events.assert_dispatched_times::<ExportDownloaded>(2);
    Ok(())
}

#[laravel::test]
async fn a_member_moved_off_the_audience_cannot_reach_the_workbook_through_another_list(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let mut moderator = staff(Role::Moderator).await?;
    create!(Subscriber::factory() { email: "ann@example.com", first_name: "Ann" })
        .recycle(&forge)
        .await?;
    let notifications = notification::fake();

    app.halogen()
        .tenant(&forge)
        .export::<SubscriberResource>()
        .acting_as_past_challenge(&moderator)
        .await
        .assert_redirect();
    let link = Mutex::new(String::new());
    notifications.assert_database_notification_sent::<Notification>(&moderator, |notification| {
        *link.lock().unwrap() = notification.actions[0].url.clone().unwrap_or_default();
        true
    });
    let link = link.into_inner().unwrap();
    // The posts list, which every member of the team may open, under the workbook's name.
    let through_posts = link.replace("/admin/forge/subscribers/", "/admin/forge/posts/");
    assert_ne!(link, through_posts);
    app.get(through_posts.as_str())
        .acting_as_past_challenge(&moderator)
        .await
        .assert_not_found();

    // Readers' addresses are private to the community team, which an author is no longer on.
    moderator.update().role(Role::Author).await?;
    app.get(link.as_str())
        .acting_as_past_challenge(&moderator)
        .await
        .assert_not_found();
    app.get(through_posts.as_str())
        .acting_as_past_challenge(&moderator)
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn a_member_who_left_a_title_cannot_reach_its_workbook_under_another(app: Application) -> laravel::Result<()> {
    let (forge, anvil) = (forge().await?, anvil().await?);
    let moderator = staff(Role::Moderator).await?;
    anvil.users().attach(&moderator).await?;
    create!(Subscriber::factory() { email: "ann@example.com", first_name: "Ann" })
        .recycle(&forge)
        .await?;
    let notifications = notification::fake();

    app.halogen()
        .tenant(&forge)
        .export::<SubscriberResource>()
        .acting_as_past_challenge(&moderator)
        .await
        .assert_redirect();
    let link = Mutex::new(String::new());
    notifications.assert_database_notification_sent::<Notification>(&moderator, |notification| {
        *link.lock().unwrap() = notification.actions[0].url.clone().unwrap_or_default();
        true
    });
    let link = link.into_inner().unwrap();
    // The Forge's readers' addresses stay with The Forge, even for a moderator who still works for The Anvil.
    let under_anvil = link.replace("/admin/forge/", "/admin/anvil/");
    assert_ne!(link, under_anvil);
    app.get(under_anvil.as_str())
        .acting_as_past_challenge(&moderator)
        .await
        .assert_not_found();
    forge.users().detach(&moderator).await?;
    app.get(under_anvil.as_str())
        .acting_as_past_challenge(&moderator)
        .await
        .assert_not_found();
    app.get(link.as_str())
        .acting_as_past_challenge(&moderator)
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn a_workbook_expires_and_leaves_the_private_disk_after_two_days(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let local = storage::fake("local")?;
    let moderator = staff(Role::Moderator).await?;
    create!(Subscriber::factory() { email: "ann@example.com", first_name: "Ann" })
        .recycle(&forge)
        .await?;
    let notifications = notification::fake();

    app.halogen()
        .tenant(&forge)
        .export::<SubscriberResource>()
        .acting_as_past_challenge(&moderator)
        .await
        .assert_redirect();
    let link = Mutex::new(String::new());
    notifications.assert_database_notification_sent::<Notification>(&moderator, |notification| {
        *link.lock().unwrap() = notification.actions[0].url.clone().unwrap_or_default();
        true
    });
    let link = link.into_inner().unwrap();
    let files: Vec<String> = local.all_files("halogen-files").try_collect().await?;
    assert_eq!(
        files.len(),
        1,
        "the workbook alone, once the batch deleted its rows: {files:?}"
    );

    app.travel(1.day());
    app.command("halogen:prune").await.assert_successful();
    app.get(link.as_str())
        .acting_as_past_challenge(&moderator)
        .await
        .assert_ok();

    // Past its retention, the link says that the workbook expired, before the prune deletes it and after.
    app.travel(3.days());
    let expired = "Files are kept for 2 days. Run it again for a new one.";
    for _ in 0..2 {
        app.get(link.as_str())
            .acting_as_past_challenge(&moderator)
            .await
            .assert_status(410)
            .assert_halogen()
            .component("Halogen/Error")
            .equals("error.message", expired);
        app.command("halogen:prune").await.assert_successful();
    }
    local.assert_missing(&files[0]).await;
    Ok(())
}

#[laravel::test]
async fn a_workbook_too_large_to_read_at_once_streams_to_the_member(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let local = storage::fake("local")?;
    let moderator = staff(Role::Moderator).await?;
    create!(Subscriber::factory() { email: "ann@example.com", first_name: "Ann" })
        .recycle(&forge)
        .await?;
    let notifications = notification::fake();

    app.halogen()
        .tenant(&forge)
        .export::<SubscriberResource>()
        .acting_as_past_challenge(&moderator)
        .await
        .assert_redirect();
    let link = Mutex::new(String::new());
    notifications.assert_database_notification_sent::<Notification>(&moderator, |notification| {
        *link.lock().unwrap() = notification.actions[0].url.clone().unwrap_or_default();
        true
    });
    let link = link.into_inner().unwrap();
    // The workbook of a mailing list of many thousands of readers is larger than a disk reads whole.
    let files: Vec<String> = local.all_files("halogen-files").try_collect().await?;
    let bytes = 9 * 1024 * 1024;
    local.put(&files[0], vec![b'P'; bytes]).await?;

    let file = app.get(link.as_str()).acting_as_past_challenge(&moderator).await;
    file.assert_ok().assert_download("subscribers.xlsx");
    assert_eq!(file.text().len(), bytes);
    Ok(())
}

#[laravel::test]
async fn a_sponsors_report_holds_the_readers_selected_for_it_alone(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let ann = create!(Subscriber::factory() { email: "ann@example.com", first_name: "Ann" })
        .recycle(&forge)
        .await?;
    create!(Subscriber::factory() { email: "bao@example.com", first_name: "Bao" })
        .recycle(&forge)
        .await?;
    let chi = create!(Subscriber::factory() { email: "chi@example.com", first_name: "Chi" })
        .recycle(&forge)
        .await?;

    let choice = ExportChoice::new().columns(["email"]).keys([ann.id, chi.id]);
    let rows = app
        .halogen()
        .tenant(&forge)
        .export_rows_with::<SubscriberResource>(&moderator, choice)
        .await?;
    assert_eq!(rows, [["Email"], ["ann@example.com"], ["chi@example.com"]]);

    // A sponsor reads who gets the edition, and not how to write to them.
    let masked = || {
        ExportChoice::new()
            .columns(["email"])
            .keys([ann.id, chi.id])
            .options(SubscriberExportOptions { mask_addresses: true })
    };
    let rows = app
        .halogen()
        .tenant(&forge)
        .export_rows_with::<SubscriberResource>(&moderator, masked())
        .await?;
    assert_eq!(rows, [["Email"], ["a•••@example.com"], ["c•••@example.com"]]);

    // The selection's workbook goes over the queue, as the list's does.
    let queue = queue::fake();
    app.halogen()
        .tenant(&forge)
        .export_with::<SubscriberResource>(ExportChoice::new().keys([ann.id]))
        .acting_as_past_challenge(&moderator)
        .await
        .assert_redirect();
    app.job(queue.queued_export_plan::<SubscriberResource, _>())
        .await
        .assert_succeeded();
    queue.assert_export_queued::<SubscriberResource, _>(1);
    Ok(())
}

#[laravel::test]
async fn a_sponsors_workbook_hides_the_addresses_as_its_file_does(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    create!(Subscriber::factory() { email: "ann@example.com", first_name: "Ann" })
        .recycle(&forge)
        .await?;
    let local = storage::fake("local")?;
    let queue = queue::fake();

    let choice = ExportChoice::new()
        .columns(["email"])
        .options(SubscriberExportOptions { mask_addresses: true });
    app.halogen()
        .tenant(&forge)
        .export_with::<SubscriberResource>(choice)
        .acting_as_past_challenge(&moderator)
        .await
        .assert_redirect();
    app.job(queue.queued_export_plan::<SubscriberResource, _>())
        .await
        .assert_succeeded();
    let (jobs, _) = queue.queued_export::<SubscriberResource, _>();
    for job in jobs {
        app.job(job).await.assert_succeeded();
    }

    let files: Vec<String> = local.all_files("halogen-files").try_collect().await?;
    let part = files
        .iter()
        .find(|file| file.ends_with(".part"))
        .expect("the job's rows");
    let rows = local.get(part).await?;
    assert_eq!(String::from_utf8_lossy(&rows), "[\"a•••@example.com\"]\n");
    Ok(())
}

#[laravel::test]
async fn only_admins_and_moderators_export_the_mailing_list(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let admin = staff(Role::Admin).await?;
    let ann = create!(Subscriber::factory() { email: "ann@example.com", first_name: "Ann" })
        .recycle(&forge)
        .await?;
    let queue = queue::fake();

    // An editor helps the community team with the readers, whose list they open but don't export.
    app.halogen()
        .tenant(&forge)
        .index::<SubscriberResource>()
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen()
        .load_table()
        .await
        .equals(
            &format!("bulkActions.{}", ann.id),
            json!(["unsubscribe-selected", "email-selected-subscribers", "delete"]),
        );
    app.halogen()
        .tenant(&forge)
        .export_with::<SubscriberResource>(ExportChoice::new().keys([ann.id]))
        .acting_as_past_challenge(&editor)
        .await
        .assert_forbidden();
    queue.assert_nothing_batched();

    app.halogen()
        .tenant(&forge)
        .index::<SubscriberResource>()
        .acting_as_past_challenge(&admin)
        .await
        .assert_halogen()
        .load_table()
        .await
        .equals(&format!("bulkActions.{}.0", ann.id), "export");
    app.halogen()
        .tenant(&forge)
        .export::<SubscriberResource>()
        .acting_as_past_challenge(&admin)
        .await
        .assert_redirect();
    app.job(queue.queued_export_plan::<SubscriberResource, _>())
        .await
        .assert_succeeded();
    queue.assert_export_queued::<SubscriberResource, _>(1);
    Ok(())
}

#[laravel::test]
async fn a_plan_that_fails_tells_the_moderator(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let local = storage::fake("local")?;
    let mut moderator = staff(Role::Moderator).await?;
    create!(Subscriber::factory() { email: "ann@example.com", first_name: "Ann" })
        .recycle(&forge)
        .await?;
    let notifications = notification::fake();
    let queue = queue::fake();

    app.halogen()
        .tenant(&forge)
        .export::<SubscriberResource>()
        .acting_as_past_challenge(&moderator)
        .await
        .assert_redirect();
    let plan = queue.queued_export_plan::<SubscriberResource, _>();
    drop(queue);

    // The moderator moved to the editors' desk before the worker runs the plan.
    moderator.update().role(Role::Editor).await?;
    assert!(plan.dispatch_sync().await.is_err());
    notifications.assert_database_notification_sent::<Notification>(&moderator, |notification| {
        notification.title == "Export failed"
            && notification.body.as_deref() == Some("Something went wrong. Try again.")
    });
    let files: Vec<String> = local.all_files("halogen-files").try_collect().await?;
    assert!(files.is_empty(), "{files:?}");
    app.halogen()
        .tenant(&forge)
        .index::<PostResource>()
        .acting_as_past_challenge(&moderator)
        .await
        .assert_halogen()
        .equals("queuedRuns.0.notification.title", "Export failed")
        .equals("queuedRuns.0.notification.status", "danger");
    Ok(())
}

/// A worker that is killed counts as a failed try, as one whose disk is away does.
#[laravel::test]
async fn an_export_outlives_the_tries_that_fail_and_tells_its_user_once(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let local = storage::fake("local")?;
    let moderator = staff(Role::Moderator).await?;
    create!(Subscriber::factory() { email: "ann@example.com", first_name: "Ann" })
        .recycle(&forge)
        .await?;
    let notifications = notification::fake();
    let queue = queue::fake();
    app.halogen()
        .tenant(&forge)
        .export::<SubscriberResource>()
        .acting_as_past_challenge(&moderator)
        .await
        .assert_redirect();
    let stored = async |suffix: &str| -> laravel::Result<String> {
        let files: Vec<String> = local.all_files("halogen-files").try_collect().await?;
        Ok(files
            .into_iter()
            .find(|file| file.ends_with(suffix))
            .unwrap_or_else(|| panic!("the files disk holds no {suffix}")))
    };

    // A plan that is handed out again queues no second batch.
    let plan = queue.queued_export_plan::<SubscriberResource, _>();
    for attempt in [1, 2] {
        app.job(plan.clone()).attempt(attempt).await.assert_succeeded();
    }
    queue.assert_batch_count(1);
    let (jobs, finished) = queue.queued_export::<SubscriberResource, _>();
    let keys = stored(".keys").await?;
    let frozen = local.get(&keys).await?;
    local.delete(&keys).await?;
    app.job(jobs[0].clone()).await.assert_failed();
    local.put(&keys, frozen).await?;
    app.job(jobs[0].clone()).attempt(2).await.assert_succeeded();

    app.callback(finished.clone()).then().await?;
    let finish = queue.queued_export_finish::<SubscriberResource, _>();
    let part = stored(".part").await?;
    let rows = local.get(&part).await?;
    local.delete(&part).await?;
    app.job(finish.clone()).await.assert_failed();
    local.put(&part, rows).await?;
    app.job(finish.clone()).attempt(2).await.assert_succeeded();

    // The queue hands the last job out again, and one that failed for good before it.
    app.job(finish).attempt(3).await.assert_succeeded();
    app.callback(finished)
        .catch(laravel::Error::msg("a range failed"))
        .await?;
    app.job(queue.queued_export_finish::<SubscriberResource, _>())
        .await
        .assert_succeeded();
    notifications
        .assert_sent_times::<Notification>(1)
        .assert_database_notification_sent::<Notification>(&moderator, |notification| {
            notification.title == "Export ready"
        });
    let files: Vec<String> = local.all_files("halogen-files").try_collect().await?;
    assert!(matches!(&files[..], [file] if file.ends_with(".xlsx")), "{files:?}");

    fn tries<J: Job>() -> Option<u32> {
        J::options().tries
    }
    assert_eq!(tries::<<SubscriberResource as ExportJobs>::Plan>(), Some(3));
    assert_eq!(tries::<<SubscriberResource as ExportJobs>::Chunk>(), Some(3));
    assert_eq!(tries::<<SubscriberResource as ExportJobs>::Finish>(), Some(3));

    Ok(())
}

/// The moderator goes on with the posts while the workbook is written, and downloads it from there.
#[laravel::test]
async fn an_exported_workbook_is_downloaded_from_any_page_for_a_minute(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    storage::fake("local")?;
    let moderator = staff(Role::Moderator).await?;
    create!(Subscriber::factory() { email: "ann@example.com", first_name: "Ann" })
        .recycle(&forge)
        .await?;
    app.freeze_time();
    app.halogen()
        .tenant(&forge)
        .export::<SubscriberResource>()
        .acting_as_past_challenge(&moderator)
        .await
        .assert_redirect();
    let posts = || {
        app.halogen()
            .tenant(&forge)
            .index::<PostResource>()
            .acting_as_past_challenge(&moderator)
    };

    let page = posts().await.assert_halogen();
    page.equals("queuedRuns.0.label", "Export Subscribers")
        .equals("queuedRuns.0.notification.title", "Export ready")
        .equals("queuedRuns.0.notification.actions.0.label", "Download");
    let link = page
        .prop("queuedRuns.0.notification.actions.0.url")
        .and_then(serde_json::Value::as_str)
        .expect("the workbook's link");
    app.get(link)
        .acting_as_past_challenge(&moderator)
        .await
        .assert_ok()
        .assert_download("subscribers.xlsx");

    app.travel(59.seconds());
    posts()
        .await
        .assert_halogen()
        .equals("queuedRuns.0.id", page.prop("queuedRuns.0.id"));
    app.travel(2.seconds());
    posts()
        .await
        .assert_halogen()
        .equals("queuedRuns", serde_json::json!([]));
    Ok(())
}

#[laravel::test]
async fn a_second_click_on_export_starts_no_second_workbook(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;
    let queue = queue::fake();
    let export = || {
        app.halogen()
            .tenant(&forge)
            .export::<SubscriberResource>()
            .acting_as_past_challenge(&admin)
            .from("/admin/forge/subscribers")
            .follow_redirects()
    };
    let plans = || queue.pushed::<<SubscriberResource as ExportJobs>::Plan>().len();

    for _ in 0..2 {
        export()
            .await
            .assert_halogen()
            .assert_not_notified()
            .equals("queuedRuns.0.label", "Export Subscribers")
            .equals("queuedRuns.0.records", 0)
            .equals("queuedRuns.0.isWaiting", true)
            .missing("queuedRuns.0.progress")
            .missing("queuedRuns.0.cancelUrl")
            .missing("queuedRuns.0.notification")
            .missing("queuedRuns.1");
    }
    assert_eq!(plans(), 1);

    // A while later, the same list exports again.
    app.travel(1.minute());
    export()
        .await
        .assert_halogen()
        .equals("queuedRuns.1.label", "Export Subscribers");
    assert_eq!(plans(), 2);
    Ok(())
}
