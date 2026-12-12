//! The mailing list as a workbook, for the newsletter's mailing service: a workbook can't stream, so
//! the export runs over a queue batch, and the file reaches only the member of the team who asked for
//! it, on the panel's private disk, for the panel's two days of retention, after which its link says
//! that it expired and the schedule's prune deletes it.

use std::sync::Mutex;

use app::admin::resources::SubscriberResource;
use app::models::{Role, Subscriber};
use halogen::Notification;
use halogen::events::ExportDownloaded;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::stream::TryStreamExt;
use laravel::testing::prelude::*;
use laravel::{event, notification, queue, storage};

use crate::support::staff;
use crate::support::{ActingAsStaff, anvil, forge};

#[laravel::test]
async fn the_mailing_list_is_exported_over_a_queue_batch(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let queue = queue::fake();

    app.halogen()
        .tenant(&forge)
        .export::<SubscriberResource>()
        .acting_as_staff(&moderator)
        .follow_redirects()
        .await
        .assert_halogen()
        .component("Halogen/Resources/Index")
        .flash("toasts.0.title", "Export started")
        .flash(
            "toasts.0.body",
            "You'll get a notification with the file once it's ready.",
        )
        .flash("toasts.0.status", "info");
    app.job(queue.queued_export_plan::<SubscriberResource, _>())
        .await
        .assert_succeeded();
    queue.assert_export_queued::<SubscriberResource, _>(1);
    Ok(())
}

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
        .acting_as_staff(&moderator)
        .await
        .assert_redirect();

    let link = Mutex::new(String::new());
    notifications
        .assert_database_notification_sent::<Notification>(&moderator, |notification| {
            let action = &notification.actions[0];
            *link.lock().unwrap() = action.url.clone().unwrap_or_default();
            notification.title == "Export ready"
                && notification.body.as_deref() == Some("1 row exported.")
                && action.label == "Download"
                && action.should_open_url_in_new_tab
        })
        .assert_database_notification_not_sent::<Notification>(&colleague);
    let link = link.into_inner().unwrap();
    assert!(
        link.contains("/admin/forge/subscribers/exports/") && link.ends_with(".xlsx"),
        "{link}"
    );

    let file = app.get(link.as_str()).acting_as_staff(&moderator).await;
    file.assert_ok().assert_download("subscribers.xlsx").assert_header(
        "content-type",
        "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
    );
    assert!(file.text().starts_with("PK"), "a workbook is a zip archive");
    app.get(link.as_str())
        .acting_as_staff(&colleague)
        .await
        .assert_not_found();
    assert_security_event::<ExportDownloaded>(&events, |event| {
        event.resource == "subscribers"
            && event.actor == json!(moderator.id)
            && event.file.as_ref().is_some_and(|file| link.ends_with(file.as_str()))
    });
    events.assert_dispatched_times::<ExportDownloaded>(1);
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
        .acting_as_staff(&moderator)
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
        .acting_as_staff(&moderator)
        .await
        .assert_not_found();

    // Readers' addresses are private to the community team, which an author is no longer on.
    moderator.update().role(Role::Author).await?;
    app.get(link.as_str())
        .acting_as_staff(&moderator)
        .await
        .assert_not_found();
    app.get(through_posts.as_str())
        .acting_as_staff(&moderator)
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
        .acting_as_staff(&moderator)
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
        .acting_as_staff(&moderator)
        .await
        .assert_not_found();
    forge.users().detach(&moderator).await?;
    app.get(under_anvil.as_str())
        .acting_as_staff(&moderator)
        .await
        .assert_not_found();
    app.get(link.as_str())
        .acting_as_staff(&moderator)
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
        .acting_as_staff(&moderator)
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
    app.get(link.as_str()).acting_as_staff(&moderator).await.assert_ok();

    // Past its retention, the link says that the workbook expired, before the prune deletes it and after.
    app.travel(3.days());
    let expired =
        "This file expired after 2 days and is no longer kept. Run the export or the import again for a new one.";
    for _ in 0..2 {
        app.get(link.as_str())
            .acting_as_staff(&moderator)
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
        .acting_as_staff(&moderator)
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

    let file = app.get(link.as_str()).acting_as_staff(&moderator).await;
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

    // The selection's workbook goes over the queue, as the list's does.
    let queue = queue::fake();
    app.halogen()
        .tenant(&forge)
        .export_with::<SubscriberResource>(ExportChoice::new().keys([ann.id]))
        .acting_as_staff(&moderator)
        .await
        .assert_redirect();
    app.job(queue.queued_export_plan::<SubscriberResource, _>())
        .await
        .assert_succeeded();
    queue.assert_export_queued::<SubscriberResource, _>(1);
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
        .acting_as_staff(&editor)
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
        .acting_as_staff(&editor)
        .await
        .assert_forbidden();
    queue.assert_nothing_batched();

    app.halogen()
        .tenant(&forge)
        .index::<SubscriberResource>()
        .acting_as_staff(&admin)
        .await
        .assert_halogen()
        .load_table()
        .await
        .equals(&format!("bulkActions.{}.0", ann.id), "export");
    app.halogen()
        .tenant(&forge)
        .export::<SubscriberResource>()
        .acting_as_staff(&admin)
        .await
        .assert_redirect();
    app.job(queue.queued_export_plan::<SubscriberResource, _>())
        .await
        .assert_succeeded();
    queue.assert_export_queued::<SubscriberResource, _>(1);
    Ok(())
}

#[laravel::test]
async fn a_moderator_moved_to_the_editors_desk_before_the_plan_runs_exports_no_reader(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let local = storage::fake("local")?;
    let mut moderator = staff(Role::Moderator).await?;
    create!(Subscriber::factory() { email: "ann@example.com", first_name: "Ann" })
        .recycle(&forge)
        .await?;
    let queue = queue::fake();

    app.halogen()
        .tenant(&forge)
        .export::<SubscriberResource>()
        .acting_as_staff(&moderator)
        .await
        .assert_redirect();
    // An editor opens the readers' list but doesn't export it, so the plan reads no reader's key.
    moderator.update().role(Role::Editor).await?;
    app.job(queue.queued_export_plan::<SubscriberResource, _>())
        .await
        .assert_failed();
    queue.assert_nothing_batched();
    let files: Vec<String> = local.all_files("halogen-files").try_collect().await?;
    assert!(files.is_empty(), "{files:?}");
    Ok(())
}

#[laravel::test]
async fn a_plan_that_fails_tells_the_moderator_and_deletes_the_keys_it_froze(app: Application) -> laravel::Result<()> {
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
        .acting_as_staff(&moderator)
        .await
        .assert_redirect();
    let plan = queue.queued_export_plan::<SubscriberResource, _>();
    app.job(plan.clone()).await.assert_succeeded();
    let files: Vec<String> = local.all_files("halogen-files").try_collect().await?;
    assert!(files.iter().any(|file| file.ends_with(".keys")), "{files:?}");
    drop(queue);

    // The worker runs the plan again once the moderator moved to the editors' desk, and it fails for good.
    moderator.update().role(Role::Editor).await?;
    assert!(plan.dispatch_sync().await.is_err());
    notifications.assert_database_notification_sent::<Notification>(&moderator, |notification| {
        notification.title == "Export failed"
            && notification.body.as_deref() == Some("Something went wrong, so the file wasn't written. Try again.")
    });
    let files: Vec<String> = local.all_files("halogen-files").try_collect().await?;
    assert!(files.is_empty(), "the plan's ranges are deleted: {files:?}");
    Ok(())
}
