use app::admin::resources::PostResource;
use app::models::{Post, User};
use halogen::testing::prelude::*;
use laravel::http::client::Attachment;
use laravel::model::create;
use laravel::storage::{self, FakeDisk};
use laravel::stream::TryStreamExt;
use laravel::task;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::json;

/// Uploads `file` for the post form's cover as `user`, in a session of its own.
async fn upload(app: &Application, user: &User, file: Attachment) -> TestResponse {
    app.post("/admin/uploads")
        .acting_as(user)
        .header("accept", "application/json")
        .form([("resource", "posts"), ("field", "cover")])
        .attach("file", file)
        .await
}

fn token(upload: &TestResponse) -> String {
    upload.assert_ok();
    upload.json()["token"].as_str().expect("the upload's token").to_owned()
}

async fn waiting_uploads(local: &FakeDisk) -> laravel::Result<Vec<String>> {
    local.files("halogen-tmp").try_collect().await
}

#[laravel::test]
async fn a_cover_uploads_then_saves_on_the_disk(app: Application) -> laravel::Result<()> {
    let local = storage::fake("local")?;
    let admin = User::factory().create().await?;

    let uploaded = upload(&app, &admin, Attachment::fake_image("cover.png", 64, 48)).await;
    let cover = token(&uploaded);
    assert_eq!(waiting_uploads(&local).await?.len(), 1, "the upload waits for a save");

    app.halogen()
        .store::<PostResource>(
            FormData::new()
                .set(Post::user_id, admin.id)
                .set(Post::title, "Covered")
                .set(Post::cover, &cover),
        )
        .acting_as(&admin)
        .with_cookies_from(&uploaded)
        .await
        .assert_redirect_contains("/edit");
    let post = Post::first_where(Post::title.eq("Covered"))
        .await?
        .expect("the post was created");
    let path = post.cover.expect("the post has a cover");
    assert!(path.starts_with("covers/") && path.ends_with(".png"), "{path}");
    local.assert_exists(&path).await;
    assert!(waiting_uploads(&local).await?.is_empty(), "the save took the upload");
    Ok(())
}

#[laravel::test]
async fn a_new_cover_replaces_the_old_and_removing_it_deletes_it(app: Application) -> laravel::Result<()> {
    let local = storage::fake("local")?;
    let admin = User::factory().create().await?;
    local.put("covers/old.png", "old").await?;
    let post = create!(Post::factory() { user: &admin, title: "Covered", cover: "covers/old.png" }).await?;

    // Keeping the stored path, with another change, keeps the file.
    app.halogen()
        .update::<PostResource>(
            post.id,
            FormData::new()
                .set(Post::title, "Still covered")
                .set(Post::cover, "covers/old.png"),
        )
        .acting_as(&admin)
        .await
        .assert_redirect_to(format!("/admin/posts/{}/edit", post.id));
    local.assert_exists("covers/old.png").await;

    let uploaded = upload(&app, &admin, Attachment::fake_image("new.png", 32, 32)).await;
    let cover = token(&uploaded);
    app.halogen()
        .update::<PostResource>(
            post.id,
            FormData::new().set(Post::title, "Recovered").set(Post::cover, &cover),
        )
        .acting_as(&admin)
        .with_cookies_from(&uploaded)
        .await
        .assert_redirect_to(format!("/admin/posts/{}/edit", post.id));
    let path = Post::find_or_fail(post.id).await?.cover.expect("a new cover");
    assert_ne!(path, "covers/old.png");
    local.assert_exists(&path).await;
    local.assert_missing("covers/old.png").await;

    app.halogen()
        .update::<PostResource>(
            post.id,
            FormData::new().set(Post::title, "Uncovered").set(Post::cover, None),
        )
        .acting_as(&admin)
        .await
        .assert_redirect_to(format!("/admin/posts/{}/edit", post.id));
    assert_eq!(Post::find_or_fail(post.id).await?.cover, None);
    local.assert_missing(&path).await;
    Ok(())
}

#[laravel::test]
async fn a_save_takes_no_other_records_path_and_no_forged_token(app: Application) -> laravel::Result<()> {
    let local = storage::fake("local")?;
    let admin = User::factory().create().await?;
    local.put("covers/theirs.png", "theirs").await?;
    create!(Post::factory() { user: &admin, title: "Theirs", cover: "covers/theirs.png" }).await?;
    let post = create!(Post::factory() { user: &admin, title: "Mine" }).await?;

    for cover in [
        json!("covers/theirs.png"),
        json!("forged"),
        json!(["covers/theirs.png"]),
        json!(7),
    ] {
        app.halogen()
            .update_raw::<PostResource>(post.id, json!({ "title": "Mine", "cover": cover }))
            .acting_as(&admin)
            .header("accept", "application/json")
            .await
            .assert_unprocessable()
            .assert_invalid_messages(&[("cover", "The selected cover is invalid.")]);
        app.halogen()
            .store_raw::<PostResource>(json!({ "user_id": admin.id, "title": "New", "cover": cover }))
            .acting_as(&admin)
            .header("accept", "application/json")
            .await
            .assert_unprocessable();
    }
    assert_eq!(Post::find_or_fail(post.id).await?.cover, None);
    app.assert_database_missing("posts", json!({ "title": "New" })).await;
    local.assert_exists("covers/theirs.png").await;
    Ok(())
}

#[laravel::test]
async fn a_token_is_good_only_in_its_session_for_a_day(app: Application) -> laravel::Result<()> {
    let local = storage::fake("local")?;
    let admin = User::factory().create().await?;
    let post = create!(Post::factory() { user: &admin, title: "Mine" }).await?;

    let uploaded = upload(&app, &admin, Attachment::fake_image("cover.png", 16, 16)).await;
    let cover = token(&uploaded);
    // Another session, such as another user's, can't submit it.
    app.halogen()
        .update::<PostResource>(
            post.id,
            FormData::new().set(Post::title, "Mine").set(Post::cover, &cover),
        )
        .acting_as(&admin)
        .header("accept", "application/json")
        .await
        .assert_unprocessable();

    app.travel(25.hours());
    app.halogen()
        .update::<PostResource>(
            post.id,
            FormData::new().set(Post::title, "Mine").set(Post::cover, &cover),
        )
        .acting_as(&admin)
        .with_cookies_from(&uploaded)
        .header("accept", "application/json")
        .await
        .assert_unprocessable();
    assert_eq!(Post::find_or_fail(post.id).await?.cover, None);
    assert_eq!(
        waiting_uploads(&local).await?.len(),
        1,
        "a failed save keeps the upload"
    );
    Ok(())
}

#[laravel::test]
async fn saves_that_take_one_upload_side_by_side_store_a_copy_each(app: Application) -> laravel::Result<()> {
    let local = storage::fake("local")?;
    let admin = User::factory().create().await?;
    // The save titled "Taken" finds the address taken once it wrote, after it copied the upload, and
    // rolls back.
    create!(Post::factory() { user: &admin, title: "Taken" }).await?;
    let uploaded = upload(&app, &admin, Attachment::fake_image("cover.png", 16, 16)).await;
    let cover = token(&uploaded);
    let save = |title: &str| {
        app.halogen()
            .store::<PostResource>(
                FormData::new()
                    .set(Post::user_id, admin.id)
                    .set(Post::title, title)
                    .set(Post::cover, &cover),
            )
            .acting_as(&admin)
            .with_cookies_from(&uploaded)
            .into_future()
    };
    save("Taken").await.assert_redirect();
    assert_eq!(Post::query().filter(Post::title.eq("Taken")).count().await?, 1);
    assert!(
        local.files("covers").try_collect::<Vec<_>>().await?.is_empty(),
        "the rolled back save deleted its copy"
    );
    assert_eq!(waiting_uploads(&local).await?.len(), 1, "and left the upload");

    // A save that starts once another took the upload finds it gone, a `422`.
    let saves = task::join!(save("First"), save("Second"), save("Taken"));
    for response in [&saves.0, &saves.1, &saves.2] {
        let status = response.status();
        assert!(status.is_redirection() || status.as_u16() == 422, "{status}");
    }
    assert_eq!(Post::query().filter(Post::title.eq("Taken")).count().await?, 1);

    let mut covers = Vec::new();
    for post in Post::query().filter(Post::cover.is_not_null()).get().await? {
        let path = post.cover.expect("a cover");
        local.assert_exists(&path).await;
        covers.push(path);
    }
    assert!(!covers.is_empty(), "a save took the upload");
    let mut stored: Vec<String> = local.files("covers").try_collect().await?;
    covers.sort();
    stored.sort();
    assert_eq!(
        stored, covers,
        "each post holds a file of its own, and the rolled back save left none"
    );
    Ok(())
}

#[laravel::test]
async fn an_upload_passes_the_fields_rules(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    let admin = User::factory().create().await?;

    upload(&app, &admin, Attachment::fake("cover.png", 4))
        .await
        .assert_unprocessable()
        .assert_invalid(&["file"]);
    app.post("/admin/uploads")
        .acting_as(&admin)
        .header("accept", "application/json")
        .form([("resource", "posts"), ("field", "title")])
        .attach("file", Attachment::fake_image("cover.png", 16, 16))
        .await
        .assert_not_found();
    app.post("/admin/uploads")
        .header("accept", "application/json")
        .form([("resource", "posts"), ("field", "cover")])
        .attach("file", Attachment::fake_image("cover.png", 16, 16))
        .await
        .assert_unauthorized();
    Ok(())
}

#[laravel::test]
async fn a_private_covers_preview_url_expires(app: Application) -> laravel::Result<()> {
    let local = storage::fake("local")?;
    let admin = User::factory().create().await?;
    local.put("covers/private.png", "pixels").await?;
    let post = create!(Post::factory() { user: &admin, title: "Covered", cover: "covers/private.png" }).await?;

    let edit = app
        .halogen()
        .edit::<PostResource>(post.id)
        .acting_as(&admin)
        .await
        .assert_halogen();
    // The path holds a dot, so it is read by key rather than through a dotted path.
    let url = edit
        .prop("fileUrls.cover")
        .and_then(|urls| urls["covers/private.png"].as_str())
        .expect("the cover's preview URL")
        .to_owned();
    assert!(url.contains("signature="), "{url}");
    app.get(&url).await.assert_ok();

    let index = app
        .halogen()
        .index::<PostResource>()
        .acting_as(&admin)
        .await
        .assert_halogen();
    let listed = index
        .prop("records.data.0.cover")
        .and_then(|url| url.as_str())
        .expect("the cover's URL in the list")
        .to_owned();
    assert!(listed.contains("signature="), "{listed}");

    app.travel(31.minutes());
    app.get(&url).await.assert_not_found();
    Ok(())
}

#[laravel::test]
async fn an_editor_who_may_not_view_the_post_gets_no_private_preview(app: Application) -> laravel::Result<()> {
    let local = storage::fake("local")?;
    let ghost = create!(User::factory() { email: "ghost@ghostwriter.test" }).await?;
    local.put("covers/private.png", "pixels").await?;
    let post = create!(Post::factory() { user: &ghost, title: "Covered", cover: "covers/private.png" }).await?;

    let edit = app
        .halogen()
        .edit::<PostResource>(post.id)
        .acting_as(&ghost)
        .await
        .assert_halogen();
    edit.equals("record.cover", "covers/private.png")
        .equals("fileUrls", json!({}));
    Ok(())
}
