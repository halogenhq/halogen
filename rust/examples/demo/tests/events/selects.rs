//! The meetup form's selects: a venue booked through a short form, or its details fixed, from the
//! meetup without leaving it, with the door code kept from those who don't open the venue, and the
//! languages in the order the meetup speaks them.

use std::collections::BTreeMap;

use app::admin::resources::MeetupResource;
use app::models::{Role, Venue};
use halogen::testing::prelude::*;
use laravel::db::Json;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

use crate::support::staff;
use crate::support::{ActingAsStaff, forge};
use crate::{input, saved};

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
async fn a_moderator_books_a_venue_from_the_meetup_and_fixes_its_details(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let create = app
        .halogen()
        .tenant(&forge)
        .create::<MeetupResource>()
        .acting_as_staff(&moderator)
        .await
        .assert_halogen();
    let field = create.form_field("venue_id");
    assert_eq!(
        (&field["createOptionForm"], &field["editOptionForm"]),
        (&json!(true), &json!(true))
    );

    // The new venue saves through the venue resource and comes back labelled as the select labels it.
    app.halogen()
        .tenant(&forge)
        .create_option::<MeetupResource, Venue>("venue_id", venue("Toong Hoàn Kiếm", "Hà Nội"))
        .acting_as_staff(&moderator)
        .from("/admin/forge/meetups/create")
        .follow_redirects()
        .await
        .assert_halogen()
        .flash("option.label", "Toong Hoàn Kiếm (Hà Nội)");
    let booked = Venue::first_where(Venue::name.eq("Toong Hoàn Kiếm"))
        .await?
        .expect("the venue is booked");

    // The edit modal starts from the venue, and its save relabels the choice.
    let modal = app
        .halogen()
        .tenant(&forge)
        .edit_option_form::<MeetupResource>("venue_id", booked.id)
        .acting_as_staff(&moderator)
        .await
        .assert_ok()
        .json();
    assert_eq!(modal["heading"], "Edit venue");
    assert_eq!(modal["record"]["name"], "Toong Hoàn Kiếm");
    app.halogen()
        .tenant(&forge)
        .update_option::<MeetupResource, Venue>("venue_id", booked.id, venue("Toong Hoàn Kiếm", "Hanoi"))
        .acting_as_staff(&moderator)
        .from("/admin/forge/meetups/create")
        .follow_redirects()
        .await
        .assert_halogen()
        .flash("option.value", booked.id.to_string())
        .flash("option.label", "Toong Hoàn Kiếm (Hanoi)");
    assert_eq!(Venue::find_or_fail(booked.id).await?.city, "Hanoi");
    Ok(())
}

#[laravel::test]
async fn a_venue_booked_from_a_meetup_takes_what_the_night_needs(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let modal = app
        .halogen()
        .tenant(&forge)
        .option_form::<MeetupResource>("venue_id")
        .acting_as_staff(&moderator)
        .await
        .assert_option_form();
    assert_eq!(modal.heading, "Create venue");
    let form = serde_json::to_value(&modal.form)?;
    let fields: Vec<_> = form["components"]
        .as_array()
        .expect("the booking form's fields")
        .iter()
        .map(|field| field["name"].clone())
        .collect();
    assert_eq!(fields, ["name", "capacity", "address", "city", "country_code"]);

    // The venue saves through the venue resource, which leaves what the form doesn't ask for.
    let door_code = Json(BTreeMap::from([("Door code".to_owned(), "2468#".to_owned())]));
    app.halogen()
        .tenant(&forge)
        .create_option::<MeetupResource, Venue>(
            "venue_id",
            venue("Toong Hoàn Kiếm", "Hà Nội").set(Venue::details, door_code),
        )
        .acting_as_staff(&moderator)
        .from("/admin/forge/meetups/create")
        .follow_redirects()
        .await
        .assert_halogen()
        .flash("option.label", "Toong Hoàn Kiếm (Hà Nội)");
    let booked = Venue::first_where(Venue::name.eq("Toong Hoàn Kiếm"))
        .await?
        .expect("the venue is booked");
    assert!(booked.details.0.is_empty());

    // The form's own rules hold.
    app.halogen()
        .tenant(&forge)
        .create_option::<MeetupResource, Venue>("venue_id", venue("Elsewhere", "Huế").set(Venue::country_code, "FR"))
        .acting_as_staff(&moderator)
        .await
        .assert_unprocessable()
        .assert_invalid(&["country_code"]);
    app.assert_database_missing("venues", json!({ "name": "Elsewhere" }))
        .await;
    Ok(())
}

#[laravel::test]
async fn the_venue_modal_keeps_the_door_code_with_the_community_team(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let moderator = staff(Role::Moderator).await?;
    let loft = create!(Venue::factory() {
        name: "The Forge Loft",
        photos: Json(vec!["venues/hanoi-1.jpg".to_owned()]),
        details: Json(BTreeMap::from([("Door code".to_owned(), "2468#".to_owned())])),
    })
    .await?;

    // An editor may fix the venue, but its modal carries neither the details' field nor their values.
    let modal = app
        .halogen()
        .tenant(&forge)
        .edit_option_form::<MeetupResource>("venue_id", loft.id)
        .acting_as_staff(&editor)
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
        .edit_option_form::<MeetupResource>("venue_id", loft.id)
        .acting_as_staff(&moderator)
        .await
        .assert_ok()
        .json();
    assert_eq!(modal["record"]["details"], json!({ "Door code": "2468#" }));
    Ok(())
}

#[laravel::test]
async fn a_viewer_books_no_venue_from_the_meetup(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let viewer = staff(Role::Viewer).await?;
    let place = create!(Venue::factory() { name: "Dreamplex" }).await?;
    app.halogen()
        .tenant(&forge)
        .create_option::<MeetupResource, Venue>("venue_id", venue("Elsewhere", "Huế"))
        .acting_as_staff(&viewer)
        .await
        .assert_forbidden();
    // The edit modal opens under the venue policy's `update`, and its save goes back with the denial.
    app.halogen()
        .tenant(&forge)
        .edit_option_form::<MeetupResource>("venue_id", place.id)
        .acting_as_staff(&viewer)
        .await
        .assert_forbidden();
    app.halogen()
        .tenant(&forge)
        .update_option::<MeetupResource, Venue>("venue_id", place.id, venue("Elsewhere", "Huế"))
        .acting_as_staff(&viewer)
        .from("/admin/forge/meetups")
        .await
        .assert_redirect_to("/admin/forge/meetups");
    assert_eq!(Venue::find_or_fail(place.id).await?.name, "Dreamplex");
    Ok(())
}

#[laravel::test]
async fn the_languages_keep_the_order_the_meetup_speaks_them_in(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let create = app
        .halogen()
        .tenant(&forge)
        .create::<MeetupResource>()
        .acting_as_staff(&moderator)
        .await
        .assert_halogen();
    assert_eq!(create.form_field("languages")["reorderable"], true);

    app.halogen()
        .tenant(&forge)
        .store_raw::<MeetupResource>(input("Bilingual", json!({ "languages": ["en", "vi"] })))
        .acting_as_staff(&moderator)
        .await
        .assert_redirect_contains("/edit");
    assert_eq!(saved("Bilingual").await?.languages.0, ["en", "vi"]);
    Ok(())
}
