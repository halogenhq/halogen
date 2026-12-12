//! A reader's comment, which the website saves outside the panel: it waits in the title's queue with the address
//! it came from, and the website announces it on the title's comments channel, which the queue follows.

use app::events::CommentPosted;
use app::models::{Comment, CommentStatus, Post, Role, Visibility};
use laravel::Application;
use laravel::broadcast;
use laravel::model::create;
use laravel::testing::prelude::*;

use crate::support::{forge, staff};

/// A published post of The Forge's that anyone reads.
async fn public_post() -> laravel::Result<Post> {
    let author = staff(Role::Author).await?;
    create!(Post::factory().published() { publication: &forge().await?, user: &author, title: "Async closures" }).await
}

#[laravel::test]
async fn a_readers_comment_waits_for_a_moderator_and_tells_the_queue(app: Application) -> laravel::Result<()> {
    let post = public_post().await?;
    let broadcasts = broadcast::fake();

    app.post(format!("/posts/{}/comments", post.id))
        .with_ip([203, 0, 113, 7])
        .json(json!({ "author_name": "Mai", "author_email": "Mai@Example.com", "body": "Does this hold on 1.85?" }))
        .await
        .assert_status(201)
        .assert_exact_json(json!({ "status": "pending" }));

    let comment = Comment::query()
        .filter(Comment::post_id.eq(post.id))
        .first_or_fail()
        .await?;
    assert_eq!(comment.status, CommentStatus::Pending);
    assert_eq!(comment.author_email, "mai@example.com");
    assert_eq!(comment.ip_address.as_deref(), Some("203.0.113.7"));
    // The title's channel, by the comment's ID alone, which every member of its staff may hear.
    broadcasts.assert_broadcasted_where::<CommentPosted>(|event| {
        event.channels == ["private-comments.forge"] && event.payload == json!({ "comment": comment.id })
    });
    Ok(())
}

#[laravel::test]
async fn the_website_takes_comments_on_a_public_post_that_takes_them(app: Application) -> laravel::Result<()> {
    let post = public_post().await?;
    let closed = create!(Post::factory().published() { publication: &forge().await?, comments_enabled: false }).await?;
    let members = create!(Post::factory().published() {
        publication: &forge().await?,
        visibility: Visibility::Members,
    })
    .await?;
    let draft = create!(Post::factory() { publication: &forge().await?, title: "Unfinished" }).await?;
    let broadcasts = broadcast::fake();
    let comments = Comment::query().count().await?;
    let comment = json!({ "author_name": "Mai", "author_email": "mai@example.com", "body": "First!" });

    for refused in [&closed, &members, &draft] {
        app.post(format!("/posts/{}/comments", refused.id))
            .json(comment.clone())
            .await
            .assert_not_found();
    }
    app.post(format!("/posts/{}/comments", post.id))
        .json(json!({ "author_name": "", "author_email": "mai", "body": "" }))
        .await
        .assert_invalid(&["author_name", "author_email", "body"]);
    assert_eq!(Comment::query().count().await?, comments);
    broadcasts.assert_nothing_broadcasted();
    Ok(())
}
