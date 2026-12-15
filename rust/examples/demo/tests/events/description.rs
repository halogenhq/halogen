//! The meetup's description: a rich editor that writes TipTap's JSON document, whose images are
//! stored on the `public` disk and keep their public URLs, since the website shows the blurb.

use app::admin::resources::MeetupResource;
use app::models::{Meetup, Role};
use halogen::testing::prelude::*;
use laravel::http::client::Attachment;
use laravel::storage;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

use crate::support::{forge, staff};
use crate::{input, saved};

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

    let uploaded = app
        .halogen()
        .tenant(&forge)
        .upload::<MeetupResource>(Meetup::description, Attachment::fake_image("stage.png", 64, 48))
        .acting_as_past_challenge(&moderator)
        .await;
    let token = uploaded.assert_upload_token();
    let content = paragraph(json!([
        text("The stage:"),
        image(json!({ "src": "blob:preview", "alt": "Stage", "id": token })),
    ]));
    app.halogen()
        .tenant(&forge)
        .store_raw::<MeetupResource>(input("Rust night", json!({ "description": content })))
        .acting_as_past_challenge(&moderator)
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
