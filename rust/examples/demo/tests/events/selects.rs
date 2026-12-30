//! The meetup form's venue select: a venue booked through a short form, or its details fixed, from the
//! meetup without leaving it, with the door code kept from those who don't open the venue.

use app::admin::resources::MeetupResource;
use app::models::{Meetup, Role, Venue};
use halogen::testing::prelude::*;
use laravel::db::Json;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

use crate::support::{forge, staff};

/// A venue's input, as the venue form's modal sends it.
fn venue(name: &str, city: &str) -> FormData<Venue> {
    FormData::new()
        .set(Venue::name, name)
        .set(Venue::capacity, 80)
        .set(Venue::address, "12 Lý Thái Tổ")
        .set(Venue::city, city)
        .set(Venue::country_code, "VN")
}

#[laravel::test]
async fn the_venue_modal_keeps_the_door_code_with_the_community_team(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let moderator = staff(Role::Moderator).await?;
    let loft = create!(Venue::factory() {
        name: "The Forge Loft",
        photos: Json(vec!["venues/hanoi-1.jpg".to_owned()]),
        details: Json(vec![("Door code".to_owned(), "2468#".to_owned())]),
    })
    .await?;

    // An editor may fix the venue, but its modal carries neither the details' field nor their values.
    let modal = app
        .halogen()
        .tenant(&forge)
        .edit_option_form::<MeetupResource>(Meetup::venue_id, loft.id)
        .acting_as_past_challenge(&editor)
        .await
        .assert_ok()
        .json();
    assert_eq!(modal["record"]["name"], "The Forge Loft");
    assert_eq!(modal["record"].get("details"), None);
    assert!(!modal["form"].to_string().contains("\"details\""));
    // Its photos upload for the venue it edits.
    assert_eq!(
        (&modal["resource"], &modal["recordKey"]),
        (&json!("venues"), &json!(loft.id.to_string()))
    );
    let photo = modal["fileUrls"]["photos"]["venues/hanoi-1.jpg"]
        .as_str()
        .unwrap_or_default();
    assert!(photo.ends_with("/venues/hanoi-1.jpg"), "{photo}");

    let modal = app
        .halogen()
        .tenant(&forge)
        .edit_option_form::<MeetupResource>(Meetup::venue_id, loft.id)
        .acting_as_past_challenge(&moderator)
        .await
        .assert_ok()
        .json();
    assert_eq!(modal["record"]["details"], json!([["Door code", "2468#"]]));
    Ok(())
}

#[laravel::test]
async fn a_viewer_books_no_venue_from_the_meetup(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let viewer = staff(Role::Viewer).await?;
    let place = create!(Venue::factory() { name: "Dreamplex" }).await?;
    app.halogen()
        .tenant(&forge)
        .create_option::<MeetupResource, Venue>(Meetup::venue_id, venue("Elsewhere", "Huế"))
        .acting_as_past_challenge(&viewer)
        .from("/admin/forge/meetups")
        .await
        .assert_redirect_to("/admin/forge/meetups");
    assert_eq!(Venue::query().filter(Venue::name.eq("Elsewhere")).count().await?, 0);
    // The edit modal opens under the venue policy's `update`, and its save goes back with the denial.
    app.halogen()
        .tenant(&forge)
        .edit_option_form::<MeetupResource>(Meetup::venue_id, place.id)
        .acting_as_past_challenge(&viewer)
        .await
        .assert_forbidden();
    app.halogen()
        .tenant(&forge)
        .update_option::<MeetupResource, Venue>(Meetup::venue_id, place.id, venue("Elsewhere", "Huế"))
        .acting_as_past_challenge(&viewer)
        .from("/admin/forge/meetups")
        .await
        .assert_redirect_to("/admin/forge/meetups");
    assert_eq!(Venue::find_or_fail(place.id).await?.name, "Dreamplex");
    Ok(())
}
