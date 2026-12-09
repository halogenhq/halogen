//! The newsroom's database notifications about posts: a writer learns that an editor published their
//! post or handed them one, and a staff member that they review one. Nobody is told of what they did
//! themselves.

use app::admin::actions::{ChangeAuthor, ChangeAuthorInput, Publish, PublishInput};
use app::admin::resources::PostResource;
use app::models::{Post, Stage, User};
use halogen::testing::prelude::*;
use halogen::{Notification, Status};
use laravel::model::create;
use laravel::notification;
use laravel::testing::prelude::*;

use crate::edit_of;
use crate::support::new_post;
use crate::support::{ActingAsStaff, forge};

/// Whether `notification` is about `post` and opens its edit page, marking itself as read.
fn opens(notification: &halogen::schema::Notification, post: &Post) -> bool {
    let edit = format!("/admin/forge/posts/{}/edit", post.id);
    notification.body.as_deref() == Some(post.title.as_str())
        && notification.actions[0].label == "Open the post"
        && notification.actions[0]
            .url
            .as_deref()
            .is_some_and(|url| url.ends_with(&edit))
        && notification.actions[0].should_mark_as_read
}

#[laravel::test]
async fn publishing_a_contributors_post_notifies_its_author(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let contributor = User::factory()
        .has(User::publications, &forge)
        .contributor()
        .create()
        .await?;
    let post = create!(Post::factory() { user: &contributor, title: "Hello" })
        .recycle(&forge)
        .await?;
    let notifications = notification::fake();

    app.halogen()
        .tenant(&forge)
        .call_action::<PostResource, Publish>(post.id, PublishInput { published_at: None })
        .acting_as_staff(&editor)
        .await
        .assert_redirect();

    notifications
        .assert_database_notification_sent::<Notification>(&contributor, |notification| {
            notification.title == "Published" && notification.status == Status::Success && opens(notification, &post)
        })
        .assert_database_notification_not_sent::<Notification>(&editor);
    Ok(())
}

#[laravel::test]
async fn publishing_your_own_post_notifies_nobody(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let author = User::factory()
        .has(User::publications, &forge)
        .author()
        .create()
        .await?;
    let post = create!(Post::factory() { user: &author }).recycle(&forge).await?;
    let notifications = notification::fake();

    app.halogen()
        .tenant(&forge)
        .call_action::<PostResource, Publish>(post.id, PublishInput { published_at: None })
        .acting_as_staff(&author)
        .await
        .assert_redirect();
    notifications.assert_database_notification_not_sent::<Notification>(&author);
    Ok(())
}

#[laravel::test]
async fn the_authors_drawer_shows_the_published_post(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let contributor = User::factory()
        .has(User::publications, &forge)
        .contributor()
        .create()
        .await?;
    let post = create!(Post::factory() { user: &contributor, title: "Hello" })
        .recycle(&forge)
        .await?;

    app.halogen()
        .tenant(&forge)
        .call_action::<PostResource, Publish>(post.id, PublishInput { published_at: None })
        .acting_as_staff(&editor)
        .await
        .assert_redirect();

    let page = app
        .get("/admin/forge")
        .acting_as_staff(&contributor)
        .await
        .assert_halogen();
    page.equals("unreadDatabaseNotificationsCount", 1)
        .reload_only(&["databaseNotifications"])
        .await
        .equals("databaseNotifications.data.0.notification.title", "Published")
        .equals("databaseNotifications.data.0.notification.body", "Hello")
        .equals(
            "databaseNotifications.data.0.notification.actions.0.label",
            "Open the post",
        );
    app.get("/admin/forge")
        .acting_as_staff(&editor)
        .await
        .assert_halogen()
        .equals("unreadDatabaseNotificationsCount", 0);
    Ok(())
}

#[laravel::test]
async fn handing_a_post_over_notifies_its_new_author(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let author = User::factory()
        .has(User::publications, &forge)
        .author()
        .create()
        .await?;
    let post = create!(Post::factory() { user: &editor, title: "Yours now" })
        .recycle(&forge)
        .await?;
    let notifications = notification::fake();

    app.halogen()
        .tenant(&forge)
        .call_action::<PostResource, ChangeAuthor>(post.id, ChangeAuthorInput { user_id: author.id })
        .acting_as_staff(&editor)
        .await
        .assert_redirect();
    notifications
        .assert_database_notification_sent::<Notification>(&author, |notification| {
            notification.title == "A post is yours" && opens(notification, &post)
        })
        .assert_database_notification_not_sent::<Notification>(&editor);
    Ok(())
}

#[laravel::test]
async fn the_reviewer_that_a_new_post_names_is_notified(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let reviewer = User::factory().has(User::publications, &forge).create().await?;
    let notifications = notification::fake();

    app.halogen()
        .tenant(&forge)
        .store::<PostResource>(
            new_post(&editor, "Review me")
                .set(Post::stage, Stage::InReview)
                .set(Post::reviewer_id, reviewer.id),
        )
        .acting_as_staff(&editor)
        .await
        .assert_redirect();
    let post = Post::query()
        .filter(Post::title.eq("Review me"))
        .first_or_fail()
        .await?;
    notifications
        .assert_database_notification_sent::<Notification>(&reviewer, |notification| {
            notification.title == "You review a post" && opens(notification, &post)
        })
        .assert_database_notification_not_sent::<Notification>(&editor);
    Ok(())
}

#[laravel::test]
async fn the_reviewer_an_edit_chooses_is_notified_unless_they_chose_themselves(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let reviewer = User::factory().has(User::publications, &forge).create().await?;
    let post = create!(Post::factory() { user: &editor, stage: Stage::InReview })
        .recycle(&forge)
        .await?;
    let notifications = notification::fake();

    // Choosing oneself tells nobody.
    app.halogen()
        .tenant(&forge)
        .update::<PostResource>(post.id, edit_of(&post).set(Post::reviewer_id, editor.id))
        .acting_as_staff(&editor)
        .await
        .assert_redirect();
    notifications.assert_database_notification_not_sent::<Notification>(&editor);

    app.halogen()
        .tenant(&forge)
        .update::<PostResource>(post.id, edit_of(&post).set(Post::reviewer_id, reviewer.id))
        .acting_as_staff(&editor)
        .await
        .assert_redirect();
    notifications.assert_database_notification_sent::<Notification>(&reviewer, |notification| {
        notification.title == "You review a post" && opens(notification, &post)
    });

    // A save that keeps the reviewer tells them nothing again.
    let again = notification::fake();
    app.halogen()
        .tenant(&forge)
        .update::<PostResource>(post.id, edit_of(&post).set(Post::title, "Retitled"))
        .acting_as_staff(&editor)
        .await
        .assert_redirect();
    again.assert_database_notification_not_sent::<Notification>(&reviewer);
    Ok(())
}

/// Whether `notification` offers "Review now", which opens Publish's modal on `post` in the list,
/// marking itself as read.
fn reviews(notification: &halogen::schema::Notification, post: &Post) -> bool {
    let review = format!("/admin/forge/posts?action=publish&record={}", post.id);
    notification.actions.get(1).is_some_and(|action| {
        action.label == "Review now"
            && action.url.as_deref().is_some_and(|url| url.ends_with(&review))
            && action.should_mark_as_read
    })
}

#[laravel::test]
async fn review_now_opens_publish_on_the_post_once_the_list_authorizes_it(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let reviewer = User::factory().has(User::publications, &forge).create().await?;
    let contributor = User::factory()
        .has(User::publications, &forge)
        .contributor()
        .create()
        .await?;
    let post = create!(Post::factory() { user: &contributor, title: "Review me", stage: Stage::InReview })
        .recycle(&forge)
        .await?;
    let notifications = notification::fake();

    app.halogen()
        .tenant(&forge)
        .update::<PostResource>(post.id, edit_of(&post).set(Post::reviewer_id, reviewer.id))
        .acting_as_staff(&editor)
        .await
        .assert_redirect();
    notifications.assert_database_notification_sent::<Notification>(&reviewer, |notification| {
        opens(notification, &post) && reviews(notification, &post)
    });

    // The list serves Publish's modal on the post to the reviewer, under the run's authorization,
    // and refuses it to the contributor, whose posts an editor publishes.
    let modal = |user: &User| {
        app.get(format!("/admin/forge/posts?action=publish&record={}", post.id))
            .acting_as_staff(user)
            .header("x-inertia", "true")
            .header("x-inertia-partial-component", "Halogen/Resources/Index")
            .header("x-inertia-partial-data", "actionModal")
    };
    let version = app
        .get("/admin/forge")
        .acting_as_staff(&reviewer)
        .await
        .assert_inertia()
        .page()
        .version
        .clone();
    let opened = modal(&reviewer).header("x-inertia-version", &version).await;
    assert_eq!(
        opened.assert_inertia().page().props["actionModal"]["description"],
        "Readers see “Review me” on the website."
    );
    let version = app
        .get("/admin/forge")
        .acting_as_staff(&contributor)
        .await
        .assert_inertia()
        .page()
        .version
        .clone();
    modal(&contributor)
        .header("x-inertia-version", &version)
        .await
        .assert_forbidden();
    Ok(())
}
