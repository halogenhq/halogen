//! The mailing list as a workbook, for the newsletter's mailing service: a workbook can't stream, so
//! the export runs over a queue batch, and the file reaches only the member of the team who asked for
//! it.

use std::sync::Mutex;

use app::admin::resources::SubscriberResource;
use app::models::{Role, Subscriber};
use halogen::Notification;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::{notification, queue};

use crate::support::staff;

#[laravel::test]
async fn the_mailing_list_is_exported_over_a_queue_batch(app: Application) -> laravel::Result<()> {
    let moderator = staff(Role::Moderator).await?;
    let queue = queue::fake();

    app.halogen()
        .export::<SubscriberResource>()
        .acting_as(&moderator)
        .follow_redirects()
        .await
        .assert_halogen()
        .component("Halogen/Resources/Index")
        .flash("toast.title", "Export started")
        .flash("toast.body", "You'll get a notification with the file once it's ready.")
        .flash("toast.status", "info");
    queue.assert_export_queued::<SubscriberResource, _>(1);
    Ok(())
}

#[laravel::test]
async fn only_the_member_who_exported_the_list_gets_its_workbook(app: Application) -> laravel::Result<()> {
    let moderator = staff(Role::Moderator).await?;
    let colleague = staff(Role::Moderator).await?;
    create!(Subscriber::factory() { email: "ann@example.com", first_name: "Ann" }).await?;
    let notifications = notification::fake();

    app.halogen()
        .export::<SubscriberResource>()
        .acting_as(&moderator)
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
        link.contains("/admin/subscribers/exports/") && link.ends_with(".xlsx"),
        "{link}"
    );

    let file = app.get(link.as_str()).acting_as(&moderator).await;
    file.assert_ok().assert_download("subscribers.xlsx").assert_header(
        "content-type",
        "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
    );
    assert!(file.text().starts_with("PK"), "a workbook is a zip archive");
    app.get(link.as_str()).acting_as(&colleague).await.assert_not_found();
    Ok(())
}
