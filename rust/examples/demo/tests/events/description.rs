//! The meetup's description: a rich editor that writes TipTap's JSON document, whose images are
//! stored on the `public` disk and keep their public URLs, since the website shows the blurb.

use app::admin::resources::MeetupResource;
use app::models::{Role, User};
use halogen::testing::prelude::*;
use laravel::http::client::Attachment;
use laravel::storage;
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
    let stored = saved("Rust night").await?.description.expect("a description");
    let attrs = &stored["content"][0]["content"][1]["attrs"];
    let path = attrs["id"].as_str().expect("the image's path");
    assert!(path.starts_with("meetups/") && path.ends_with(".png"), "{path}");
    let url = attrs["src"].as_str().expect("a public image keeps its URL");
    assert!(url.ends_with(path) && !url.contains("signature="), "{url}");
    assert_eq!(attrs["alt"], "Stage");
    public.assert_exists(path).await;
    Ok(())
}
