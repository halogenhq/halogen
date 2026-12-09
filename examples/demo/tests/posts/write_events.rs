//! The write events of a post's saves, the activity log's entries that commit with them, and the
//! reindex that a save starts, which knows who saved and under which title.

use app::admin::resources::PostResource;
use app::models::{Post, Tag, User};
use halogen::action::DeleteAction;
use halogen::events::{FieldChange, RecordCreated, RecordDeleted, RecordUpdated};
use halogen::testing::prelude::*;
use laravel::event;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::Value;

use crate::edit_of;
use crate::support::ActingAsStaff;
use crate::support::{draft, forge, new_post};

fn change(field: &str, old: Value, new: Value) -> FieldChange {
    FieldChange {
        field: field.into(),
        old,
        new,
    }
}

#[laravel::test]
async fn each_write_dispatches_its_event(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let events = event::fake();

    app.halogen()
        .tenant(&forge)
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
        .tenant(&forge)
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
        .tenant(&forge)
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
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let post = draft(&editor, "Same").await?;
    let events = event::fake();

    app.halogen()
        .tenant(&forge)
        .update::<PostResource>(post.id, edit_of(&post).set(Post::title, "Same"))
        .acting_as_staff(&editor)
        .await
        .assert_redirect();
    events.assert_not_dispatched::<RecordUpdated>();
    Ok(())
}

#[laravel::test]
async fn a_save_leaves_its_entry_in_the_activity_log(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let post = draft(&editor, "Mine").await?;

    app.halogen()
        .tenant(&forge)
        .update::<PostResource>(post.id, edit_of(&post).set(Post::title, "Fresh"))
        .acting_as_staff(&editor)
        .await
        .assert_redirect();
    app.halogen()
        .tenant(&forge)
        .assert_activity_logged::<PostResource>(&post.id, |entry| {
            entry.event == ActivityEvent::Updated
                && entry.actor.as_ref().is_some_and(|actor| actor.id == editor.id)
                && entry.changes == [change("title", json!("Mine"), json!("Fresh"))]
        })
        .await;
    Ok(())
}

#[laravel::test]
async fn a_save_that_rolls_back_leaves_no_entry(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    draft(&editor, "Taken").await?;
    let post = draft(&editor, "Mine").await?;

    // `after_save` finds the slug taken, and the write, its entry and its reindex roll back.
    app.halogen()
        .tenant(&forge)
        .update::<PostResource>(post.id, edit_of(&post).set(Post::title, "Taken"))
        .acting_as_staff(&editor)
        .await
        .assert_redirect();
    assert_eq!(Post::find_or_fail(post.id).await?.title, "Mine");
    app.halogen()
        .tenant(&forge)
        .assert_activity_not_logged::<PostResource>(&post.id)
        .await;
    Ok(())
}

#[laravel::test]
async fn the_reindex_that_a_save_starts_knows_who_saved_and_under_which_title(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let post = draft(&editor, "Mine").await?;

    app.halogen()
        .tenant(&forge)
        .update::<PostResource>(post.id, edit_of(&post).set(Post::title, "Edited"))
        .acting_as_staff(&editor)
        .await
        .assert_redirect();
    // The job writes its own entry, under its own name, as the staff member who saved, under the title that
    // the save ran under, which it reads with `halogen::tenancy::key`.
    app.halogen()
        .tenant(&forge)
        .assert_activity_logged::<PostResource>(&post.id, |entry| {
            entry.event == ActivityEvent::Action("reindexed".into())
                && entry.actor.as_ref().is_some_and(|actor| actor.id == editor.id)
                && entry.tenant == Some(forge.id.to_string())
        })
        .await;
    Ok(())
}

#[laravel::test]
async fn the_tags_that_a_save_links_are_in_its_changes(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let rust = create!(Tag {
        publication: &forge,
        name: "Rust",
        handle: "rust"
    })
    .await?;
    let react = create!(Tag {
        publication: &forge,
        name: "React",
        handle: "react"
    })
    .await?;
    let events = event::fake();

    app.halogen()
        .tenant(&forge)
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
        .tenant(&forge)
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
