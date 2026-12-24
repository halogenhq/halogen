//! The files that open over a page: a meetup's decks and a venue's photos, which the server tells apart by
//! their bytes, and the link that the panel serves a PDF at.

use std::collections::BTreeMap;

use app::admin::resources::{MeetupResource, VenueResource};
use app::models::{Meetup, Role, Venue};
use halogen::testing::prelude::*;
use laravel::db::Json;
use laravel::model::create;
use laravel::storage;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;
use serde_json::{Value, json};

use crate::meetup;
use crate::support::{forge, staff};

const DECK: &[u8] = include_bytes!("../../../../../examples/forge/media/slides/shipping-rust.pdf");
const PHOTO: &[u8] = include_bytes!("../../../../../examples/forge/media/venues/hanoi-1.jpg");

async fn slides(app: &Application, meetup: &Meetup) -> laravel::Result<Value> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let view = app
        .halogen()
        .tenant(&forge)
        .show::<MeetupResource>(meetup.id)
        .acting_as_past_challenge(&moderator)
        .await
        .assert_halogen();
    Ok(view.prop("record").expect("the meetup")["slides"].clone())
}

#[laravel::test]
async fn a_meetups_files_open_by_their_bytes_whatever_their_names_say(app: Application) -> laravel::Result<()> {
    let public = storage::fake("public")?;
    public.put("slides/deck.pdf", DECK).await?;
    public
        .put("slides/page.pdf", "<html><script>alert(1)</script></html>")
        .await?;
    public
        .put("slides/drawing.pdf", "<svg xmlns='http://www.w3.org/2000/svg'/>")
        .await?;
    let mut night = meetup("Rust night").await?;
    let paths = [
        "slides/deck.pdf",
        "slides/page.pdf",
        "slides/drawing.pdf",
        "slides/gone.pdf",
    ];
    night
        .update()
        .slides(Json(paths.map(str::to_owned).to_vec()))
        .slide_names(Json(BTreeMap::from([(
            "slides/deck.pdf".to_owned(),
            "Async Rust.pdf".to_owned(),
        )])))
        .await?;

    let slides = slides(&app, &night).await?;
    let shown: Vec<_> = slides
        .as_array()
        .expect("the decks")
        .iter()
        .map(|file| {
            (
                file["name"].as_str(),
                file["viewer"].as_str(),
                file.get("url").is_some(),
            )
        })
        .collect();
    assert_eq!(
        shown,
        [
            (Some("Async Rust.pdf"), Some("pdf"), true),
            (Some("page.pdf"), None, false),
            (Some("drawing.pdf"), None, false),
            (Some("gone.pdf"), None, false),
        ]
    );
    assert_eq!(slides[3], json!({ "name": "gone.pdf" }));

    // What has no viewer only downloads.
    app.get(slides[1]["downloadUrl"].as_str().expect("its download"))
        .await
        .assert_ok()
        .assert_download("page.pdf");
    Ok(())
}

#[laravel::test]
async fn a_pdfs_link_serves_that_pdf_until_it_expires(app: Application) -> laravel::Result<()> {
    let public = storage::fake("public")?;
    public.put("slides/deck.pdf", DECK).await?;
    let mut night = meetup("Rust night").await?;
    night.update().slides(Json(vec!["slides/deck.pdf".to_owned()])).await?;
    let slides = slides(&app, &night).await?;
    let link = slides[0]["url"].as_str().expect("its URL").to_owned();
    app.get(&link)
        .await
        .assert_ok()
        .assert_header("content-type", "application/pdf");

    // Another file took its path.
    public.put("slides/deck.pdf", "<html></html>").await?;
    app.get(&link).await.assert_not_found();
    public.delete("slides/deck.pdf").await?;
    app.get(&link).await.assert_not_found();
    public.put("slides/deck.pdf", DECK).await?;

    // No other value that the application encrypts names a file.
    let other = laravel::crypt::encrypt(json!({ "disk": "public", "path": "slides/deck.pdf" }))?;
    app.get(format!("/admin/uploads/pdf?file={other}"))
        .await
        .assert_not_found();
    app.get(format!("{link}x")).await.assert_not_found();

    app.travel(31.minutes());
    app.get(&link).await.assert_not_found();
    Ok(())
}

#[laravel::test]
async fn a_venues_photo_opens_only_as_an_image(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let viewer = staff(Role::Viewer).await?;
    let public = storage::fake("public")?;
    public.put("venues/room.jpg", PHOTO).await?;
    public
        .put("venues/plan.jpg", "<svg xmlns='http://www.w3.org/2000/svg'/>")
        .await?;
    let photos = Json(vec!["venues/room.jpg".to_owned(), "venues/plan.jpg".to_owned()]);
    let venue = create!(Venue::factory() { photos }).await?;

    let view = app
        .halogen()
        .tenant(&forge)
        .show::<VenueResource>(venue.id)
        .acting_as_past_challenge(&viewer)
        .await
        .assert_halogen();
    let photos = &view.prop("record").expect("the venue")["photos"];
    assert_eq!(photos[0]["viewer"], "image");
    assert_eq!(photos[0]["type"], "image/jpeg");
    app.get(photos[0]["url"].as_str().expect("its URL"))
        .await
        .assert_ok()
        .assert_header("content-type", "image/jpeg")
        .assert_header_contains("content-disposition", "inline");
    assert!(photos[1].is_string(), "an SVG shows without opening: {}", photos[1]);
    Ok(())
}
