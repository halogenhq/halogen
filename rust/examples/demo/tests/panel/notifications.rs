//! The bell (P13), for every staff member: the unread count, the drawer's pages, and the endpoints
//! that mark, remove and clear their notifications; a failing store, which is reported and hides the
//! bell while every page renders as it would without it; and the notifications table that
//! `halogen:install --notifications` writes, with the `halogen::Database` channel's sends. Who gets
//! which notification is tested where the notification is sent.

use app::models::{DatabaseNotification, Role, User};
use halogen::schema::{self, Status};
use halogen::testing::prelude::*;
use halogen::{Database, DatabaseNotificationStore, NotifiableKey, Notification, NotificationAction};
use laravel::db::QueryError;
use laravel::notification::{self, Receives};
use laravel::testing::prelude::*;
use serde_json::Value;

use crate::support::ActingAsStaff;
use crate::support::{Queries, fail_notifications_store, forge, names, staff};

async fn notify(user: &User, title: &str) -> laravel::Result<()> {
    Notification::new(title).send_to_database(user).await
}

/// The ID of the user's notification with `title`, as the drawer reads it.
async fn id_of(app: &Application, user: &User, title: &str) -> String {
    let page = app.get("/admin/forge").acting_as_staff(user).await.assert_halogen();
    let drawer = page.reload_only(&["databaseNotifications"]).await;
    let notifications = drawer
        .prop("databaseNotifications.data")
        .and_then(|data| data.as_array());
    notifications
        .into_iter()
        .flatten()
        .find(|stored| stored["notification"]["title"] == title)
        .and_then(|stored| stored["id"].as_str())
        .expect("the drawer shows the notification")
        .to_owned()
}

/// The user's unread count, as the bell shows it.
async fn unread(app: &Application, user: &User) -> u64 {
    let page = app.get("/admin/forge").acting_as_staff(user).await.assert_halogen();
    page.prop("unreadDatabaseNotificationsCount")
        .and_then(|count| count.as_u64())
        .expect("the page has the unread count")
}

#[laravel::test]
async fn the_bell_counts_the_unread_and_the_drawer_pages_through_the_users_own(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let ann = User::factory().has(User::publications, &forge).create().await?;
    let bob = User::factory().has(User::publications, &forge).create().await?;
    notify(&ann, "First").await?;
    notify(&ann, "Second").await?;
    notify(&bob, "Bob's").await?;

    let page = app.get("/admin/forge").acting_as_staff(&ann).await.assert_halogen();
    page.equals("panel.databaseNotifications", json!({ "pollingInterval": 30_000 }))
        .equals("unreadDatabaseNotificationsCount", 2)
        .missing("databaseNotifications");

    // The drawer asks for its list alone, newest first, which leaves the count out.
    let drawer = page.reload_only(&["databaseNotifications"]).await;
    drawer
        .has_count("databaseNotifications.data", 2)
        .equals("databaseNotifications.data.0.notification.title", "Second")
        .equals("databaseNotifications.data.1.notification.title", "First")
        .missing("databaseNotifications.data.0.readAt")
        .missing("unreadDatabaseNotificationsCount");
    let scroll = &drawer.page().metadata.scroll_props["databaseNotifications"];
    assert_eq!(scroll.metadata.page_name, "notifications");
    assert_eq!(scroll.metadata.next_page, None);

    let bobs = app.get("/admin/forge").acting_as_staff(&bob).await.assert_halogen();
    bobs.equals("unreadDatabaseNotificationsCount", 1)
        .reload_only(&["databaseNotifications"])
        .await
        .has_count("databaseNotifications.data", 1)
        .equals("databaseNotifications.data.0.notification.title", "Bob's");
    Ok(())
}

#[laravel::test]
async fn the_drawer_pages_by_cursor(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let ann = User::factory().has(User::publications, &forge).create().await?;
    for index in 0..21 {
        notify(&ann, &format!("Notification {index}")).await?;
    }

    let page = app.get("/admin/forge").acting_as_staff(&ann).await.assert_halogen();
    let drawer = page.reload_only(&["databaseNotifications"]).await;
    drawer.has_count("databaseNotifications.data", 20);
    let next = drawer.page().metadata.scroll_props["databaseNotifications"]
        .metadata
        .next_page
        .clone()
        .expect("a second page");

    let url = format!("/admin/forge?notifications={}", next.as_str().unwrap_or_default());
    app.get(&url)
        .acting_as_staff(&ann)
        .await
        .assert_halogen()
        .reload_only(&["databaseNotifications"])
        .await
        .has_count("databaseNotifications.data", 1)
        .equals("databaseNotifications.data.0.notification.title", "Notification 0");
    Ok(())
}

/// Counts the queries on the notifications from now on.
fn notification_queries() -> Queries {
    Queries::matching(|sql| names(sql, "notifications"))
}

#[laravel::test]
async fn an_unverified_staff_member_gets_no_notifications(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let uma = User::factory()
        .has(User::publications, &forge)
        .unverified()
        .create()
        .await?;
    notify(&uma, "Uma's").await?;
    let version = app.get("/admin/login").await.assert_inertia().page().version.clone();
    let queries = notification_queries();

    // The prompt, which an unverified user may reach, gives neither prop, even when a partial reload asks.
    let forced = app
        .get("/admin/verify-email")
        .acting_as_staff(&uma)
        .header("x-inertia", "true")
        .header("x-inertia-version", &version)
        .header("x-inertia-partial-component", "Halogen/Auth/EmailVerificationPrompt")
        .header(
            "x-inertia-partial-data",
            "databaseNotifications,unreadDatabaseNotificationsCount,navigationBadges",
        )
        .await;
    forced
        .assert_ok()
        .assert_halogen_partial_reload()
        .component("Halogen/Auth/EmailVerificationPrompt")
        .missing("databaseNotifications")
        .missing("unreadDatabaseNotificationsCount")
        .missing("navigationBadges");
    app.get("/admin/verify-email")
        .acting_as_staff(&uma)
        .await
        .assert_halogen()
        .equals("panel.navigation", json!([]))
        .missing("unreadDatabaseNotificationsCount");
    assert_eq!(queries.count(), 0);
    Ok(())
}

#[laravel::test]
async fn a_user_marks_removes_and_clears_their_notifications(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let ann = User::factory().has(User::publications, &forge).create().await?;
    notify(&ann, "First").await?;
    notify(&ann, "Second").await?;
    let first = id_of(&app, &ann, "First").await;
    let url = format!("/admin/forge/database-notifications/{first}");

    app.patch(&url)
        .json(json!({ "read": true }))
        .acting_as_staff(&ann)
        .submitted_from("/admin/forge/posts")
        .await
        .assert_redirect_to("/admin/forge/posts");
    assert_eq!(unread(&app, &ann).await, 1);

    app.patch(&url)
        .json(json!({ "read": false }))
        .acting_as_staff(&ann)
        .submitted_from("/admin/forge")
        .await
        .assert_redirect_to("/admin/forge");
    assert_eq!(unread(&app, &ann).await, 2);

    app.delete(&url)
        .acting_as_staff(&ann)
        .submitted_from("/admin/forge")
        .await
        .assert_redirect_to("/admin/forge");
    assert_eq!(DatabaseNotification::query().count().await?, 1);

    app.patch("/admin/forge/database-notifications")
        .acting_as_staff(&ann)
        .submitted_from("/admin/forge")
        .await
        .assert_redirect_to("/admin/forge");
    assert_eq!(unread(&app, &ann).await, 0);

    app.delete("/admin/forge/database-notifications")
        .acting_as_staff(&ann)
        .submitted_from("/admin/forge")
        .await
        .assert_redirect_to("/admin/forge");
    assert_eq!(DatabaseNotification::query().count().await?, 0);
    Ok(())
}

#[laravel::test]
async fn another_users_notification_is_missing_and_left_as_it_is(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let ann = User::factory().has(User::publications, &forge).create().await?;
    let bob = User::factory().has(User::publications, &forge).create().await?;
    notify(&ann, "Ann's").await?;
    let anns = id_of(&app, &ann, "Ann's").await;
    let url = format!("/admin/forge/database-notifications/{anns}");

    app.patch(&url)
        .json(json!({ "read": true }))
        .acting_as_staff(&bob)
        .await
        .assert_not_found();
    app.delete(&url).acting_as_staff(&bob).await.assert_not_found();
    app.patch("/admin/forge/database-notifications/not-a-ulid")
        .json(json!({ "read": true }))
        .acting_as_staff(&ann)
        .await
        .assert_not_found();
    // Marking or clearing all of Bob's leaves Ann's.
    app.patch("/admin/forge/database-notifications")
        .acting_as_staff(&bob)
        .await
        .assert_redirect();
    app.delete("/admin/forge/database-notifications")
        .acting_as_staff(&bob)
        .await
        .assert_redirect();

    assert_eq!(unread(&app, &ann).await, 1);
    assert_eq!(id_of(&app, &ann, "Ann's").await, anns);
    Ok(())
}

#[laravel::test]
async fn a_change_without_read_is_invalid_and_a_guest_is_sent_to_log_in(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let ann = User::factory().has(User::publications, &forge).create().await?;
    notify(&ann, "Ann's").await?;
    let url = format!(
        "/admin/forge/database-notifications/{}",
        id_of(&app, &ann, "Ann's").await
    );

    app.patch(&url)
        .json(json!({}))
        .acting_as_staff(&ann)
        .await
        .assert_unprocessable()
        .assert_invalid(&["read"]);
    app.delete(&url).await.assert_redirect_to("/admin/login");
    assert_eq!(unread(&app, &ann).await, 1);
    Ok(())
}

#[laravel::test]
async fn a_failing_store_is_reported_and_hides_the_bell(app: Application) -> laravel::Result<()> {
    let editor = staff(Role::Editor).await?;
    fail_notifications_store().await?;

    let response = app.get("/admin/forge/posts").acting_as_staff(&editor).await;
    response.assert_ok().assert_reported::<QueryError>();
    let page = response.assert_halogen();
    page.equals("unreadDatabaseNotificationsCount", Value::Null)
        .has("resource.table.columns")
        .has("panel.databaseNotifications");

    // The bell's poll asks for the count alone, and the store's failure answers it the same way.
    let poll = page.reload_only(&["unreadDatabaseNotificationsCount"]).await;
    poll.equals("unreadDatabaseNotificationsCount", Value::Null);
    Ok(())
}

type Store = DatabaseNotification;

fn key(user: &User) -> NotifiableKey {
    <User as Receives<Database>>::route(user).expect("a user receives database notifications")
}

async fn store(user: &User, title: &str) -> laravel::Result<()> {
    <Store as DatabaseNotificationStore<User>>::store(key(user), Notification::new(title).into()).await
}

#[laravel::test]
async fn deleting_a_user_deletes_their_notifications(_app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let ann = User::factory().has(User::publications, &forge).create().await?;
    store(&ann, "First").await?;
    ann.delete().await?;
    assert_eq!(DatabaseNotification::query().count().await?, 0);
    Ok(())
}

#[laravel::test]
async fn sending_to_the_database_goes_through_the_channel(_app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let ann = User::factory().has(User::publications, &forge).create().await?;
    let notifications = notification::fake();

    Notification::new("Export ready")
        .status(Status::Success)
        .actions([NotificationAction::new("Download").url("/exports/1").mark_as_read()])
        .send_to_database(&ann)
        .await?;
    notifications.assert_sent_to_where::<Notification>(&ann, |sent| {
        sent.message::<Database>()
            .is_some_and(|message: &schema::Notification| {
                message.title == "Export ready" && message.actions[0].should_mark_as_read && !sent.queued()
            })
    });

    notification::to(&ann).queue(Notification::new("Queued")).await?;
    notifications.assert_sent_to_where::<Notification>(&ann, |sent| {
        sent.queued()
            && sent
                .message::<Database>()
                .is_some_and(|message| message.title == "Queued")
    });
    Ok(())
}

#[laravel::test]
async fn an_action_url_with_a_script_scheme_fails_the_send(_app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let ann = User::factory().has(User::publications, &forge).create().await?;
    let notifications = notification::fake();
    let script = || Notification::new("Ready").actions([NotificationAction::new("Open").url("javascript:alert(1)")]);

    let error = script().send_to_database(&ann).await.expect_err("the send fails");
    assert!(error.to_string().contains("opens `javascript:alert(1)`"), "{error}");
    assert!(notification::to(&ann).queue(script()).await.is_err());
    notifications.assert_nothing_sent();
    Ok(())
}
