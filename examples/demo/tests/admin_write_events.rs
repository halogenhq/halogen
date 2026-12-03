//! The panel's write events and the actor in the request's context (D25).

use app::admin::resources::{PostResource, UserResource};
use app::models::{AuditEntry, Post, Tag, User};
use halogen::action::DeleteAction;
use halogen::events::{FieldChange, MASKED, RecordCreated, RecordDeleted, RecordUpdated};
use halogen::testing::prelude::*;
use laravel::event;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::Value;

#[laravel::test]
async fn each_write_dispatches_its_event(app: Application) -> laravel::Result<()> {
    let ann = User::factory().create().await?;
    let events = event::fake();

    app.halogen()
        .store::<PostResource>(FormData::new().set(Post::user_id, ann.id).set(Post::title, "Hello"))
        .acting_as(&ann)
        .await
        .assert_redirect();
    let post = Post::query().filter(Post::title.eq("Hello")).first_or_fail().await?;
    assert_write_event::<RecordCreated>(&events, |event| {
        event.panel == "/admin"
            && event.resource == "posts"
            && event.key == json!(post.id)
            && event.actor == json!(ann.id)
            && event.change("title") == Some(&change("title", json!(null), json!("Hello")))
    });

    app.halogen()
        .update::<PostResource>(
            post.id,
            FormData::new().set(Post::title, "Hello again").set(Post::body, None),
        )
        .acting_as(&ann)
        .await
        .assert_redirect();
    assert_write_event::<RecordUpdated>(&events, |event| {
        event.key == json!(post.id) && event.changes == [change("title", json!("Hello"), json!("Hello again"))]
    });

    app.halogen()
        .call_action::<PostResource, DeleteAction>(post.id, ())
        .acting_as(&ann)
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
    let ann = User::factory().create().await?;
    let post = create!(Post::factory() { user: &ann, title: "Same" }).await?;
    let events = event::fake();
    app.halogen()
        .update::<PostResource>(post.id, FormData::new().set(Post::title, "Same"))
        .acting_as(&ann)
        .await
        .assert_redirect();
    events.assert_not_dispatched::<RecordUpdated>();
    Ok(())
}

#[laravel::test]
async fn secrets_are_masked_in_the_changes(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let tess = create!(User::factory() { name: "Tess", recovery_code: "rc_secret" }).await?;
    let events = event::fake();

    app.halogen()
        .update::<UserResource>(
            tess.id,
            FormData::new()
                .set(User::name, "Tessa")
                .set(User::email, &tess.email)
                .set(User::password, "a new password")
                .set(User::recovery_code, "rc_rotated"),
        )
        .acting_as(&admin)
        .await
        .assert_redirect();
    assert_write_event::<RecordUpdated>(&events, |event| {
        event.actor == json!(admin.id)
            && event.changes
                == [
                    change("name", json!("Tess"), json!("Tessa")),
                    change("password", json!(MASKED), json!(MASKED)),
                    change("recovery_code", json!(MASKED), json!(MASKED)),
                ]
    });
    Ok(())
}

#[laravel::test]
async fn an_audit_entry_commits_and_rolls_back_with_the_write(app: Application) -> laravel::Result<()> {
    let ann = User::factory().create().await?;
    create!(Post::factory() { user: &ann, title: "Taken" }).await?;
    let post = create!(Post::factory() { user: &ann, title: "Mine" }).await?;
    let audited = || AuditEntry::query().filter(AuditEntry::record_key.eq(post.id.to_string()));

    app.halogen()
        .update::<PostResource>(post.id, FormData::new().set(Post::title, "Fresh"))
        .acting_as(&ann)
        .await
        .assert_redirect();
    let entry = audited()
        .filter(AuditEntry::event.eq("updated"))
        .first_or_fail()
        .await?;
    assert_eq!(
        (entry.panel.as_str(), entry.resource.as_str(), entry.actor),
        ("/admin", "posts", Some(ann.id.to_string()))
    );
    assert_eq!(entry.changes.0, [change("title", json!("Mine"), json!("Fresh"))]);

    // `after_save` finds the slug taken, and the write, its audit entry and its job roll back.
    let entries = audited().count().await?;
    app.halogen()
        .update::<PostResource>(post.id, FormData::new().set(Post::title, "Taken"))
        .acting_as(&ann)
        .await
        .assert_redirect();
    assert_eq!(Post::find_or_fail(post.id).await?.title, "Fresh");
    assert_eq!(audited().count().await?, entries);
    Ok(())
}

#[laravel::test]
async fn a_job_that_a_save_starts_knows_the_actor(app: Application) -> laravel::Result<()> {
    let ann = User::factory().create().await?;
    let post = create!(Post::factory() { user: &ann, title: "Mine" }).await?;

    app.halogen()
        .update::<PostResource>(post.id, FormData::new().set(Post::title, "Edited"))
        .acting_as(&ann)
        .await
        .assert_redirect();
    let note = AuditEntry::query()
        .filter(AuditEntry::event.eq("post_saved"))
        .filter(AuditEntry::record_key.eq(post.id.to_string()))
        .first_or_fail()
        .await?;
    assert_eq!((note.panel.as_str(), note.actor), ("/admin", Some(ann.id.to_string())));
    Ok(())
}

fn change(field: &str, old: Value, new: Value) -> FieldChange {
    FieldChange {
        field: field.into(),
        old,
        new,
    }
}

#[laravel::test]
async fn the_records_that_a_save_links_are_in_its_changes(app: Application) -> laravel::Result<()> {
    let ann = User::factory().create().await?;
    let rust = Tag::create().name("Rust").await?;
    let react = Tag::create().name("React").await?;
    let events = event::fake();

    app.halogen()
        .store::<PostResource>(
            FormData::new()
                .set(Post::user_id, ann.id)
                .set(Post::title, "Tagged")
                .set_relationship(Post::tags, [rust.id]),
        )
        .acting_as(&ann)
        .await
        .assert_redirect();
    let post = Post::query().filter(Post::title.eq("Tagged")).first_or_fail().await?;
    assert_write_event::<RecordCreated>(&events, |event| {
        event.change("tags") == Some(&change("tags", json!(null), json!([rust.id.to_string()])))
    });

    // An update that changes only the links is a change, with their keys before and after.
    app.halogen()
        .update::<PostResource>(
            post.id,
            FormData::new()
                .set(Post::title, "Tagged")
                .set_relationship(Post::tags, [react.id]),
        )
        .acting_as(&ann)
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
