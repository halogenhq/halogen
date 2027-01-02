//! The post's licensed cover and the images of its content, which stay on the private `local` disk:
//! uploads that wait for a save, who may upload, how often and how much, signed previews, and the
//! files a save replaces and a delete removes.

use app::admin::resources::PostResource;
use app::models::{Post, Role, User};
use halogen::action::DeleteAction;
use halogen::testing::IntoFieldPath;
use halogen::testing::prelude::*;
use laravel::http::client::Attachment;
use laravel::model::create;
use laravel::storage::{self, FakeDisk};
use laravel::stream::TryStreamExt;
use laravel::task;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

use crate::support::{Masthead, edit_of, forge, new_post, staff};

/// Uploads `file` for the post form's `field` as `user`, in a session of its own.
async fn upload(app: &Application, user: &User, field: impl IntoFieldPath<Post>, file: Attachment) -> TestResponse {
    let forge = forge().await.expect("The Forge");
    app.halogen()
        .tenant(&forge)
        .upload::<PostResource>(field, file)
        .acting_as_past_challenge(user)
        .await
}

/// A cover called `name` that the website's slot takes: 16:9, at its 640 pixels.
fn cover_image(name: &str) -> Attachment {
    Attachment::fake_image(name, 640, 360)
}

async fn waiting_uploads(local: &FakeDisk) -> laravel::Result<Vec<String>> {
    local.all_files("halogen-tmp").try_collect().await
}

/// A post of `writer`'s whose licensed cover is at `cover`.
async fn covered(writer: &User, title: &str, cover: &str) -> laravel::Result<Post> {
    let forge = forge().await?;
    create!(Post::factory() { user: writer, title: title, cover: cover, cover_licensed: true })
        .recycle(&forge)
        .await
}

#[laravel::test]
async fn a_cover_uploads_then_saves_on_the_disk(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let local = storage::fake("local")?;
    let author = staff(Role::Author).await?;

    let page = app
        .halogen()
        .tenant(&forge)
        .create::<PostResource>()
        .acting_as_past_challenge(&author)
        .await
        .assert_halogen()
        .resource::<PostResource>();
    let field = page.form_field(Post::cover);
    assert_eq!(field["component"], "FileUpload");
    assert_eq!(field["image"], true);
    assert_eq!(
        field["acceptedFileTypes"],
        json!(["image/jpeg", "image/png", "image/webp"])
    );
    assert_eq!(field["maxSize"], 2_048);
    assert_eq!(
        (&field["imageAspectRatio"], &field["imageDimensions"]),
        (&json!({ "width": 16, "height": 9 }), &json!({ "minWidth": 640 }))
    );

    let uploaded = upload(&app, &author, Post::cover, cover_image("cover.png")).await;
    let cover = uploaded.assert_upload_token();
    assert_eq!(waiting_uploads(&local).await?.len(), 1, "the upload waits for a save");

    app.halogen()
        .tenant(&forge)
        .store::<PostResource>(
            new_post(&author, "Covered")
                .set(Post::cover, &cover)
                .set(Post::cover_licensed, true),
        )
        .acting_as_past_challenge(&author)
        .with_cookies_from(&uploaded)
        .await
        .assert_redirect_contains("/edit");
    let post = Post::first_where(Post::title.eq("Covered")).await?.expect("created");
    let path = post.cover.expect("the post has a cover");
    assert!(path.starts_with("covers/") && path.ends_with(".png"), "{path}");
    local.assert_exists(&path).await;
    assert!(waiting_uploads(&local).await?.is_empty(), "the save took the upload");
    Ok(())
}

#[laravel::test]
async fn deleting_a_post_deletes_its_cover_and_leaves_its_images_to_the_library(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let local = storage::fake("local")?;
    let author = staff(Role::Author).await?;
    let stored = async |directory: &str| -> laravel::Result<String> {
        let path = format!("{directory}/{}.png", laravel::str::random(40));
        local.put(&path, "image").await?;
        Ok(path)
    };
    let (gone, kept) = (stored("covers").await?, stored("covers").await?);
    let image = stored("posts").await?;
    let mut post = covered(&author, "Covered", &gone).await?;
    let other = covered(&author, "Also covered", &kept).await?;
    post.update()
        .content(format!("<p>The kernel.</p><img src=\"\" data-id=\"{image}\">"))
        .await?;

    app.halogen()
        .tenant(&forge)
        .call_action::<PostResource, DeleteAction>(post.id, ())
        .acting_as_past_challenge(&author)
        .await
        .assert_redirect_to("/admin/forge/posts");
    local.assert_missing(&gone).await;
    local.assert_exists(&kept).await;
    local.assert_exists(&image).await;
    app.assert_database_has("posts", json!({ "id": other.id })).await;
    Ok(())
}

#[laravel::test]
async fn a_cover_that_a_save_stored_goes_with_it_and_the_hosts_own_stays(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let local = storage::fake("local")?;
    let author = staff(Role::Author).await?;
    local.put("covers/old.png", "old").await?;
    let post = covered(&author, "Covered", "covers/old.png").await?;

    // Keeping the stored path, with another change, keeps the file.
    app.halogen()
        .tenant(&forge)
        .update::<PostResource>(
            post.id,
            edit_of(&post)
                .set(Post::title, "Still covered")
                .set(Post::cover, "covers/old.png"),
        )
        .acting_as_past_challenge(&author)
        .await
        .assert_redirect_to(format!("/admin/forge/posts/{}/edit", post.id));
    local.assert_exists("covers/old.png").await;

    let uploaded = upload(&app, &author, Post::cover, cover_image("new.png")).await;
    let cover = uploaded.assert_upload_token();
    app.halogen()
        .tenant(&forge)
        .update::<PostResource>(post.id, edit_of(&post).set(Post::cover, &cover))
        .acting_as_past_challenge(&author)
        .with_cookies_from(&uploaded)
        .await
        .assert_redirect_to(format!("/admin/forge/posts/{}/edit", post.id));
    let path = Post::find_or_fail(post.id).await?.cover.expect("a new cover");
    assert_ne!(path, "covers/old.png");
    local.assert_exists(&path).await;
    local.assert_exists("covers/old.png").await;

    app.halogen()
        .tenant(&forge)
        .update::<PostResource>(post.id, edit_of(&post).set(Post::cover, None))
        .acting_as_past_challenge(&author)
        .await
        .assert_redirect_to(format!("/admin/forge/posts/{}/edit", post.id));
    assert_eq!(Post::find_or_fail(post.id).await?.cover, None);
    local.assert_missing(&path).await;
    Ok(())
}

#[laravel::test]
async fn a_save_takes_no_other_posts_path_and_no_forged_token(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let local = storage::fake("local")?;
    let editor = staff(Role::Editor).await?;
    local.put("covers/theirs.png", "theirs").await?;
    covered(&editor, "Theirs", "covers/theirs.png").await?;
    let post = create!(Post::factory() { user: &editor, title: "Mine" })
        .recycle(&forge)
        .await?;

    for cover in [
        json!("covers/theirs.png"),
        json!("forged"),
        json!(["covers/theirs.png"]),
        json!(7),
    ] {
        app.halogen()
            .tenant(&forge)
            .update_raw::<PostResource>(
                post.id,
                json!({ "title": post.title, "cover": cover, "cover_licensed": true }),
            )
            .acting_as_past_challenge(&editor)
            .header("accept", "application/json")
            .await
            .assert_unprocessable()
            .assert_invalid_messages(&[("cover", "The selected cover is invalid.")]);
        app.halogen()
            .tenant(&forge)
            .store_raw::<PostResource>(
                json!({ "user_id": editor.id, "title": "New", "cover": cover, "cover_licensed": true }),
            )
            .acting_as_past_challenge(&editor)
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
    let forge = forge().await?;
    let local = storage::fake("local")?;
    let author = staff(Role::Author).await?;
    let post = create!(Post::factory() { user: &author, title: "Mine" })
        .recycle(&forge)
        .await?;
    let with_cover = |cover: &str| FormData::new().set(Post::cover, cover).set(Post::cover_licensed, true);

    let uploaded = upload(&app, &author, Post::cover, cover_image("cover.png")).await;
    let cover = uploaded.assert_upload_token();
    // Another session, such as another user's, can't submit it.
    app.halogen()
        .tenant(&forge)
        .update::<PostResource>(post.id, with_cover(&cover))
        .acting_as_past_challenge(&author)
        .header("accept", "application/json")
        .await
        .assert_unprocessable();

    app.travel(25.hours());
    app.halogen()
        .tenant(&forge)
        .update::<PostResource>(post.id, with_cover(&cover))
        .acting_as_past_challenge(&author)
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
    let forge = forge().await?;
    let local = storage::fake("local")?;
    let editor = staff(Role::Editor).await?;
    // The save titled "Taken" finds the address taken once it wrote, after it copied the upload, and
    // rolls back.
    create!(Post::factory() { user: &editor, title: "Taken" })
        .recycle(&forge)
        .await?;
    let uploaded = upload(&app, &editor, Post::cover, cover_image("cover.png")).await;
    let cover = uploaded.assert_upload_token();
    let save = |title: &str| {
        app.halogen()
            .tenant(&forge)
            .store::<PostResource>(
                new_post(&editor, title)
                    .set(Post::cover, &cover)
                    .set(Post::cover_licensed, true),
            )
            .acting_as_past_challenge(&editor)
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
    let forge = forge().await?;
    storage::fake("local")?;
    let author = staff(Role::Author).await?;

    upload(&app, &author, Post::cover, Attachment::fake("cover.png", 4))
        .await
        .assert_upload_invalid();
    upload(&app, &author, Post::title, cover_image("cover.png"))
        .await
        .assert_not_found();
    app.halogen()
        .tenant(&forge)
        .upload::<PostResource>(Post::cover, cover_image("cover.png"))
        .await
        .assert_unauthorized();
    Ok(())
}

#[laravel::test]
async fn a_cover_too_narrow_or_off_its_shape_is_refused_at_upload_and_on_save(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let local = storage::fake("local")?;
    let author = staff(Role::Author).await?;

    for (file, message) in [
        (
            Attachment::fake_image("small.png", 320, 180),
            "The cover field must be at least 640 pixels wide.",
        ),
        (
            Attachment::fake_image("square.png", 800, 800),
            "The cover field must have an aspect ratio of 16:9.",
        ),
    ] {
        upload(&app, &author, Post::cover, file)
            .await
            .assert_unprocessable()
            .assert_invalid_messages(&[("file", message)]);
    }
    assert!(waiting_uploads(&local).await?.is_empty());

    // A save checks the upload again, as when the rules tightened after it: here a portrait has
    // taken the cover's place on the disk.
    let uploaded = upload(&app, &author, Post::cover, cover_image("cover.png")).await;
    let cover = uploaded.assert_upload_token();
    let waiting = waiting_uploads(&local).await?.remove(0);
    local
        .put(
            &waiting,
            include_bytes!("../../../../../examples/forge/media/avatars/an-pham.png").as_slice(),
        )
        .await?;
    app.halogen()
        .tenant(&forge)
        .store::<PostResource>(
            new_post(&author, "Covered")
                .set(Post::cover, &cover)
                .set(Post::cover_licensed, true),
        )
        .acting_as_past_challenge(&author)
        .with_cookies_from(&uploaded)
        .header("accept", "application/json")
        .await
        .assert_unprocessable()
        .assert_invalid_messages(&[("cover", "The cover field must be at least 640 pixels wide.")]);
    app.assert_database_missing("posts", json!({ "title": "Covered" }))
        .await;
    Ok(())
}

#[laravel::test]
async fn a_private_covers_url_repeats_and_then_expires(app: Application) -> laravel::Result<()> {
    app.travel_to("2026-12-28T09:01:12Z".parse::<Timestamp>()?);
    let forge = forge().await?;
    let local = storage::fake("local")?;
    let editor = staff(Role::Editor).await?;
    local.put("covers/private.png", "pixels").await?;
    let post = covered(&editor, "Covered", "covers/private.png").await?;

    let edit = app
        .halogen()
        .tenant(&forge)
        .edit::<PostResource>(post.id)
        .acting_as_past_challenge(&editor)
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

    let listed = async || {
        app.halogen()
            .tenant(&forge)
            .index::<PostResource>()
            .acting_as_past_challenge(&editor)
            .await
            .assert_halogen()
            .prop("records.data.0.cover")
            .and_then(|url| url.as_str())
            .expect("the cover's URL in the list")
            .to_owned()
    };
    let shown = listed().await;
    assert!(shown.contains("signature="), "{shown}");
    app.travel(3.minutes());
    assert_eq!(listed().await, shown);
    app.travel(1.minute());
    assert_ne!(listed().await, shown);

    app.travel(36.minutes());
    app.get(&url).await.assert_not_found();
    Ok(())
}

/// The paths that the `data-id` attributes of `html` hold.
fn attached(html: &str) -> Vec<&str> {
    html.split("data-id=\"")
        .skip(1)
        .filter_map(|rest| rest.split('"').next())
        .collect()
}

#[laravel::test]
async fn the_content_has_no_h1_and_keeps_its_images_private(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let local = storage::fake("local")?;
    let author = staff(Role::Author).await?;

    let page = app
        .halogen()
        .tenant(&forge)
        .create::<PostResource>()
        .acting_as_past_challenge(&author)
        .await
        .assert_halogen()
        .resource::<PostResource>();
    let content = page.form_field(Post::content);
    assert_eq!(content["component"], "RichEditor");
    let tools = content["toolbarButtons"].to_string();
    assert!(!tools.contains("\"h1\"") && tools.contains("\"h2\""), "{tools}");

    let uploaded = upload(
        &app,
        &author,
        Post::content,
        Attachment::fake_image("diagram.png", 64, 48),
    )
    .await;
    let image = uploaded.assert_upload_token();
    app.halogen().tenant(&forge)
        .store_raw::<PostResource>(json!({
            "user_id": author.id,
            "title": "Illustrated",
            "content": format!(r#"<p onclick="steal()">See:<script>alert(1)</script></p><img src="blob:preview" alt="Diagram" data-id="{image}">"#),
        }))
        .acting_as_past_challenge(&author)
        .with_cookies_from(&uploaded)
        .await
        .assert_redirect_contains("/edit");
    let post = Post::first_where(Post::title.eq("Illustrated"))
        .await?
        .expect("created");
    let content = post.content.expect("the content");
    let [path] = attached(&content)[..] else {
        panic!("one image: {content}");
    };
    assert!(path.starts_with("posts/") && path.ends_with(".png"), "{path}");
    assert_eq!(
        content,
        format!(r#"<p>See:</p><img alt="Diagram" data-id="{path}">"#),
        "scripts and handlers are stripped, and a private image keeps no URL, which would expire"
    );
    local.assert_exists(path).await;

    let edit = app
        .halogen()
        .tenant(&forge)
        .edit::<PostResource>(post.id)
        .acting_as_past_challenge(&author)
        .await
        .assert_halogen();
    let url = edit
        .prop("fileUrls.content")
        .and_then(|urls| urls[path].as_str())
        .expect("the image's signed URL")
        .to_owned();
    assert!(url.contains("signature="), "{url}");

    // Another post's image, or a forged ID, is refused; an image the content drops is deleted.
    let other = create!(Post::factory() { user: &author, title: "Other" })
        .recycle(&forge)
        .await?;
    for id in [path, "forged"] {
        app.halogen()
            .tenant(&forge)
            .update_raw::<PostResource>(
                other.id,
                json!({ "title": other.title, "content": format!(r#"<img data-id="{id}">"#) }),
            )
            .acting_as_past_challenge(&author)
            .header("accept", "application/json")
            .await
            .assert_unprocessable()
            .assert_invalid_messages(&[("content", "The selected content is invalid.")]);
    }
    app.halogen()
        .tenant(&forge)
        .update_raw::<PostResource>(post.id, json!({ "title": post.title, "content": "<p>Gone</p>" }))
        .acting_as_past_challenge(&author)
        .await
        .assert_redirect_to(format!("/admin/forge/posts/{}/edit", post.id));
    local.assert_missing(path).await;
    Ok(())
}

/// Uploads `file` for the post form's `field` as `user` on the edit page of the post `record`.
async fn upload_for(
    app: &Application,
    user: &User,
    field: impl IntoFieldPath<Post>,
    record: i64,
    file: Attachment,
) -> TestResponse {
    let forge = forge().await.expect("The Forge");
    app.halogen()
        .tenant(&forge)
        .edit_upload::<PostResource>(record, field, file)
        .acting_as_past_challenge(user)
        .await
}

#[laravel::test]
async fn an_upload_needs_a_create_or_an_update_of_the_record_it_names(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let local = storage::fake("local")?;
    let Masthead { author, viewer, .. } = Masthead::hire().await?;
    let mine = create!(Post::factory() { user: &author, title: "Mine" })
        .recycle(&forge)
        .await?;
    let colleague = staff(Role::Author).await?;
    let theirs = create!(Post::factory() { user: &colleague, title: "Theirs" })
        .recycle(&forge)
        .await?;

    // A viewer reads every post, and uploads neither a cover nor an image of its content.
    for field in [Post::cover, Post::content] {
        upload(&app, &viewer, field, cover_image("cover.png"))
            .await
            .assert_forbidden();
        upload_for(&app, &viewer, field, mine.id, cover_image("cover.png"))
            .await
            .assert_forbidden();
    }
    // An author uploads for their own post, and another author's is outside their scope.
    upload_for(&app, &author, Post::cover, mine.id, cover_image("cover.png"))
        .await
        .assert_ok();
    upload_for(&app, &author, Post::cover, theirs.id, cover_image("cover.png"))
        .await
        .assert_not_found();
    assert_eq!(waiting_uploads(&local).await?.len(), 1);
    Ok(())
}

// A cover cut off inside its file, which the server refuses with a `400` once it reads it.
const CUT_OFF: &str = "--halogen\r\nContent-Disposition: form-data; name=\"file\"; filename=\"cover.png\"\r\n\r\nPNG";

#[laravel::test]
async fn a_viewer_is_refused_before_the_upload_reads_their_file(app: Application) -> laravel::Result<()> {
    let Masthead { author, viewer, .. } = Masthead::hire().await?;
    let upload = |user: &User| {
        app.post("/admin/forge/uploads?resource=posts&field=cover")
            .acting_as_past_challenge(user)
            .header("accept", "application/json")
            .header("content-type", "multipart/form-data; boundary=halogen")
            .body(CUT_OFF)
    };
    // The viewer's refusal comes before the body, which the author's upload reads and finds cut off.
    upload(&viewer).await.assert_forbidden();
    upload(&author).await.assert_status(400);
    Ok(())
}

#[laravel::test]
async fn a_writer_uploads_at_most_sixty_files_a_minute(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    // The 61 uploads fall in one minute however long a busy run takes to send them.
    app.freeze_time();
    let author = staff(Role::Author).await?;
    for _ in 0..60 {
        upload(&app, &author, Post::cover, cover_image("cover.png"))
            .await
            .assert_ok();
    }
    upload(&app, &author, Post::cover, cover_image("cover.png"))
        .await
        .assert_status(429)
        .assert_header_present("retry-after");
    Ok(())
}

#[laravel::test]
async fn uploads_that_no_save_took_count_against_the_quota(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let local = storage::fake("local")?;
    let author = staff(Role::Author).await?;
    let first = upload(&app, &author, Post::cover, cover_image("cover.png")).await;
    let cover = first.assert_upload_token();
    let bytes = local.size(&waiting_uploads(&local).await?[0]).await?;
    app.swap(app::admin::panel().max_pending_upload_bytes(bytes * 2));

    upload(&app, &author, Post::cover, cover_image("cover.png"))
        .await
        .assert_ok();
    upload(&app, &author, Post::cover, cover_image("cover.png"))
        .await
        .assert_unprocessable()
        .assert_invalid_messages(&[(
            "file",
            "Your unsaved uploads are too large. Save or remove them, then try again.",
        )]);

    // A save takes an upload, which frees its bytes, and another writer has a quota of their own.
    app.halogen()
        .tenant(&forge)
        .store::<PostResource>(
            new_post(&author, "Covered")
                .set(Post::cover, &cover)
                .set(Post::cover_licensed, true),
        )
        .acting_as_past_challenge(&author)
        .with_cookies_from(&first)
        .await
        .assert_redirect_contains("/edit");
    upload(&app, &author, Post::cover, cover_image("cover.png"))
        .await
        .assert_ok();
    let colleague = staff(Role::Author).await?;
    upload(&app, &colleague, Post::cover, cover_image("cover.png"))
        .await
        .assert_ok();
    assert_eq!(waiting_uploads(&local).await?.len(), 3);
    Ok(())
}

#[laravel::test]
async fn uploads_sent_at_once_share_one_quota(app: Application) -> laravel::Result<()> {
    let local = storage::fake("local")?;
    let author = staff(Role::Author).await?;
    upload(&app, &author, Post::cover, cover_image("cover.png"))
        .await
        .assert_ok();
    let bytes = local.size(&waiting_uploads(&local).await?[0]).await?;
    app.swap(app::admin::panel().max_pending_upload_bytes(bytes * 2));

    // Three covers dropped at once, with room left for one: each counts the uploads before it.
    let cover = || upload(&app, &author, Post::cover, cover_image("cover.png"));
    let (first, second, third) = task::join!(cover(), cover(), cover());
    let stored = [&first, &second, &third]
        .into_iter()
        .filter(|response| response.status().is_success())
        .count();
    assert_eq!(stored, 1);
    assert_eq!(waiting_uploads(&local).await?.len(), 2);
    Ok(())
}

#[laravel::test]
async fn a_cover_that_no_save_took_leaves_the_disk_after_a_day(app: Application) -> laravel::Result<()> {
    let local = storage::fake("local")?;
    let author = staff(Role::Author).await?;
    upload(&app, &author, Post::cover, cover_image("cover.png"))
        .await
        .assert_ok();

    // Uploading leaves the waiting covers alone: only the schedule's prune deletes them.
    app.command("halogen:prune").await.assert_successful();
    assert_eq!(
        waiting_uploads(&local).await?.len(),
        1,
        "a cover waits a day for its save"
    );

    app.travel(25.hours());
    app.command("halogen:prune")
        .await
        .assert_successful()
        .assert_error_output_contains("Deleted 1 stale files.");
    assert!(waiting_uploads(&local).await?.is_empty());
    Ok(())
}
