//! A writer and an editor co-edit a post: a save that another save overtook writes nothing, and the
//! edit page receives the post's current values to merge. `lock_version` counts the saves, and two
//! saves at once end in one save and one conflict on every engine.

use app::admin::resources::PostResource;
use app::models::{Post, Tag, User};
use halogen::Status;
use halogen::events::RecordUpdated;
use halogen::testing::prelude::*;
use laravel::event;
use laravel::model::create;
use laravel::task;
use laravel::testing::prelude::*;
use serde_json::Value;

use crate::edit_of;
use crate::support::{ActingAsStaff, forge};

/// The version of the post that the edit page shows.
async fn version_on_edit(app: &Application, user: &User, post: &Post) -> Value {
    let forge = forge().await.expect("The Forge");
    let page = app
        .halogen()
        .tenant(&forge)
        .edit::<PostResource>(post.id)
        .acting_as_staff(user)
        .await
        .assert_halogen();
    page.prop("record.version")
        .cloned()
        .expect("the edit page's record has a version")
}

#[laravel::test]
async fn a_save_that_another_save_overtook_writes_nothing(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let author = User::factory()
        .has(User::publications, &forge)
        .author()
        .create()
        .await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let post = create!(Post::factory() { user: &author, title: "Mine", excerpt: "Original" })
        .recycle(&forge)
        .await?;
    let edit = app.halogen().tenant(&forge).edit_url::<PostResource>(post.id);
    let opened = version_on_edit(&app, &author, &post).await;
    assert_eq!(opened, json!(0), "the version is the save counter");

    // The editor saves first, from the same version.
    app.halogen()
        .tenant(&forge)
        .update::<PostResource>(
            post.id,
            edit_of(&post).set(Post::title, "Theirs").version(opened.clone()),
        )
        .acting_as_staff(&editor)
        .from(&edit)
        .await
        .assert_redirect_to(&edit);
    let current = version_on_edit(&app, &author, &post).await;
    assert_eq!(current, json!(1), "a save counts in the version");
    assert_eq!(Post::find_or_fail(post.id).await?.lock_version, 1);

    // The writer's save goes back to its edit page, never as a 409 or a 423.
    let stale = || {
        app.halogen()
            .tenant(&forge)
            .update::<PostResource>(
                post.id,
                edit_of(&post)
                    .set(Post::title, "Mine")
                    .set(Post::excerpt, "Mine")
                    .version(opened.clone()),
            )
            .acting_as_staff(&author)
    };
    stale().submitted_from(&edit).await.assert_redirect_to(&edit);
    stale()
        .from(&edit)
        .follow_redirects()
        .await
        .assert_halogen()
        .component("Halogen/Resources/Edit")
        .flash("conflict.version", &current)
        .flash("conflict.theirs.title", "Theirs")
        .flash("conflict.theirs.excerpt", "Original")
        .missing_flash("toasts");
    let reloaded = Post::find_or_fail(post.id).await?;
    assert_eq!(
        (
            reloaded.title.as_str(),
            reloaded.excerpt.as_deref(),
            reloaded.lock_version
        ),
        ("Theirs", Some("Original"), 1)
    );

    // The merged save, with their title and the writer's excerpt, carries the current version.
    app.halogen()
        .tenant(&forge)
        .update::<PostResource>(
            post.id,
            edit_of(&post)
                .set(Post::title, "Theirs")
                .set(Post::excerpt, "Mine")
                .version(current.clone()),
        )
        .acting_as_staff(&author)
        .from(&edit)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Post saved");
    let reloaded = Post::find_or_fail(post.id).await?;
    assert_eq!(
        (
            reloaded.title.as_str(),
            reloaded.excerpt.as_deref(),
            reloaded.lock_version
        ),
        ("Theirs", Some("Mine"), 2)
    );
    Ok(())
}

#[laravel::test]
async fn saves_in_the_same_second_still_conflict(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let post = create!(Post::factory() { user: &editor, title: "Hello" })
        .recycle(&forge)
        .await?;
    let edit = app.halogen().tenant(&forge).edit_url::<PostResource>(post.id);
    app.freeze_time();
    let opened = version_on_edit(&app, &editor, &post).await;

    let save = |title: &'static str| {
        app.halogen()
            .tenant(&forge)
            .update::<PostResource>(post.id, edit_of(&post).set(Post::title, title).version(opened.clone()))
            .acting_as_staff(&editor)
            .from(&edit)
            .follow_redirects()
    };
    save("Theirs")
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Post saved");
    save("Mine")
        .await
        .assert_halogen()
        .flash("conflict.version", 1)
        .flash("conflict.theirs.title", "Theirs");
    let reloaded = Post::find_or_fail(post.id).await?;
    assert_eq!((reloaded.title.as_str(), reloaded.lock_version), ("Theirs", 1));
    Ok(())
}

#[laravel::test]
async fn a_save_without_a_version_is_not_checked(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let post = create!(Post::factory() { user: &editor, title: "Mine" })
        .recycle(&forge)
        .await?;

    app.halogen()
        .tenant(&forge)
        .update::<PostResource>(post.id, edit_of(&post).set(Post::title, "Edited"))
        .acting_as_staff(&editor)
        .await
        .assert_redirect_to(app.halogen().tenant(&forge).edit_url::<PostResource>(post.id));
    assert_eq!(Post::find_or_fail(post.id).await?.title, "Edited");
    Ok(())
}

#[laravel::test]
async fn a_conflict_holds_the_tags_that_another_save_linked(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let author = User::factory()
        .has(User::publications, &forge)
        .author()
        .create()
        .await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let post = create!(Post::factory() { user: &author, title: "Mine", excerpt: "Original" })
        .recycle(&forge)
        .await?;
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
    post.tags().attach([&rust]).await?;
    let edit = app.halogen().tenant(&forge).edit_url::<PostResource>(post.id);
    let opened = version_on_edit(&app, &author, &post).await;

    // The editor retitles the post and swaps its tag.
    app.halogen()
        .tenant(&forge)
        .update::<PostResource>(
            post.id,
            edit_of(&post)
                .set(Post::title, "Theirs")
                .set_relationship(Post::tags, [react.id])
                .version(opened.clone()),
        )
        .acting_as_staff(&editor)
        .from(&edit)
        .await
        .assert_redirect_to(&edit);
    let current = version_on_edit(&app, &author, &post).await;

    // The writer changed the excerpt alone, so the merge takes the editor's tags rather than sending
    // back the tag the writer opened with.
    app.halogen()
        .tenant(&forge)
        .update::<PostResource>(
            post.id,
            edit_of(&post)
                .set(Post::title, "Mine")
                .set(Post::excerpt, "Mine")
                .set_relationship(Post::tags, [rust.id])
                .version(opened.clone()),
        )
        .acting_as_staff(&author)
        .from(&edit)
        .follow_redirects()
        .await
        .assert_halogen()
        .flash("conflict.theirs.title", "Theirs")
        .flash("conflict.theirs.tags", json!([react.id.to_string()]));
    app.halogen()
        .tenant(&forge)
        .update::<PostResource>(
            post.id,
            edit_of(&post)
                .set(Post::title, "Theirs")
                .set(Post::excerpt, "Mine")
                .set_relationship(Post::tags, [react.id])
                .version(current),
        )
        .acting_as_staff(&author)
        .from(&edit)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Post saved");
    let tags: Vec<String> = post
        .tags()
        .query()
        .get()
        .await?
        .into_iter()
        .map(|tag| tag.name)
        .collect();
    assert_eq!(tags, ["React"], "the editor's tags stay");
    Ok(())
}

#[laravel::test]
async fn two_saves_side_by_side_end_in_one_save_and_one_conflict(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let author = User::factory()
        .has(User::publications, &forge)
        .author()
        .create()
        .await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let post = create!(Post::factory() { user: &author, title: "Mine", excerpt: "Original" })
        .recycle(&forge)
        .await?;
    let edit = app.halogen().tenant(&forge).edit_url::<PostResource>(post.id);
    let opened = version_on_edit(&app, &author, &post).await;

    // Both saves start from the version they opened, at once. On every engine, SQLite included,
    // whose transaction takes the write lock before the check, one waits for the other and then
    // finds the post changed, never a server error.
    let save = |user: &User, title: &str| {
        app.halogen()
            .tenant(&forge)
            .update::<PostResource>(post.id, edit_of(&post).set(Post::title, title).version(opened.clone()))
            .acting_as_staff(user)
            .from(&edit)
            .follow_redirects()
            .into_future()
    };
    let (theirs, mine) = task::join!(save(&editor, "Theirs"), save(&author, "Mine, edited"));
    let (saved, conflicted) = [theirs, mine]
        .into_iter()
        .fold((0, 0), |(saved, conflicted), response| {
            let page = response.assert_halogen();
            match page.page().flash.get("conflict") {
                Some(_) => (saved, conflicted + 1),
                None => {
                    page.assert_notified(Status::Success, "Post saved");
                    (saved + 1, conflicted)
                }
            }
        });
    assert_eq!((saved, conflicted), (1, 1));
    assert_eq!(Post::find_or_fail(post.id).await?.lock_version, 1, "one save wrote");
    Ok(())
}

#[laravel::test]
async fn a_post_saves_on_its_own_quietly_and_under_its_version(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let author = User::factory()
        .has(User::publications, &forge)
        .author()
        .create()
        .await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let post = create!(Post::factory() { user: &author, title: "Mine", excerpt: "Original" })
        .recycle(&forge)
        .await?;
    let edit = app.halogen().tenant(&forge).edit_url::<PostResource>(post.id);
    app.halogen()
        .tenant(&forge)
        .edit::<PostResource>(post.id)
        .acting_as_staff(&author)
        .await
        .assert_halogen()
        .equals("resource.autosave", 5000)
        .equals("resource.formActionsAreSticky", true);
    let opened = version_on_edit(&app, &author, &post).await;

    // The autosave stays on the edit page without a toast, since the form's bar says it saved.
    let events = event::fake();
    app.halogen()
        .tenant(&forge)
        .autosave::<PostResource>(
            post.id,
            edit_of(&post).set(Post::excerpt, "Half").version(opened.clone()),
        )
        .acting_as_staff(&author)
        .from(&app.halogen().tenant(&forge).index_url::<PostResource>())
        .follow_redirects()
        .await
        .assert_halogen()
        .component("Halogen/Resources/Edit")
        .assert_not_notified();
    let saved = version_on_edit(&app, &author, &post).await;
    assert_eq!(saved, json!(1));
    assert_write_event::<RecordUpdated>(&events, |event| {
        event.change("excerpt").is_some_and(|change| change.new == "Half")
    });

    // An autosave that changes nothing writes no event.
    let events = event::fake();
    app.halogen()
        .tenant(&forge)
        .autosave::<PostResource>(
            post.id,
            edit_of(&post).set(Post::excerpt, "Half").version(saved.clone()),
        )
        .acting_as_staff(&author)
        .from(&edit)
        .await
        .assert_redirect_to(&edit);
    events.assert_not_dispatched::<RecordUpdated>();

    // Once the editor saves, the writer's next autosave conflicts, as a save would.
    let mine = version_on_edit(&app, &author, &post).await;
    app.halogen()
        .tenant(&forge)
        .update::<PostResource>(
            post.id,
            edit_of(&post)
                .set(Post::title, "Theirs")
                .set(Post::excerpt, "Half")
                .version(mine.clone()),
        )
        .acting_as_staff(&editor)
        .from(&edit)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Post saved");
    app.halogen()
        .tenant(&forge)
        .autosave::<PostResource>(post.id, edit_of(&post).set(Post::excerpt, "Whole").version(mine))
        .acting_as_staff(&author)
        .from(&edit)
        .follow_redirects()
        .await
        .assert_halogen()
        .flash("conflict.theirs.title", "Theirs")
        .missing_flash("toasts");
    assert_eq!(Post::find_or_fail(post.id).await?.excerpt.as_deref(), Some("Half"));
    Ok(())
}
