//! The notifications table that `halogen:install --notifications` writes (P13): the typed queries
//! that `#[halogen::database_notification]` implements, each filtered by the user's key, and the
//! `halogen::Database` channel's sends.

use app::models::{DatabaseNotification, User};
use halogen::schema::{self, Status};
use halogen::{Database, DatabaseNotificationStore, NotifiableKey, Notification, NotificationAction};
use laravel::db;
use laravel::notification::{self, Receives};
use laravel::testing::prelude::*;

use crate::support::forge;

type Store = DatabaseNotification;

fn key(user: &User) -> NotifiableKey {
    <User as Receives<Database>>::route(user).expect("a user receives database notifications")
}

async fn store(user: &User, title: &str) -> laravel::Result<()> {
    <Store as DatabaseNotificationStore<User>>::store(key(user), Notification::new(title).into()).await
}

/// The titles of the user's notifications, newest first, and which are read.
async fn titles(user: &User) -> laravel::Result<Vec<(String, bool)>> {
    let page = <Store as DatabaseNotificationStore<User>>::page(user, 20, "notifications").await?;
    Ok(page
        .notifications()
        .iter()
        .map(|stored| (stored.notification.title.clone(), stored.read_at.is_some()))
        .collect())
}

async fn id_of(user: &User, title: &str) -> laravel::Result<String> {
    let page = <Store as DatabaseNotificationStore<User>>::page(user, 20, "notifications").await?;
    Ok(page
        .notifications()
        .iter()
        .find(|stored| stored.notification.title == title)
        .map(|stored| stored.id.clone())
        .expect("the user has the notification"))
}

fn assert_not_found(result: laravel::Result<()>) {
    let error = result.expect_err("another user's notification is not found");
    assert_eq!(error.status(), 404, "{error}");
}

#[laravel::test]
async fn the_store_keeps_each_users_notifications(_app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let ann = User::factory().has(User::publications, &forge).create().await?;
    let bob = User::factory().has(User::publications, &forge).create().await?;
    store(&ann, "First").await?;
    store(&ann, "Second").await?;
    store(&bob, "Bob's").await?;

    assert_eq!(
        titles(&ann).await?,
        [("Second".to_owned(), false), ("First".to_owned(), false)]
    );
    assert_eq!(titles(&bob).await?, [("Bob's".to_owned(), false)]);
    assert_eq!(<Store as DatabaseNotificationStore<User>>::unread_count(&ann).await?, 2);

    let page = <Store as DatabaseNotificationStore<User>>::page(&ann, 1, "notifications").await?;
    assert_eq!(page.notifications().len(), 1);
    let scroll = laravel::inertia::ProvidesScrollMetadata::scroll_metadata(&page);
    assert_eq!(scroll.page_name, "notifications");
    assert!(scroll.next_page.is_some(), "{scroll:?}");
    Ok(())
}

#[laravel::test]
async fn a_user_marks_and_removes_only_their_own(_app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let ann = User::factory().has(User::publications, &forge).create().await?;
    let bob = User::factory().has(User::publications, &forge).create().await?;
    store(&ann, "First").await?;
    store(&ann, "Second").await?;
    store(&bob, "Bob's").await?;
    let first = id_of(&ann, "First").await?;

    <Store as DatabaseNotificationStore<User>>::mark_as_read(&ann, &first).await?;
    assert_eq!(
        titles(&ann).await?,
        [("Second".to_owned(), false), ("First".to_owned(), true)]
    );
    <Store as DatabaseNotificationStore<User>>::mark_as_unread(&ann, &first).await?;
    assert_eq!(<Store as DatabaseNotificationStore<User>>::unread_count(&ann).await?, 2);

    assert_not_found(<Store as DatabaseNotificationStore<User>>::mark_as_read(&bob, &first).await);
    assert_not_found(<Store as DatabaseNotificationStore<User>>::remove(&bob, &first).await);
    assert_not_found(<Store as DatabaseNotificationStore<User>>::remove(&ann, "not-a-ulid").await);
    assert_eq!(titles(&ann).await?.len(), 2);

    <Store as DatabaseNotificationStore<User>>::mark_all_as_read(&ann).await?;
    assert_eq!(<Store as DatabaseNotificationStore<User>>::unread_count(&ann).await?, 0);
    assert_eq!(<Store as DatabaseNotificationStore<User>>::unread_count(&bob).await?, 1);

    <Store as DatabaseNotificationStore<User>>::remove(&ann, &first).await?;
    assert_eq!(titles(&ann).await?, [("Second".to_owned(), true)]);
    <Store as DatabaseNotificationStore<User>>::clear(&ann).await?;
    assert!(titles(&ann).await?.is_empty());
    assert_eq!(titles(&bob).await?, [("Bob's".to_owned(), false)]);
    Ok(())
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

#[laravel::test]
async fn a_notification_queued_in_a_rolled_back_transaction_is_never_sent(_app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let ann = User::factory().has(User::publications, &forge).create().await?;
    let notifications = notification::fake();

    let rolled_back: laravel::Result<()> = db::transaction(async |_| {
        notification::to(&ann).queue(Notification::new("Never")).await?;
        Err(laravel::abort(409))
    })
    .await;
    assert!(rolled_back.is_err());
    notifications.assert_nothing_sent();
    Ok(())
}
