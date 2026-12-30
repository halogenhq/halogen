//! The speakers' decks: the meetup form's slides, which keep the names they had on the speakers'
//! computers, and the "Upload slides" action, which adds decks after the meetup through a modal whose
//! uploads serve that action alone.

use std::collections::BTreeMap;

use app::admin::actions::{UploadSlides, UploadSlidesInput};
use app::admin::resources::MeetupResource;
use app::models::{Meetup, Role, User};
use halogen::testing::prelude::*;
use laravel::db::Json;
use laravel::http::client::Attachment;
use laravel::storage;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::json;

use crate::meetup;
use crate::support::{forge, staff};

/// A deck called `name`: the seed's own, since the field checks that its content is a PDF.
fn deck(name: &str) -> Attachment {
    Attachment::from_data(
        include_bytes!("../../../../../examples/forge/media/slides/shipping-rust.pdf").as_slice(),
        name,
    )
}

/// Uploads `file` for the slides of the "Upload slides" action's modal on `meetup`, as `user`.
async fn upload_slides(app: &Application, user: &User, meetup: &Meetup, file: Attachment) -> TestResponse {
    let forge = forge().await.expect("The Forge");
    app.halogen()
        .tenant(&forge)
        .action_upload::<MeetupResource, UploadSlides>(meetup.id, UploadSlidesInput::slides, file)
        .acting_as_past_challenge(user)
        .await
}

fn uploading(tokens: &[&str]) -> UploadSlidesInput {
    UploadSlidesInput {
        slides: Json(tokens.iter().map(|token| (*token).to_owned()).collect()),
        slide_names: Json(BTreeMap::new()),
    }
}

#[laravel::test]
async fn uploaded_slides_join_the_meetups_under_their_own_names(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let public = storage::fake("public")?;
    let moderator = staff(Role::Moderator).await?;
    let mut rust = meetup("Rust night").await?;
    rust.update()
        .slides(Json(vec!["slides/intro.pdf".to_owned()]))
        .slide_names(Json(BTreeMap::from([(
            "slides/intro.pdf".to_owned(),
            "Intro.pdf".to_owned(),
        )])))
        .await?;

    let uploaded = upload_slides(&app, &moderator, &rust, deck("Async Rust.pdf")).await;
    let slides = uploaded.assert_upload_token();
    app.halogen()
        .tenant(&forge)
        .call_action::<MeetupResource, UploadSlides>(rust.id, uploading(&[&slides]))
        .acting_as_past_challenge(&moderator)
        .with_cookies_from(&uploaded)
        .await
        .assert_redirect();

    let rust = Meetup::find_or_fail(rust.id).await?;
    let [intro, path] = rust.slides.0.as_slice() else {
        panic!("two decks: {:?}", rust.slides.0);
    };
    assert_eq!(intro, "slides/intro.pdf");
    assert!(path.starts_with("slides/") && path.ends_with(".pdf"), "{path}");
    public.assert_exists(path).await;
    assert_eq!(
        rust.slide_names.0,
        BTreeMap::from([
            ("slides/intro.pdf".to_owned(), "Intro.pdf".to_owned()),
            (path.clone(), "Async Rust.pdf".to_owned()),
        ])
    );

    // The disk keeps the deck under a random name, and its download has the speaker's.
    let edit = app
        .halogen()
        .tenant(&forge)
        .edit::<MeetupResource>(rust.id)
        .acting_as_past_challenge(&moderator)
        .await
        .assert_halogen();
    let url = |prop: &str| {
        edit.prop(prop)
            .and_then(|urls| urls["slides"][path.as_str()].as_str())
            .unwrap_or_else(|| panic!("the deck's URL in {prop}"))
            .to_owned()
    };
    app.get(url("downloadUrls"))
        .await
        .assert_ok()
        .assert_download("Async Rust.pdf")
        .assert_header("content-type", "application/pdf");
    app.get(url("fileUrls"))
        .await
        .assert_ok()
        .assert_header_contains("content-disposition", "inline");
    Ok(())
}

#[laravel::test]
async fn the_form_offers_each_deck_under_its_name(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let rust = meetup("Rust night").await?;
    let page = app
        .halogen()
        .tenant(&forge)
        .edit::<MeetupResource>(rust.id)
        .acting_as_past_challenge(&moderator)
        .await
        .assert_halogen()
        .resource::<MeetupResource>();
    let slides = page.form_field(Meetup::slides);
    assert_eq!(
        (&slides["fileNamesField"], &slides["downloadable"], &slides["maxSize"]),
        (&json!("slide_names"), &json!(true), &json!(20_480))
    );
    assert_eq!(page.form_field(Meetup::slide_names)["component"], "Hidden");
    Ok(())
}
