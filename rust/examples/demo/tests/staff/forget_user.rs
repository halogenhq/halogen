//! What the newsroom erases of a colleague who asks for it, whose account stays until an admin deletes it, and of one
//! who deletes their own.

use app::admin::resources::PostResource;
use app::models::{ActivityEntry, DiscussionMessage, Post, Role, SavedView, User};
use halogen::schema::props::TableState;
use halogen::testing::prelude::*;
use laravel::db::Json;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

use crate::support::{draft, edit_of, forge, staff};

async fn message(post: &Post, author: &User, body: &str, mentions: &[&User]) -> laravel::Result<DiscussionMessage> {
    create!(DiscussionMessage {
        user_id: author.id,
        panel: "/admin",
        context_type: "posts",
        context_key: post.id.to_string(),
        body,
        mentions: Json(mentions.iter().map(|user| json!(user.id)).collect::<Vec<Value>>()),
    })
    .await
}

#[laravel::test]
async fn a_colleague_is_erased_from_what_the_panel_keeps_and_the_others_stay(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let leaver = staff(Role::Editor).await?;
    let colleague = staff(Role::Editor).await?;
    let post = draft(&leaver, "How the index moved to Postgres").await?;
    let theirs = message(
        &post,
        &leaver,
        "I'll check the numbers, ask me on 555-0142.",
        &[&colleague],
    )
    .await?;
    let others = message(&post, &colleague, "@Leaver, and the charts?", &[&colleague, &leaver]).await?;
    for user in [&leaver, &colleague] {
        create!(SavedView {
            user_id: user.id,
            panel: "/admin",
            resource: "posts",
            name: "Mine",
            state: Json(TableState {
                query: String::new(),
                layout: None,
            }),
            shared: false,
            is_default: false,
        })
        .await?;
    }
    app.halogen()
        .tenant(&forge)
        .update::<PostResource>(post.id, edit_of(&post).set(Post::title, "How the index moved"))
        .acting_as_past_challenge(&leaver)
        .await
        .assert_redirect();

    app.command(&format!("halogen:forget-user {}", leaver.id))
        .await
        .assert_successful();

    let theirs = DiscussionMessage::find_or_fail(theirs.id).await?;
    assert_eq!((theirs.user_id, theirs.body.as_str()), (None, ""));
    assert!(theirs.mentions.0.is_empty());
    assert!(theirs.deleted_at.is_some());
    let others = DiscussionMessage::find_or_fail(others.id).await?;
    assert_eq!(others.user_id, Some(colleague.id));
    assert_eq!(others.mentions.0, [json!(colleague.id)]);
    assert!(others.deleted_at.is_none());
    let views = SavedView::query().pluck(SavedView::user_id).await?;
    assert!(!views.contains(&leaver.id) && views.contains(&colleague.id));
    assert!(
        !ActivityEntry::query()
            .filter(ActivityEntry::user_id.eq(leaver.id))
            .exists()
            .await?
    );
    app.halogen()
        .tenant(&forge)
        .assert_activity_logged::<PostResource>(&post.id, |entry| entry.actor.is_none())
        .await;
    assert!(User::find(leaver.id).await?.is_some());
    Ok(())
}

#[laravel::test]
async fn an_id_that_is_no_users_key_erases_nothing(app: Application) -> laravel::Result<()> {
    app.command("halogen:forget-user leaver@example.com")
        .await
        .assert_failed();
    Ok(())
}
