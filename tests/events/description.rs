//! The meetup's description: a rich editor that writes TipTap's JSON document, sanitized on every
//! save, whose images are stored on the `public` disk and keep their public URLs, since the website
//! shows the blurb.

use app::admin::resources::MeetupResource;
use app::models::{Meetup, Role, User};
use halogen::testing::prelude::*;
use laravel::db::Json;
use laravel::http::client::Attachment;
use laravel::model::create;
use laravel::storage::{self, FakeDisk};
use laravel::stream::TryStreamExt;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

use crate::support::staff;
use crate::support::{ActingAsStaff, forge};
use crate::{input, saved};

/// Uploads `file` as an image of the meetup form's description, as `user`, in a session of its own.
async fn upload(app: &Application, user: &User, file: Attachment) -> TestResponse {
    app.post("/admin/forge/uploads")
        .acting_as_staff(user)
        .header("accept", "application/json")
        .form([("resource", "meetups"), ("field", "description")])
        .attach("file", file)
        .await
}

fn token(upload: &TestResponse) -> String {
    upload.assert_ok();
    upload.json()["token"].as_str().expect("the upload's token").to_owned()
}

/// A document of one paragraph with `content`.
fn paragraph(content: Value) -> Value {
    json!({ "type": "doc", "content": [{ "type": "paragraph", "content": content }] })
}

fn text(text: &str) -> Value {
    json!({ "type": "text", "text": text })
}

fn image(attrs: Value) -> Value {
    json!({ "type": "image", "attrs": attrs })
}

async fn described(title: &str, description: Value) -> laravel::Result<Meetup> {
    create!(Meetup::factory() { title: title, description: Some(Json(description)) }).await
}

async fn stored_images(public: &FakeDisk) -> laravel::Result<Vec<String>> {
    public.files("meetups").try_collect().await
}

fn description(meetup: &Meetup) -> Option<Value> {
    meetup.description.clone().map(|description| description.0)
}

#[laravel::test]
async fn a_script_or_an_unsafe_link_posted_directly_is_stored_stripped(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let payload = json!({ "type": "doc", "content": [
        { "type": "paragraph", "attrs": { "onclick": "steal()" }, "content": [
            { "type": "text", "text": "Welcome", "marks": [{ "type": "bold" }, { "type": "comment" }] },
            { "type": "text", "text": "Join", "marks": [{ "type": "link", "attrs": { "href": "javascript:alert(1)" } }] },
        ] },
        { "type": "iframe", "attrs": { "src": "https://evil.test" } },
    ] });

    app.halogen()
        .tenant(&forge)
        .store_raw::<MeetupResource>(input("Rust night", json!({ "description": payload })))
        .acting_as_staff(&moderator)
        .await
        .assert_redirect_contains("/edit");
    let saved = saved("Rust night").await?;
    assert_eq!(
        description(&saved),
        Some(json!({ "type": "doc", "content": [
            { "type": "paragraph", "content": [
                { "type": "text", "text": "Welcome", "marks": [{ "type": "bold" }] },
                { "type": "text", "text": "Join" },
            ] },
        ] }))
    );
    app.halogen()
        .tenant(&forge)
        .edit::<MeetupResource>(saved.id)
        .acting_as_staff(&moderator)
        .await
        .assert_halogen()
        .equals("record.description.content.0.content.0.text", "Welcome");

    // HTML isn't a document, and an empty editor clears the description.
    for empty in [
        json!("<p>Hi</p>"),
        json!({ "type": "doc", "content": [{ "type": "paragraph" }] }),
    ] {
        app.halogen()
            .tenant(&forge)
            .update_raw::<MeetupResource>(saved.id, input("Rust night", json!({ "description": empty })))
            .acting_as_staff(&moderator)
            .await
            .assert_redirect_to(format!("/admin/forge/meetups/{}/edit", saved.id));
        assert_eq!(Meetup::find_or_fail(saved.id).await?.description, None);
    }
    Ok(())
}

#[laravel::test]
async fn an_attached_image_uploads_then_saves_with_its_public_url(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let public = storage::fake("public")?;
    let moderator = staff(Role::Moderator).await?;

    let uploaded = upload(&app, &moderator, Attachment::fake_image("stage.png", 64, 48)).await;
    let token = token(&uploaded);
    let content = paragraph(json!([
        text("The stage:"),
        image(json!({ "src": "blob:preview", "alt": "Stage", "id": token })),
    ]));
    app.halogen()
        .tenant(&forge)
        .store_raw::<MeetupResource>(input("Rust night", json!({ "description": content })))
        .acting_as_staff(&moderator)
        .with_cookies_from(&uploaded)
        .await
        .assert_redirect_contains("/edit");
    let stored = description(&saved("Rust night").await?).expect("a description");
    let attrs = &stored["content"][0]["content"][1]["attrs"];
    let path = attrs["id"].as_str().expect("the image's path");
    assert!(path.starts_with("meetups/") && path.ends_with(".png"), "{path}");
    let url = attrs["src"].as_str().expect("a public image keeps its URL");
    assert!(url.ends_with(path) && !url.contains("signature="), "{url}");
    assert_eq!(attrs["alt"], "Stage");
    public.assert_exists(path).await;
    Ok(())
}

#[laravel::test]
async fn a_foreign_or_forged_attachment_id_is_rejected(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let public = storage::fake("public")?;
    let moderator = staff(Role::Moderator).await?;
    public.put("meetups/theirs.png", "theirs").await?;
    described(
        "Theirs",
        paragraph(json!([image(json!({ "id": "meetups/theirs.png" }))])),
    )
    .await?;
    let mine = described("Mine", paragraph(json!([text("Mine")]))).await?;

    for id in ["meetups/theirs.png", "forged"] {
        let content = paragraph(json!([text("Mine"), image(json!({ "id": id }))]));
        app.halogen()
            .tenant(&forge)
            .update_raw::<MeetupResource>(mine.id, input("Mine", json!({ "description": content })))
            .acting_as_staff(&moderator)
            .header("accept", "application/json")
            .await
            .assert_unprocessable()
            .assert_invalid_messages(&[("description", "The selected description is invalid.")]);
        app.halogen()
            .tenant(&forge)
            .store_raw::<MeetupResource>(input("New", json!({ "description": content })))
            .acting_as_staff(&moderator)
            .header("accept", "application/json")
            .await
            .assert_unprocessable();
    }
    assert_eq!(
        description(&Meetup::find_or_fail(mine.id).await?),
        Some(paragraph(json!([text("Mine")])))
    );
    app.assert_database_missing("meetups", json!({ "title": "New" })).await;
    public.assert_exists("meetups/theirs.png").await;
    Ok(())
}

#[laravel::test]
async fn an_image_the_content_drops_is_deleted(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let public = storage::fake("public")?;
    let moderator = staff(Role::Moderator).await?;
    public.put("meetups/old.png", "old").await?;
    let saved = described(
        "Rust night",
        paragraph(json!([image(json!({ "id": "meetups/old.png" }))])),
    )
    .await?;

    // Keeping the stored image, with another change, keeps the file.
    let kept = paragraph(json!([text("Kept"), image(json!({ "id": "meetups/old.png" }))]));
    app.halogen()
        .tenant(&forge)
        .update_raw::<MeetupResource>(saved.id, input("Rust night", json!({ "description": kept })))
        .acting_as_staff(&moderator)
        .await
        .assert_redirect_to(format!("/admin/forge/meetups/{}/edit", saved.id));
    public.assert_exists("meetups/old.png").await;

    let gone = paragraph(json!([text("Gone")]));
    app.halogen()
        .tenant(&forge)
        .update_raw::<MeetupResource>(saved.id, input("Rust night", json!({ "description": gone })))
        .acting_as_staff(&moderator)
        .await
        .assert_redirect_to(format!("/admin/forge/meetups/{}/edit", saved.id));
    public.assert_missing("meetups/old.png").await;
    assert!(stored_images(&public).await?.is_empty());
    Ok(())
}
