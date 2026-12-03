//! The panel's database notifications (P13): the bell's unread count, the drawer's pages, the
//! endpoints that mark, remove and clear them, and the `Publish` action's notification of the
//! post's author (`src/admin/actions/publish.rs`).

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use app::admin::actions::{Publish, PublishInput};
use app::admin::resources::PostResource;
use app::models::{DatabaseNotification, Post, User};
use halogen::testing::prelude::*;
use halogen::{Notification, Status};
use laravel::model::create;
use laravel::notification;
use laravel::testing::prelude::*;

async fn notify(user: &User, title: &str) -> laravel::Result<()> {
    Notification::new(title).send_to_database(user).await
}

/// The ID of the user's notification with `title`, as the drawer reads it.
async fn id_of(app: &Application, user: &User, title: &str) -> String {
    let page = app.get("/admin").acting_as(user).await.assert_halogen();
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
    let page = app.get("/admin").acting_as(user).await.assert_halogen();
    page.prop("unreadDatabaseNotificationsCount")
        .and_then(|count| count.as_u64())
        .expect("the page has the unread count")
}

#[laravel::test]
async fn the_bell_counts_the_unread_and_the_drawer_pages_through_the_users_own(
    app: Application,
) -> laravel::Result<()> {
    let ann = User::factory().create().await?;
    let bob = User::factory().create().await?;
    notify(&ann, "First").await?;
    notify(&ann, "Second").await?;
    notify(&bob, "Bob's").await?;

    let page = app.get("/admin").acting_as(&ann).await.assert_halogen();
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

    let bobs = app.get("/admin").acting_as(&bob).await.assert_halogen();
    bobs.equals("unreadDatabaseNotificationsCount", 1)
        .reload_only(&["databaseNotifications"])
        .await
        .has_count("databaseNotifications.data", 1)
        .equals("databaseNotifications.data.0.notification.title", "Bob's");
    Ok(())
}

#[laravel::test]
async fn the_drawer_pages_by_cursor(app: Application) -> laravel::Result<()> {
    let ann = User::factory().create().await?;
    for index in 0..21 {
        notify(&ann, &format!("Notification {index}")).await?;
    }

    let page = app.get("/admin").acting_as(&ann).await.assert_halogen();
    let drawer = page.reload_only(&["databaseNotifications"]).await;
    drawer.has_count("databaseNotifications.data", 20);
    let next = drawer.page().metadata.scroll_props["databaseNotifications"]
        .metadata
        .next_page
        .clone()
        .expect("a second page");

    let url = format!("/admin?notifications={}", next.as_str().unwrap_or_default());
    app.get(&url)
        .acting_as(&ann)
        .await
        .assert_halogen()
        .reload_only(&["databaseNotifications"])
        .await
        .has_count("databaseNotifications.data", 1)
        .equals("databaseNotifications.data.0.notification.title", "Notification 0");
    Ok(())
}

/// Counts the queries on the notifications from now on.
fn notification_queries() -> Arc<AtomicUsize> {
    let counts = Arc::new(AtomicUsize::new(0));
    let seen = Arc::clone(&counts);
    laravel::db::listen(move |query| {
        if query.sql.contains("\"notifications\"") {
            seen.fetch_add(1, Ordering::SeqCst);
        }
    });
    counts
}

#[laravel::test]
async fn a_user_the_panel_doesnt_let_in_gets_no_notifications(app: Application) -> laravel::Result<()> {
    let uma = User::factory().unverified().create().await?;
    let otto = create!(User::factory() { email: "otto@outsider.test" }).await?;
    notify(&uma, "Uma's").await?;
    notify(&otto, "Otto's").await?;
    let version = app.get("/admin/login").await.assert_inertia().page().version.clone();
    let queries = notification_queries();

    // The prompt, which an unverified user may reach, gives neither prop, even when a partial reload asks.
    let forced = app
        .get("/admin/verify-email")
        .acting_as(&uma)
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
        .assert_halogen()
        .component("Halogen/Auth/EmailVerificationPrompt")
        .missing("databaseNotifications")
        .missing("unreadDatabaseNotificationsCount")
        .missing("navigationBadges");
    app.get("/admin/verify-email")
        .acting_as(&uma)
        .await
        .assert_halogen()
        .equals("panel.navigation", json!([]))
        .missing("unreadDatabaseNotificationsCount");

    // Nor does the error page of a user whom the panel's access rule denies.
    let denied = app
        .get("/admin")
        .acting_as(&otto)
        .header("x-inertia", "true")
        .header("x-inertia-version", &version)
        .await;
    denied
        .assert_forbidden()
        .assert_halogen()
        .component("Halogen/Error")
        .equals("panel.navigation", json!([]))
        .missing("unreadDatabaseNotificationsCount");
    assert_eq!(queries.load(Ordering::SeqCst), 0);
    Ok(())
}

#[laravel::test]
async fn a_user_marks_removes_and_clears_their_notifications(app: Application) -> laravel::Result<()> {
    let ann = User::factory().create().await?;
    notify(&ann, "First").await?;
    notify(&ann, "Second").await?;
    let first = id_of(&app, &ann, "First").await;
    let url = format!("/admin/database-notifications/{first}");

    app.patch(&url)
        .json(json!({ "read": true }))
        .acting_as(&ann)
        .submitted_from("/admin/posts")
        .await
        .assert_redirect_to("/admin/posts");
    assert_eq!(unread(&app, &ann).await, 1);

    app.patch(&url)
        .json(json!({ "read": false }))
        .acting_as(&ann)
        .submitted_from("/admin")
        .await
        .assert_redirect_to("/admin");
    assert_eq!(unread(&app, &ann).await, 2);

    app.delete(&url)
        .acting_as(&ann)
        .submitted_from("/admin")
        .await
        .assert_redirect_to("/admin");
    assert_eq!(DatabaseNotification::query().count().await?, 1);

    app.patch("/admin/database-notifications")
        .acting_as(&ann)
        .submitted_from("/admin")
        .await
        .assert_redirect_to("/admin");
    assert_eq!(unread(&app, &ann).await, 0);

    app.delete("/admin/database-notifications")
        .acting_as(&ann)
        .submitted_from("/admin")
        .await
        .assert_redirect_to("/admin");
    assert_eq!(DatabaseNotification::query().count().await?, 0);
    Ok(())
}

#[laravel::test]
async fn another_users_notification_is_missing_and_left_as_it_is(app: Application) -> laravel::Result<()> {
    let ann = User::factory().create().await?;
    let bob = User::factory().create().await?;
    notify(&ann, "Ann's").await?;
    let anns = id_of(&app, &ann, "Ann's").await;
    let url = format!("/admin/database-notifications/{anns}");

    app.patch(&url)
        .json(json!({ "read": true }))
        .acting_as(&bob)
        .await
        .assert_not_found();
    app.delete(&url).acting_as(&bob).await.assert_not_found();
    app.patch("/admin/database-notifications/not-a-ulid")
        .json(json!({ "read": true }))
        .acting_as(&ann)
        .await
        .assert_not_found();
    // Marking or clearing all of Bob's leaves Ann's.
    app.patch("/admin/database-notifications")
        .acting_as(&bob)
        .await
        .assert_redirect();
    app.delete("/admin/database-notifications")
        .acting_as(&bob)
        .await
        .assert_redirect();

    assert_eq!(unread(&app, &ann).await, 1);
    assert_eq!(id_of(&app, &ann, "Ann's").await, anns);
    Ok(())
}

#[laravel::test]
async fn a_change_without_read_is_invalid_and_a_guest_is_sent_to_log_in(app: Application) -> laravel::Result<()> {
    let ann = User::factory().create().await?;
    notify(&ann, "Ann's").await?;
    let url = format!("/admin/database-notifications/{}", id_of(&app, &ann, "Ann's").await);

    app.patch(&url)
        .json(json!({}))
        .acting_as(&ann)
        .await
        .assert_unprocessable()
        .assert_invalid(&["read"]);
    app.delete(&url).await.assert_redirect_to("/admin/login");
    assert_eq!(unread(&app, &ann).await, 1);
    Ok(())
}

#[laravel::test]
async fn publishing_a_post_notifies_its_author(app: Application) -> laravel::Result<()> {
    let ann = User::factory().create().await?;
    let bob = User::factory().create().await?;
    let post = create!(Post::factory() { user: &ann, title: "Hello" }).await?;
    let notifications = notification::fake();

    app.halogen()
        .call_action::<PostResource, Publish>(post.id, PublishInput { published_at: None })
        .acting_as(&ann)
        .await
        .assert_redirect();

    let view = format!("/admin/posts/{}", post.id);
    notifications
        .assert_database_notification_sent::<Notification>(&ann, |notification| {
            notification.title == "Published"
                && notification.body.as_deref() == Some("Hello")
                && notification.status == Status::Success
                && notification.actions[0].label == "View post"
                && notification.actions[0]
                    .url
                    .as_deref()
                    .is_some_and(|url| url.ends_with(&view))
                && notification.actions[0].should_mark_as_read
        })
        .assert_database_notification_not_sent::<Notification>(&bob);
    Ok(())
}

#[laravel::test]
async fn the_authors_drawer_shows_the_published_post(app: Application) -> laravel::Result<()> {
    let ann = User::factory().create().await?;
    let bob = User::factory().create().await?;
    let post = create!(Post::factory() { user: &ann, title: "Hello" }).await?;

    app.halogen()
        .call_action::<PostResource, Publish>(post.id, PublishInput { published_at: None })
        .acting_as(&ann)
        .await
        .assert_redirect();

    let page = app.get("/admin").acting_as(&ann).await.assert_halogen();
    page.equals("unreadDatabaseNotificationsCount", 1)
        .reload_only(&["databaseNotifications"])
        .await
        .equals("databaseNotifications.data.0.notification.title", "Published")
        .equals("databaseNotifications.data.0.notification.body", "Hello")
        .equals("databaseNotifications.data.0.notification.actions.0.label", "View post");
    assert_eq!(unread(&app, &bob).await, 0);
    Ok(())
}
