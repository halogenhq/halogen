//! The write events of a post's saves, the audit log that commits with them, and the reindex that a
//! save starts, which knows who saved.

use app::admin::resources::PostResource;
use app::models::{AuditEntry, Post, Tag, User};
use halogen::action::DeleteAction;
use halogen::events::{FieldChange, RecordCreated, RecordDeleted, RecordUpdated};
use halogen::testing::prelude::*;
use laravel::event;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::Value;

use crate::edit_of;
use crate::support::ActingAsStaff;
use crate::support::{draft, new_post};

fn change(field: &str, old: Value, new: Value) -> FieldChange {
    FieldChange {
        field: field.into(),
        old,
        new,
    }
}

#[laravel::test]
async fn each_write_dispatches_its_event(app: Application) -> laravel::Result<()> {
    let editor = User::factory().create().await?;
    let events = event::fake();

    app.halogen()
        .store::<PostResource>(new_post(&editor, "Hello"))
        .acting_as_staff(&editor)
        .await
        .assert_redirect();
    let post = Post::query().filter(Post::title.eq("Hello")).first_or_fail().await?;
    assert_write_event::<RecordCreated>(&events, |event| {
        event.panel == "/admin"
            && event.resource == "posts"
            && event.key == json!(post.id)
            && event.actor == json!(editor.id)
            && event.change("title") == Some(&change("title", json!(null), json!("Hello")))
    });

    app.halogen()
        .update::<PostResource>(
            post.id,
            edit_of(&post)
                .set(Post::title, "Hello again")
                .set(Post::reading_time, None),
        )
        .acting_as_staff(&editor)
        .await
        .assert_redirect();
    assert_write_event::<RecordUpdated>(&events, |event| {
        event.key == json!(post.id) && event.changes == [change("title", json!("Hello"), json!("Hello again"))]
    });

    app.halogen()
        .call_action::<PostResource, DeleteAction>(post.id, ())
        .acting_as_staff(&editor)
        .await
        .assert_redirect();
    assert_write_event::<RecordDeleted>(&events, |event| {
        event.key == json!(post.id)
            && event.change("title") == Some(&change("title", json!("Hello again"), json!(null)))
    });
    Ok(())
}

#[laravel::test]
async fn an_update_that_changes_nothing_dispatches_no_event(app: Application) -> laravel::Result<()> {
    let editor = User::factory().create().await?;
    let post = draft(&editor, "Same").await?;
    let events = event::fake();

    app.halogen()
        .update::<PostResource>(post.id, edit_of(&post).set(Post::title, "Same"))
        .acting_as_staff(&editor)
        .await
        .assert_redirect();
    events.assert_not_dispatched::<RecordUpdated>();
    Ok(())
}

#[laravel::test]
async fn an_audit_entry_commits_and_rolls_back_with_the_write(app: Application) -> laravel::Result<()> {
    let editor = User::factory().create().await?;
    draft(&editor, "Taken").await?;
    let post = draft(&editor, "Mine").await?;
    let audited = || AuditEntry::query().filter(AuditEntry::record_key.eq(post.id.to_string()));

    app.halogen()
        .update::<PostResource>(post.id, edit_of(&post).set(Post::title, "Fresh"))
        .acting_as_staff(&editor)
        .await
        .assert_redirect();
    let entry = audited()
        .filter(AuditEntry::event.eq("updated"))
        .first_or_fail()
        .await?;
    assert_eq!(
        (entry.panel.as_str(), entry.resource.as_str(), entry.actor),
        ("/admin", "posts", Some(editor.id.to_string()))
    );
    assert_eq!(entry.changes.0, [change("title", json!("Mine"), json!("Fresh"))]);

    // `after_save` finds the slug taken, and the write, its audit entry and its reindex roll back.
    let entries = audited().count().await?;
    app.halogen()
        .update::<PostResource>(post.id, edit_of(&post).set(Post::title, "Taken"))
        .acting_as_staff(&editor)
        .await
        .assert_redirect();
    assert_eq!(Post::find_or_fail(post.id).await?.title, "Fresh");
    assert_eq!(audited().count().await?, entries);
    Ok(())
}

#[laravel::test]
async fn the_reindex_that_a_save_starts_knows_who_saved(app: Application) -> laravel::Result<()> {
    let editor = User::factory().create().await?;
    let post = draft(&editor, "Mine").await?;

    app.halogen()
        .update::<PostResource>(post.id, edit_of(&post).set(Post::title, "Edited"))
        .acting_as_staff(&editor)
        .await
        .assert_redirect();
    let reindexed = AuditEntry::query()
        .filter(AuditEntry::event.eq("reindexed"))
        .filter(AuditEntry::record_key.eq(post.id.to_string()))
        .first_or_fail()
        .await?;
    assert_eq!(
        (reindexed.panel.as_str(), reindexed.actor),
        ("/admin", Some(editor.id.to_string()))
    );
    Ok(())
}

#[laravel::test]
async fn the_tags_that_a_save_links_are_in_its_changes(app: Application) -> laravel::Result<()> {
    let editor = User::factory().create().await?;
    let rust = create!(Tag {
        name: "Rust",
        handle: "rust"
    })
    .await?;
    let react = create!(Tag {
        name: "React",
        handle: "react"
    })
    .await?;
    let events = event::fake();

    app.halogen()
        .store::<PostResource>(new_post(&editor, "Tagged").set_relationship(Post::tags, [rust.id]))
        .acting_as_staff(&editor)
        .await
        .assert_redirect();
    let post = Post::query().filter(Post::title.eq("Tagged")).first_or_fail().await?;
    assert_write_event::<RecordCreated>(&events, |event| {
        event.change("tags") == Some(&change("tags", json!(null), json!([rust.id.to_string()])))
    });

    // An update that changes only the links is a change, with their keys before and after.
    app.halogen()
        .update::<PostResource>(post.id, edit_of(&post).set_relationship(Post::tags, [react.id]))
        .acting_as_staff(&editor)
        .await
        .assert_redirect();
    assert_write_event::<RecordUpdated>(&events, |event| {
        event.key == json!(post.id)
            && event.changes
                == [change(
                    "tags",
                    json!([rust.id.to_string()]),
                    json!([react.id.to_string()]),
                )]
    });
    Ok(())
}
