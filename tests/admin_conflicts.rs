//! Stale-write protection (D24): a save that another save overtook writes nothing, and the edit
//! page receives the record's current values to merge.

use app::admin::resources::{AnnouncementResource, PostResource, UserResource};
use app::models::{Announcement, Post, Tag, User};
use halogen::Status;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::Value;

/// The version of the record that the edit page shows.
async fn version_on_edit<R: halogen::Resource<User> + Default>(app: &Application, user: &User, key: i64) -> Value {
    let page = app.halogen().edit::<R>(key).acting_as(user).await.assert_halogen();
    page.prop("record.version")
        .cloned()
        .expect("the edit page's record has a version")
}

#[laravel::test]
async fn a_save_that_another_save_overtook_writes_nothing(app: Application) -> laravel::Result<()> {
    let ann = User::factory().create().await?;
    let post = create!(Post::factory() { user: &ann, title: "Mine", body: "Original" }).await?;
    let edit = app.halogen().edit_url::<PostResource>(post.id);
    let opened = version_on_edit::<PostResource>(&app, &ann, post.id).await;

    // Another session saves first, from the same version.
    app.halogen()
        .update::<PostResource>(
            post.id,
            FormData::new().set(Post::title, "Theirs").version(opened.clone()),
        )
        .acting_as(&ann)
        .from(&edit)
        .await
        .assert_redirect_to(&edit);
    let current = version_on_edit::<PostResource>(&app, &ann, post.id).await;
    assert_ne!(current, opened, "a save changes the version");

    // The first session's save goes back to its edit page, never as a 409 or a 423.
    let stale = || {
        app.halogen()
            .update::<PostResource>(
                post.id,
                FormData::new()
                    .set(Post::title, "Mine")
                    .set(Post::body, "Mine")
                    .version(opened.clone()),
            )
            .acting_as(&ann)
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
        .flash("conflict.theirs.body", "Original")
        .missing_flash("toast");
    let reloaded = Post::find_or_fail(post.id).await?;
    assert_eq!(
        (reloaded.title.as_str(), reloaded.body.as_deref()),
        ("Theirs", Some("Original"))
    );

    // The merged save, with their title and my body, carries the current version.
    app.halogen()
        .update::<PostResource>(
            post.id,
            FormData::new()
                .set(Post::title, "Theirs")
                .set(Post::body, "Mine")
                .version(current.clone()),
        )
        .acting_as(&ann)
        .from(&edit)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Saved.");
    let reloaded = Post::find_or_fail(post.id).await?;
    assert_eq!(
        (reloaded.title.as_str(), reloaded.body.as_deref()),
        ("Theirs", Some("Mine"))
    );
    Ok(())
}

#[laravel::test]
async fn a_conflict_holds_only_what_the_edit_page_shows(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let tess = create!(User::factory() { name: "Tess", api_token: "tok_secret", recovery_code: "rc_secret" }).await?;
    let edit = app.halogen().edit_url::<UserResource>(tess.id);
    let opened = version_on_edit::<UserResource>(&app, &admin, tess.id).await;
    app.halogen()
        .update::<UserResource>(
            tess.id,
            FormData::new()
                .set(User::name, "Tessa")
                .set(User::email, &tess.email)
                .version(opened.clone()),
        )
        .acting_as(&admin)
        .await
        .assert_redirect_to(&edit);

    let page = app
        .halogen()
        .update::<UserResource>(
            tess.id,
            FormData::new()
                .set(User::name, "Tess Two")
                .set(User::email, &tess.email)
                .version(opened.clone()),
        )
        .acting_as(&admin)
        .from(&edit)
        .follow_redirects()
        .await
        .assert_halogen();
    page.flash("conflict.theirs.name", "Tessa");
    let mut theirs: Vec<&String> = page.page().flash["conflict"]["theirs"]
        .as_object()
        .expect("their values")
        .keys()
        .collect();
    theirs.sort();
    assert_eq!(
        theirs,
        ["email", "id", "name"],
        "the edit page's attributes, without its passwords"
    );
    assert_eq!(User::find_or_fail(tess.id).await?.name, "Tessa");
    Ok(())
}

#[laravel::test]
async fn a_save_without_a_version_is_not_checked(app: Application) -> laravel::Result<()> {
    let ann = User::factory().create().await?;
    let post = create!(Post::factory() { user: &ann, title: "Mine" }).await?;
    app.halogen()
        .update::<PostResource>(post.id, FormData::new().set(Post::title, "Edited"))
        .acting_as(&ann)
        .await
        .assert_redirect_to(app.halogen().edit_url::<PostResource>(post.id));
    assert_eq!(Post::find_or_fail(post.id).await?.title, "Edited");
    Ok(())
}

#[laravel::test]
async fn a_version_column_counts_the_saves(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let announcement = create!(Announcement {
        title: "Hello",
        pinned: false
    })
    .await?;
    let edit = app.halogen().edit_url::<AnnouncementResource>(announcement.id);
    let opened = version_on_edit::<AnnouncementResource>(&app, &admin, announcement.id).await;
    assert_eq!(opened, json!(0));

    let save = |title: &'static str| {
        app.halogen()
            .update::<AnnouncementResource>(
                announcement.id,
                FormData::new().set(Announcement::title, title).version(opened.clone()),
            )
            .acting_as(&admin)
            .from(&edit)
            .follow_redirects()
    };
    save("Theirs")
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Saved.");
    assert_eq!(Announcement::find_or_fail(announcement.id).await?.lock_version, 1);
    save("Mine")
        .await
        .assert_halogen()
        .flash("conflict.version", 1)
        .flash("conflict.theirs.title", "Theirs");
    let reloaded = Announcement::find_or_fail(announcement.id).await?;
    assert_eq!((reloaded.title.as_str(), reloaded.lock_version), ("Theirs", 1));
    Ok(())
}

#[laravel::test]
async fn a_conflict_holds_the_records_that_another_save_linked(app: Application) -> laravel::Result<()> {
    let ann = User::factory().create().await?;
    let post = create!(Post::factory() { user: &ann, title: "Mine", body: "Original" }).await?;
    let rust = Tag::create().name("Rust").await?;
    let react = Tag::create().name("React").await?;
    post.tags().attach([&rust]).await?;
    let edit = app.halogen().edit_url::<PostResource>(post.id);
    let opened = version_on_edit::<PostResource>(&app, &ann, post.id).await;

    // Another session retitles the post and swaps its tag.
    app.halogen()
        .update::<PostResource>(
            post.id,
            FormData::new()
                .set(Post::title, "Theirs")
                .set_relationship(Post::tags, [react.id])
                .version(opened.clone()),
        )
        .acting_as(&ann)
        .from(&edit)
        .await
        .assert_redirect_to(&edit);
    let current = version_on_edit::<PostResource>(&app, &ann, post.id).await;

    // The first session changed the body alone, so its merge takes their tags rather than sending
    // back the tag it opened with.
    app.halogen()
        .update::<PostResource>(
            post.id,
            FormData::new()
                .set(Post::title, "Mine")
                .set(Post::body, "Mine")
                .set_relationship(Post::tags, [rust.id])
                .version(opened.clone()),
        )
        .acting_as(&ann)
        .from(&edit)
        .follow_redirects()
        .await
        .assert_halogen()
        .flash("conflict.theirs.title", "Theirs")
        .flash("conflict.theirs.tags", json!([react.id.to_string()]));
    app.halogen()
        .update::<PostResource>(
            post.id,
            FormData::new()
                .set(Post::title, "Theirs")
                .set(Post::body, "Mine")
                .set_relationship(Post::tags, [react.id])
                .version(current),
        )
        .acting_as(&ann)
        .from(&edit)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Saved.");
    let tags: Vec<String> = post
        .tags()
        .query()
        .get()
        .await?
        .into_iter()
        .map(|tag| tag.name)
        .collect();
    assert_eq!(tags, ["React"], "the other session's tags stay");
    Ok(())
}
