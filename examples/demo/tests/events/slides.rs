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

use crate::support::staff;
use crate::support::{ActingAsStaff, forge};
use crate::{input, meetup};

/// A deck called `name`: the seed's own, since the field checks that its content is a PDF.
fn deck(name: &str) -> Attachment {
    Attachment::from_data(
        include_bytes!("../../database/seeders/media/slides/shipping-rust.pdf").as_slice(),
        name,
    )
}

/// Uploads `file` for the field `field` of the modal of the action `action` on `meetup`, as `user`.
async fn upload_for(
    app: &Application,
    user: &User,
    meetup: &Meetup,
    (action, field): (&str, &str),
    file: Attachment,
) -> TestResponse {
    let record = meetup.id.to_string();
    app.post("/admin/forge/uploads")
        .acting_as_staff(user)
        .header("accept", "application/json")
        .form([
            ("resource", "meetups"),
            ("record", record.as_str()),
            ("action", action),
            ("field", field),
        ])
        .attach("file", file)
        .await
}

/// The slides of the "Upload slides" action.
const SLIDES: (&str, &str) = ("upload-slides", "slides");

fn token(upload: &TestResponse) -> String {
    upload.assert_ok();
    upload.json()["token"].as_str().expect("the upload's token").to_owned()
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

    let uploaded = upload_for(&app, &moderator, &rust, SLIDES, deck("Async Rust.pdf")).await;
    let slides = token(&uploaded);
    app.halogen()
        .tenant(&forge)
        .call_action::<MeetupResource, UploadSlides>(rust.id, uploading(&[&slides]))
        .acting_as_staff(&moderator)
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
    Ok(())
}

#[laravel::test]
async fn an_actions_upload_serves_that_action_alone(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    storage::fake("public")?;
    let moderator = staff(Role::Moderator).await?;
    let rust = meetup("Rust night").await?;
    let uploaded = upload_for(&app, &moderator, &rust, SLIDES, deck("Async Rust.pdf")).await;
    let slides = token(&uploaded);

    // The meetup's own form, whose slides field takes the same files, refuses the action's token.
    app.halogen()
        .tenant(&forge)
        .update_raw::<MeetupResource>(rust.id, input("Rust night", json!({ "slides": [&slides] })))
        .acting_as_staff(&moderator)
        .with_cookies_from(&uploaded)
        .header("accept", "application/json")
        .await
        .assert_unprocessable()
        .assert_invalid_messages(&[("slides", "The selected slides is invalid.")]);
    assert!(Meetup::find_or_fail(rust.id).await?.slides.0.is_empty());

    // And the action refuses the form's.
    let record = rust.id.to_string();
    let for_form = app
        .post("/admin/forge/uploads")
        .acting_as_staff(&moderator)
        .header("accept", "application/json")
        .form([
            ("resource", "meetups"),
            ("record", record.as_str()),
            ("field", "slides"),
        ])
        .attach("file", deck("Async Rust.pdf"))
        .await;
    let form_slides = token(&for_form);
    app.halogen()
        .tenant(&forge)
        .call_action::<MeetupResource, UploadSlides>(rust.id, uploading(&[&form_slides]))
        .acting_as_staff(&moderator)
        .with_cookies_from(&for_form)
        .header("accept", "application/json")
        .await
        .assert_unprocessable()
        .assert_invalid_messages(&[("slides", "The selected slides is invalid.")]);
    assert!(Meetup::find_or_fail(rust.id).await?.slides.0.is_empty());
    Ok(())
}

#[laravel::test]
async fn only_whoever_runs_the_action_uploads_for_it(app: Application) -> laravel::Result<()> {
    storage::fake("public")?;
    let rust = meetup("Rust night").await?;
    let viewer = staff(Role::Viewer).await?;
    upload_for(&app, &viewer, &rust, SLIDES, deck("Async Rust.pdf"))
        .await
        .assert_forbidden();

    let moderator = staff(Role::Moderator).await?;
    // An action without such a field, and no such action.
    for target in [("add-speakers", "slides"), ("publish", "slides")] {
        upload_for(&app, &moderator, &rust, target, deck("Async Rust.pdf"))
            .await
            .assert_not_found();
    }
    // The field's rules take PDFs alone.
    upload_for(
        &app,
        &moderator,
        &rust,
        SLIDES,
        Attachment::fake_image("photo.png", 16, 16),
    )
    .await
    .assert_unprocessable()
    .assert_invalid(&["file"]);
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
        .acting_as_staff(&moderator)
        .await
        .assert_halogen();
    let slides = page.form_field("slides");
    assert_eq!(
        (&slides["fileNamesField"], &slides["downloadable"], &slides["maxSize"]),
        (&json!("slide_names"), &json!(true), &json!(20_480))
    );
    assert_eq!(page.form_field("slide_names")["component"], "Hidden");
    Ok(())
}
