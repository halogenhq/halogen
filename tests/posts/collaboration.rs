//! A post's article, which its writer and its editor write together during review: their edits
//! meet in a draft that changes no post until one of them saves, only those who may edit the post
//! join it, and a draft that nobody touched for a month goes with the schedule's `halogen:prune`.

use app::admin::resources::PostResource;
use app::models::{CollaborationDraft, Post, Role, User};
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use halogen::schema::CollaborationSync;
use halogen::testing::prelude::*;
use laravel::Application;
use laravel::broadcast;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;
use yrs::updates::decoder::Decode;
use yrs::{Doc, GetString, ReadTxn, StateVector, Text, Transact, Update};

use crate::support::{ActingAsStaff, staff};

/// The application as it runs with Reverb, which relays the draft's updates.
fn with_reverb() -> Application {
    app::testing::configure()
        .with_envs([
            ("BROADCAST_CONNECTION", "reverb"),
            ("REVERB_APP_ID", "forge"),
            ("REVERB_APP_KEY", "forge-key"),
            ("REVERB_APP_SECRET", "forge-secret"),
            ("REVERB_HOST", "ws.theforge.test"),
            ("REVERB_PORT", "443"),
            ("REVERB_SCHEME", "https"),
        ])
        .create()
}

/// A contributor's post in review, with the editor who reviews it.
async fn in_review() -> laravel::Result<(User, User, Post)> {
    let (writer, editor) = (staff(Role::Contributor).await?, staff(Role::Editor).await?);
    let post = create!(Post::factory() { user: &writer, reviewer_id: Some(editor.id), content: "<p>Begin small.</p>" })
        .await?;
    Ok((writer, editor, post))
}

/// The document as the first browser starts it, and that update.
fn started(text: &str) -> (Doc, Vec<u8>) {
    let doc = Doc::new();
    doc.get_or_insert_text("default")
        .insert(&mut doc.transact_mut(), 0, text);
    let update = doc.transact().encode_state_as_update_v1(&StateVector::default());
    (doc, update)
}

/// The draft's text, as a browser that joins reads it.
async fn draft_text(app: &Application, user: &User, post: &Post) -> laravel::Result<String> {
    let response = app
        .halogen()
        .collaboration_draft::<PostResource>(post.id, Post::content)
        .acting_as_staff(user)
        .await;
    response.assert_ok();
    let sync: CollaborationSync = serde_json::from_value(response.json())?;
    let update = STANDARD.decode(sync.update.expect("the document has a draft"))?;
    let doc = Doc::new();
    let text = doc.get_or_insert_text("default");
    let mut txn = doc.transact_mut();
    txn.apply_update(Update::decode_v1(&update)?)?;
    Ok(text.get_string(&txn))
}

#[laravel::test(app = with_reverb)]
async fn the_writer_and_the_editor_meet_in_a_draft_that_changes_no_post(app: Application) -> laravel::Result<()> {
    let (writer, editor, post) = in_review().await?;
    let broadcasts = broadcast::fake();

    let (doc, first) = started("Begin small.");
    app.halogen()
        .start_draft::<PostResource>(post.id, Post::content, &first)
        .acting_as_staff(&writer)
        .await
        .assert_json_path("accepted", true);
    // A second browser that opens the form meanwhile finds the draft started, and loads it instead.
    app.halogen()
        .start_draft::<PostResource>(post.id, Post::content, &first)
        .acting_as_staff(&editor)
        .await
        .assert_json_path("accepted", false);

    let before = doc.transact().state_vector();
    doc.get_or_insert_text("default")
        .insert(&mut doc.transact_mut(), 12, " Measure first.");
    let edit = doc.transact().encode_state_as_update_v1(&before);
    app.halogen()
        .sync_draft::<PostResource>(post.id, Post::content, &edit)
        .acting_as_staff(&editor)
        .await
        .assert_json_path("accepted", true);

    broadcasts.assert_draft_synced::<PostResource, User>(post.id, Post::content);
    assert_eq!(draft_text(&app, &writer, &post).await?, "Begin small. Measure first.");
    let stored = Post::find(post.id).await?.expect("the post exists");
    assert_eq!(
        stored.content.as_deref(),
        Some("<p>Begin small.</p>"),
        "syncing saves nothing"
    );
    assert_eq!(stored.lock_version, post.lock_version);
    Ok(())
}

#[laravel::test(app = with_reverb)]
async fn only_those_who_may_edit_the_post_join_its_document(app: Application) -> laravel::Result<()> {
    let (writer, _, post) = in_review().await?;
    let (viewer, colleague) = (staff(Role::Viewer).await?, staff(Role::Contributor).await?);
    let broadcasts = broadcast::fake();
    let (_, first) = started("Begin small.");

    // The board reads the post but edits none, and another writer doesn't reach it at all.
    for (reader, refused) in [(&viewer, 403), (&colleague, 404)] {
        app.halogen()
            .collaboration_draft::<PostResource>(post.id, Post::content)
            .acting_as_staff(reader)
            .await
            .assert_status(refused);
        app.halogen()
            .start_draft::<PostResource>(post.id, Post::content, &first)
            .acting_as_staff(reader)
            .await
            .assert_status(refused);
    }
    broadcasts.assert_draft_not_synced::<PostResource, User>(post.id, Post::content);
    assert_eq!(CollaborationDraft::query().count().await?, 0);

    let channel = format!("private-halogen-collaboration.admin.posts.{}.content", post.id);
    let subscribe = |user: &User| {
        app.post("/admin/broadcasting/auth")
            .json(json!({ "socket_id": "1234.5678", "channel_name": channel }))
            .acting_as_staff(user)
    };
    subscribe(&viewer).await.assert_forbidden();
    subscribe(&writer).await.assert_ok();
    Ok(())
}

#[laravel::test]
async fn halogen_prune_deletes_a_draft_left_idle_for_a_month(app: Application) -> laravel::Result<()> {
    let (writer, _, post) = in_review().await?;
    let (_, first) = started("Begin small.");
    app.halogen()
        .start_draft::<PostResource>(post.id, Post::content, &first)
        .acting_as_staff(&writer)
        .await
        .assert_json_path("accepted", true);

    app.travel(29.days());
    app.command("halogen:prune")
        .await
        .assert_successful()
        .assert_error_output_contains("Deleted 0 collaborative drafts");
    assert_eq!(CollaborationDraft::query().count().await?, 1);

    app.travel(2.days());
    app.command("halogen:prune")
        .await
        .assert_successful()
        .assert_error_output_contains("Deleted 1 collaborative drafts");
    assert_eq!(CollaborationDraft::query().count().await?, 0);
    Ok(())
}
