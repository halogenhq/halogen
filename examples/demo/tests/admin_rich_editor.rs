use app::admin::resources::MeetupResource;
use app::models::{Meetup, User};
use halogen::testing::prelude::*;
use laravel::http::client::Attachment;
use laravel::model::create;
use laravel::storage::{self, FakeDisk};
use laravel::stream::TryStreamExt;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::civil;
use serde_json::json;

/// Uploads `file` as an image of the meetup form's description, as `user`, in a session of its own.
async fn upload(app: &Application, user: &User, file: Attachment) -> TestResponse {
    app.post("/admin/uploads")
        .acting_as(user)
        .header("accept", "application/json")
        .form([("resource", "meetups"), ("field", "description")])
        .attach("file", file)
        .await
}

fn token(upload: &TestResponse) -> String {
    upload.assert_ok();
    upload.json()["token"].as_str().expect("the upload's token").to_owned()
}

async fn meetup(title: &str, description: Option<&str>) -> laravel::Result<Meetup> {
    create!(Meetup {
        title: title,
        starts_at: civil::time(18, 30, 0, 0),
        description: description.map(str::to_owned),
    })
    .await
}

/// The paths that the `data-id` attributes of `html` hold.
fn attached(html: &str) -> Vec<&str> {
    html.split("data-id=\"")
        .skip(1)
        .filter_map(|rest| rest.split('"').next())
        .collect()
}

async fn stored_images(local: &FakeDisk) -> laravel::Result<Vec<String>> {
    local.files("meetups").try_collect().await
}

#[laravel::test]
async fn a_script_or_an_event_handler_posted_directly_is_stored_stripped(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let payload = concat!(
        r#"<p onclick="steal()">Welcome<script>alert(document.cookie)</script></p>"#,
        r#"<img src="https://cdn.test/x.png" onerror="alert(1)"><a href="javascript:alert(1)">Join</a>"#,
    );

    app.halogen()
        .store_raw::<MeetupResource>(json!({ "title": "Rust night", "starts_at": "18:30", "description": payload }))
        .acting_as(&admin)
        .await
        .assert_redirect_contains("/edit");
    let saved = Meetup::first_where(Meetup::title.eq("Rust night"))
        .await?
        .expect("created");
    assert_eq!(
        saved.description.as_deref(),
        Some(r#"<p>Welcome</p><img src="https://cdn.test/x.png"><a rel="noopener noreferrer nofollow">Join</a>"#)
    );

    app.halogen()
        .update_raw::<MeetupResource>(
            saved.id,
            json!({ "title": "Rust night", "starts_at": "18:30", "description": r#"<p>Hi</p><svg onload="alert(1)"></svg><iframe src="https://evil.test"></iframe>"# }),
        )
        .acting_as(&admin)
        .await
        .assert_redirect_to(format!("/admin/meetups/{}/edit", saved.id));
    assert_eq!(
        Meetup::find_or_fail(saved.id).await?.description.as_deref(),
        Some("<p>Hi</p>")
    );

    app.halogen()
        .update_raw::<MeetupResource>(
            saved.id,
            json!({ "title": "Rust night", "starts_at": "18:30", "description": "<p> </p>" }),
        )
        .acting_as(&admin)
        .await
        .assert_redirect_to(format!("/admin/meetups/{}/edit", saved.id));
    assert_eq!(
        Meetup::find_or_fail(saved.id).await?.description,
        None,
        "an empty editor clears it"
    );
    Ok(())
}

#[laravel::test]
async fn an_attached_image_uploads_then_saves_on_the_disk(app: Application) -> laravel::Result<()> {
    let local = storage::fake("local")?;
    let admin = User::factory().create().await?;

    let uploaded = upload(&app, &admin, Attachment::fake_image("stage.png", 64, 48)).await;
    let image = token(&uploaded);
    app.halogen()
        .store_raw::<MeetupResource>(json!({
            "title": "Rust night",
            "starts_at": "18:30",
            "description": format!(r#"<p>The stage:</p><img src="blob:preview" alt="Stage" data-id="{image}">"#),
        }))
        .acting_as(&admin)
        .with_cookies_from(&uploaded)
        .await
        .assert_redirect_contains("/edit");
    let saved = Meetup::first_where(Meetup::title.eq("Rust night"))
        .await?
        .expect("created");
    let description = saved.description.expect("a description");
    let [path] = attached(&description)[..] else {
        panic!("one image: {description}");
    };
    assert!(path.starts_with("meetups/") && path.ends_with(".png"), "{path}");
    assert_eq!(
        description,
        format!(r#"<p>The stage:</p><img alt="Stage" data-id="{path}">"#),
        "a private image keeps no URL, which would expire"
    );
    local.assert_exists(path).await;

    let edit = app
        .halogen()
        .edit::<MeetupResource>(saved.id)
        .acting_as(&admin)
        .await
        .assert_halogen();
    let url = edit
        .prop("fileUrls.description")
        .and_then(|urls| urls[path].as_str())
        .expect("the image's signed URL")
        .to_owned();
    assert!(url.contains("signature="), "{url}");
    Ok(())
}

#[laravel::test]
async fn a_foreign_or_forged_attachment_id_is_rejected(app: Application) -> laravel::Result<()> {
    let local = storage::fake("local")?;
    let admin = User::factory().create().await?;
    local.put("meetups/theirs.png", "theirs").await?;
    meetup("Theirs", Some(r#"<img data-id="meetups/theirs.png">"#)).await?;
    let mine = meetup("Mine", Some("<p>Mine</p>")).await?;

    for id in ["meetups/theirs.png", "forged"] {
        let description = format!(r#"<p>Mine</p><img data-id="{id}">"#);
        app.halogen()
            .update_raw::<MeetupResource>(
                mine.id,
                json!({ "title": "Mine", "starts_at": "18:30", "description": description }),
            )
            .acting_as(&admin)
            .header("accept", "application/json")
            .await
            .assert_unprocessable()
            .assert_invalid_messages(&[("description", "The selected description is invalid.")]);
        app.halogen()
            .store_raw::<MeetupResource>(json!({ "title": "New", "starts_at": "18:30", "description": description }))
            .acting_as(&admin)
            .header("accept", "application/json")
            .await
            .assert_unprocessable();
    }
    assert_eq!(
        Meetup::find_or_fail(mine.id).await?.description.as_deref(),
        Some("<p>Mine</p>")
    );
    app.assert_database_missing("meetups", json!({ "title": "New" })).await;
    local.assert_exists("meetups/theirs.png").await;
    Ok(())
}

#[laravel::test]
async fn an_image_the_content_drops_is_deleted(app: Application) -> laravel::Result<()> {
    let local = storage::fake("local")?;
    let admin = User::factory().create().await?;
    local.put("meetups/old.png", "old").await?;
    let saved = meetup("Rust night", Some(r#"<p>Old</p><img data-id="meetups/old.png">"#)).await?;

    // Keeping the stored image, with another change, keeps the file.
    app.halogen()
        .update_raw::<MeetupResource>(
            saved.id,
            json!({ "title": "Rust night", "starts_at": "18:30", "description": r#"<p>Kept</p><img src="https://signed.test/old.png" data-id="meetups/old.png">"# }),
        )
        .acting_as(&admin)
        .await
        .assert_redirect_to(format!("/admin/meetups/{}/edit", saved.id));
    assert_eq!(
        Meetup::find_or_fail(saved.id).await?.description.as_deref(),
        Some(r#"<p>Kept</p><img data-id="meetups/old.png">"#)
    );
    local.assert_exists("meetups/old.png").await;

    app.halogen()
        .update_raw::<MeetupResource>(
            saved.id,
            json!({ "title": "Rust night", "starts_at": "18:30", "description": "<p>Gone</p>" }),
        )
        .acting_as(&admin)
        .await
        .assert_redirect_to(format!("/admin/meetups/{}/edit", saved.id));
    local.assert_missing("meetups/old.png").await;
    assert!(stored_images(&local).await?.is_empty());
    Ok(())
}
