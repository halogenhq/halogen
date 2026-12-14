//! A post's review thread: its writer and the editors talk it over on its edit page, a mention
//! notifies only those who may read the post and tells the writer whom it didn't, a reply notifies
//! the thread, the delivery checks the reader's access again and links each to the page they reach
//! the post through, a mention goes by email too under the same check as the queue sends it, and a
//! message's Markdown never runs a script or a `javascript:` link.

use app::admin::resources::PostResource;
use app::models::{DatabaseNotification, Post, Role, User};
use halogen::discussions::SendDiscussionEmail;
use halogen::mail::DiscussionEmail;
use halogen::schema::{DiscussionPosted, DiscussionThread};
use halogen::testing::prelude::*;
use laravel::broadcast;
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use laravel::{mail, notification, queue};

use crate::support::{ActingAsStaff, draft, forge, staff};

/// A contributor's post in review, with the editor who reviews it.
async fn in_review() -> laravel::Result<(User, User, Post)> {
    let forge = forge().await?;
    let (writer, reviewer) = (staff(Role::Contributor).await?, staff(Role::Editor).await?);
    let post = create!(Post::factory() { user: &writer, reviewer_id: Some(reviewer.id), title: "WebAssembly components in practice" })
.recycle(&forge)
        .await?;
    Ok((writer, reviewer, post))
}

#[laravel::test]
async fn a_contributor_talks_in_his_own_posts_thread_and_never_sees_another_writers(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let (writer, _, post) = in_review().await?;
    let other = draft(&staff(Role::Contributor).await?, "Someone else's draft").await?;

    let posted = app
        .halogen()
        .tenant(&forge)
        .post_message::<PostResource>(post.id, MessageInput::new("Can I cut the cold-start numbers?"))
        .acting_as_staff(&writer)
        .await;
    posted.assert_status(201);
    let posted: DiscussionPosted = serde_json::from_value(posted.json())?;
    assert!(posted.message.is_own && posted.message.can_edit);

    let thread = app
        .halogen()
        .tenant(&forge)
        .discussion::<PostResource>(post.id)
        .acting_as_staff(&writer)
        .await;
    thread.assert_ok();
    let thread: DiscussionThread = serde_json::from_value(thread.json())?;
    assert!(thread.can_post);
    assert_eq!(thread.messages.len(), 1);
    assert_eq!(
        thread.messages[0].body_html.trim(),
        "<p>Can I cut the cold-start numbers?</p>"
    );

    for request in [
        app.halogen().tenant(&forge).discussion::<PostResource>(other.id),
        app.halogen()
            .tenant(&forge)
            .post_message::<PostResource>(other.id, MessageInput::new("Hello?")),
        app.halogen()
            .tenant(&forge)
            .mention_candidates::<PostResource>(other.id, ""),
    ] {
        request.acting_as_staff(&writer).await.assert_not_found();
    }
    Ok(())
}

#[laravel::test]
async fn the_board_reads_the_thread_but_writes_nothing_in_it(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let (_, _, post) = in_review().await?;
    let viewer = staff(Role::Viewer).await?;

    let thread = app
        .halogen()
        .tenant(&forge)
        .discussion::<PostResource>(post.id)
        .acting_as_staff(&viewer)
        .await;
    thread.assert_ok().assert_json_missing_path("canPost");
    app.halogen()
        .tenant(&forge)
        .post_message::<PostResource>(post.id, MessageInput::new("Looks good"))
        .acting_as_staff(&viewer)
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test]
async fn a_mention_notifies_only_those_who_may_read_the_post_and_names_the_others(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let (writer, reviewer, post) = in_review().await?;
    let colleague = staff(Role::Contributor).await?;
    let notifications = notification::fake();

    let posted = app
        .halogen()
        .tenant(&forge)
        .post_message::<PostResource>(
            post.id,
            MessageInput::new("@Reviewer, can I cut the intro? @Colleague did it last week.")
                .mention(&reviewer)
                .mention(&colleague),
        )
        .acting_as_staff(&writer)
        .await;

    posted.assert_status(201).assert_json_path("unnotified", [colleague.id]);
    notifications
        .assert_discussion_notified_where(&reviewer, |notification| {
            notification.title.contains("WebAssembly components in practice")
        })
        .assert_not_notified(&colleague)
        .assert_not_notified(&writer);
    Ok(())
}

#[laravel::test]
async fn a_mention_requires_membership_at_posting_and_delivery(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let (writer, reviewer, post) = in_review().await?;
    let outsider = User::factory().editor().create().await?;
    let notifications = notification::fake();

    app.halogen()
        .tenant(&forge)
        .post_message::<PostResource>(
            post.id,
            MessageInput::new("Who reviews the firmware story?")
                .mention(&reviewer)
                .mention(&outsider),
        )
        .acting_as_staff(&writer)
        .await
        .assert_status(201);
    notifications.assert_not_notified(&outsider);
    notifications.assert_discussion_notified(&reviewer);

    forge.users().detach(&reviewer).await?;
    notifications.deliver_discussion_notification(&reviewer).await?;
    assert_eq!(
        DatabaseNotification::query()
            .filter(DatabaseNotification::user_id.eq(reviewer.id))
            .count()
            .await?,
        0
    );
    Ok(())
}

#[laravel::test]
async fn a_reply_notifies_the_thread_and_whom_it_mentions(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let (writer, reviewer, post) = in_review().await?;
    let chief = staff(Role::Admin).await?;
    let asked = app
        .halogen()
        .tenant(&forge)
        .post_message::<PostResource>(post.id, MessageInput::new("Can I cut the benchmarks?"))
        .acting_as_staff(&writer)
        .await;
    let asked: DiscussionPosted = serde_json::from_value(asked.json())?;
    let notifications = notification::fake();

    app.halogen()
        .tenant(&forge)
        .post_message::<PostResource>(
            post.id,
            MessageInput::new("Keep them. @Linh, shall we cut the intro instead?")
                .reply_to(&asked.message.id)
                .mention(&chief),
        )
        .acting_as_staff(&reviewer)
        .await
        .assert_status(201);

    notifications
        .assert_discussion_notified(&writer)
        .assert_discussion_notified(&chief)
        .assert_not_notified(&reviewer);
    Ok(())
}

#[laravel::test]
async fn each_reader_opens_the_post_from_the_notification_through_the_page_they_reach(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let (writer, reviewer, post) = in_review().await?;
    let chief = staff(Role::Admin).await?;
    let notifications = notification::fake();
    app.halogen()
        .tenant(&forge)
        .post_message::<PostResource>(
            post.id,
            MessageInput::new("@Bao, @Linh: the benchmarks stay.")
                .mention(&writer)
                .mention(&chief),
        )
        .acting_as_staff(&reviewer)
        .await
        .assert_status(201);
    notifications.deliver_discussion_notification(&writer).await?;
    notifications.deliver_discussion_notification(&chief).await?;

    // Bao, a contributor, reaches his post through its edit page alone, and the editor-in-chief through its View page.
    for (reader, page) in [
        (&writer, format!("/admin/forge/posts/{}/edit", post.id)),
        (&chief, format!("/admin/forge/posts/{}", post.id)),
    ] {
        let delivered = DatabaseNotification::query()
            .filter(DatabaseNotification::user_id.eq(reader.id))
            .first()
            .await?
            .expect("the notification is delivered");
        let url = delivered.data.0.actions[0]
            .url
            .clone()
            .expect("the notification opens the post");
        assert!(url.ends_with(&page), "{url} leads to {page}");
        app.get(page).acting_as_staff(reader).await.assert_ok();
    }
    Ok(())
}

#[laravel::test]
async fn a_queued_notification_to_someone_who_lost_the_post_is_dropped(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let (writer, reviewer, post) = in_review().await?;
    let chief = staff(Role::Admin).await?;
    let notifications = notification::fake();
    app.halogen()
        .tenant(&forge)
        .post_message::<PostResource>(
            post.id,
            MessageInput::new("Can you both check the table?")
                .mention(&reviewer)
                .mention(&chief),
        )
        .acting_as_staff(&writer)
        .await
        .assert_status(201);

    // The reviewer leaves the desk and freelances before the queue delivers: he no longer reads the post.
    let mut demoted = reviewer.clone();
    update!(demoted {
        role: Role::Contributor
    })
    .await?;
    notifications.deliver_discussion_notification(&demoted).await?;
    notifications.deliver_discussion_notification(&chief).await?;

    let delivered = |user: &User| {
        DatabaseNotification::query()
            .filter(DatabaseNotification::user_id.eq(user.id))
            .count()
    };
    assert_eq!(
        delivered(&reviewer).await?,
        0,
        "the notification to a reader who lost the post is dropped"
    );
    assert_eq!(delivered(&chief).await?, 1, "the editor-in-chief still reads the post");
    Ok(())
}

#[laravel::test]
async fn the_editors_whom_a_contributor_asks_get_an_email_too(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let (writer, reviewer, post) = in_review().await?;
    let chief = staff(Role::Admin).await?;
    let notifications = notification::fake();
    let mails = mail::fake();
    let asked = app
        .halogen()
        .tenant(&forge)
        .post_message::<PostResource>(
            post.id,
            MessageInput::new("Can I cut the benchmarks?")
                .mention(&reviewer)
                .mention(&chief),
        )
        .acting_as_staff(&writer)
        .await;
    let asked: DiscussionPosted = serde_json::from_value(asked.json())?;

    // The reviewer leaves the desk before the queue delivers, so only the editor-in-chief is mailed, with the link to
    // the post's page that she opens.
    let mut demoted = reviewer.clone();
    update!(demoted {
        role: Role::Contributor
    })
    .await?;
    notifications.deliver_discussion_notification(&demoted).await?;
    notifications.deliver_discussion_notification(&chief).await?;
    mails
        .assert_discussion_mailed(&chief)
        .assert_discussion_not_mailed(&reviewer)
        .assert_sent_where::<DiscussionEmail>(|email| {
            email.subject().contains("WebAssembly components in practice")
                && email
                    .mailable()
                    .url
                    .ends_with(&format!("/admin/forge/posts/{}", post.id))
        });

    // A reply rings the writer's bell but mails nobody.
    app.halogen()
        .tenant(&forge)
        .post_message::<PostResource>(post.id, MessageInput::new("Keep them.").reply_to(&asked.message.id))
        .acting_as_staff(&chief)
        .await
        .assert_status(201);
    notifications.deliver_discussion_notification(&writer).await?;
    mails.assert_discussion_not_mailed(&writer);
    assert_eq!(
        DatabaseNotification::query()
            .filter(DatabaseNotification::user_id.eq(writer.id))
            .count()
            .await?,
        1
    );
    Ok(())
}

#[laravel::test]
async fn an_email_waiting_on_the_queue_to_someone_who_lost_the_post_is_dropped(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let (writer, reviewer, post) = in_review().await?;
    let chief = staff(Role::Admin).await?;
    let notifications = notification::fake();
    let mails = mail::fake();
    let emails = queue::fake().only::<SendDiscussionEmail>();
    app.halogen()
        .tenant(&forge)
        .post_message::<PostResource>(
            post.id,
            MessageInput::new("Can I cut the benchmarks?")
                .mention(&reviewer)
                .mention(&chief),
        )
        .acting_as_staff(&writer)
        .await
        .assert_status(201);
    notifications.deliver_discussion_notification(&reviewer).await?;
    notifications.deliver_discussion_notification(&chief).await?;
    let waiting: Vec<SendDiscussionEmail> = emails
        .pushed::<SendDiscussionEmail>()
        .iter()
        .map(|pushed| pushed.job().clone())
        .collect();
    assert_eq!(waiting.len(), 2, "both editors' emails wait on the queue");
    drop(emails);

    // The reviewer leaves the desk after his bell rang but before the queue sends his email.
    let mut demoted = reviewer.clone();
    update!(demoted {
        role: Role::Contributor
    })
    .await?;
    for email in waiting {
        email.dispatch_sync().await?;
    }
    mails
        .assert_discussion_mailed(&chief)
        .assert_discussion_not_mailed(&reviewer);
    Ok(())
}

#[laravel::test]
async fn a_messages_markdown_runs_no_script_and_drops_a_javascript_link(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let (writer, _, post) = in_review().await?;

    let posted = app
        .halogen()
        .tenant(&forge)
        .post_message::<PostResource>(
            post.id,
            MessageInput::new("<script>alert(1)</script>\n\nSee [the draft](javascript:alert(1)) before Friday."),
        )
        .acting_as_staff(&writer)
        .await;

    posted.assert_status(201);
    let posted: DiscussionPosted = serde_json::from_value(posted.json())?;
    let html = posted.message.body_html;
    assert!(!html.contains("<script"), "{html}");
    assert!(html.contains("&lt;script&gt;"), "the tag shows as text: {html}");
    assert!(!html.contains("href=\"javascript:"), "the link is dropped: {html}");
    assert!(
        html.contains("the draft") && html.contains("before Friday"),
        "its text stays: {html}"
    );
    Ok(())
}

#[laravel::test]
async fn a_message_tells_the_posts_other_browsers_by_its_id_alone(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let (writer, _, post) = in_review().await?;
    let broadcasts = broadcast::fake();

    app.halogen()
        .tenant(&forge)
        .post_message::<PostResource>(post.id, MessageInput::new("Ready for another look."))
        .acting_as_staff(&writer)
        .await
        .assert_status(201);

    broadcasts.assert_discussion_broadcast::<PostResource, User>(post.id);
    Ok(())
}
