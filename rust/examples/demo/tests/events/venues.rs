//! Venues: the form, whose map takes a place in two columns, which "Locate on map" fills from the address through
//! OpenStreetMap; the place in the list and on the View page; the View page's logistics, its meetups and the footer
//! widget that counts them; "Schedule a meetup", the View page's wizard; and the Meetups manager.

use app::admin::actions::{LocateOnMap, NOMINATIM};
use app::admin::relation_managers::MeetupsRelationManager;
use app::admin::resources::VenueResource;
use app::models::{Amenity, Meetup, MeetupKind, Role, User, Venue};
use halogen::testing::prelude::*;
use laravel::db::Json;
use laravel::http::client;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;
use serde_json::{Value, json};

use crate::support::{Queries, forge, staff};

/// A save's input of a venue in Hanoi called `name`, with `fields` besides.
fn venue_input(name: &str, fields: Value) -> Value {
    let mut input = json!({
        "name": name,
        "address": "12 Hang Bai, Hoan Kiem",
        "city": "Hanoi",
        "country_code": "VN",
        "capacity": 80,
    });
    if let Value::Object(fields) = fields {
        input.as_object_mut().unwrap().extend(fields);
    }
    input
}

fn pairs(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    pairs
        .iter()
        .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
        .collect()
}

async fn saved(name: &str) -> laravel::Result<Venue> {
    Ok(Venue::first_where(Venue::name.eq(name))
        .await?
        .expect("the venue is saved"))
}

/// The address of a venue in Hanoi, as the form holds it.
fn address() -> FormData<Venue> {
    FormData::new()
        .set(Venue::address, "12 Hang Bai, Hoan Kiem")
        .set(Venue::city, "Hanoi")
        .set(Venue::country_code, "VN")
}

#[laravel::test]
async fn locate_on_map_pins_the_address_that_openstreetmap_finds(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let create = app
        .halogen()
        .tenant(&forge)
        .create::<VenueResource>()
        .acting_as_past_challenge(&moderator)
        .await
        .assert_halogen();
    // The postcode and the city read as one control on the envelope.
    create
        .equals("resource.form.components.2.children.1.component", "FusedGroup")
        .equals("resource.form.components.2.children.1.children.0.name", "postal_code")
        .equals("resource.form.components.2.children.1.children.1.name", "city")
        .equals("resource.form.components.2.children.3.component", "Actions")
        .equals("resource.form.components.2.children.3.actions.0.name", "locate-on-map")
        .equals("formActions.locate-on-map", json!({}));

    let http = client::fake().with(
        "nominatim.openstreetmap.org/*",
        json!([{ "lat": "21.0245", "lon": "105.8532", "display_name": "12 Hàng Bài, Hoàn Kiếm, Hà Nội" }]),
    );
    app.halogen()
        .tenant(&forge)
        .call_form_action::<VenueResource, LocateOnMap>(address())
        .acting_as_past_challenge(&moderator)
        .await
        .assert_set(Venue::latitude, 21.0245)
        .assert_set(Venue::longitude, 105.8532);
    http.assert_sent(|request| {
        let url = request.url();
        url.starts_with(NOMINATIM)
            && url.contains("street=12+Hang+Bai%2C+Hoan+Kiem")
            && url.contains("city=Hanoi")
            && url.contains("countrycodes=vn")
            && url.contains("format=jsonv2")
            && url.contains("limit=1")
            && request
                .header("user-agent")
                .is_some_and(|agent| agent.starts_with("The Forge ("))
    });
    Ok(())
}

#[laravel::test]
async fn locate_on_map_leaves_the_pin_when_openstreetmap_finds_nothing(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let venue = create!(Venue::factory() { latitude: 21.0, longitude: 105.8 }).await?;

    let http = client::fake().with("nominatim.openstreetmap.org/*", json!([]));
    app.halogen()
        .tenant(&forge)
        .call_form_action::<VenueResource, LocateOnMap>(address())
        .record(venue.id)
        .acting_as_past_challenge(&moderator)
        .await
        .assert_not_set(Venue::latitude)
        .assert_not_set(Venue::longitude)
        .assert_json_path("notification.status", "warning");

    app.halogen()
        .tenant(&forge)
        .call_form_action::<VenueResource, LocateOnMap>(FormData::new().set(Venue::city, "Hanoi"))
        .acting_as_past_challenge(&moderator)
        .await
        .assert_status(422);
    http.assert_sent_count(1);

    app.halogen()
        .tenant(&forge)
        .call_form_action::<VenueResource, LocateOnMap>(address())
        .acting_as_past_challenge(&staff(Role::Viewer).await?)
        .await
        .assert_forbidden();
    http.assert_sent_count(1);
    Ok(())
}

#[laravel::test]
async fn a_venues_place_round_trips(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    app.halogen()
        .tenant(&forge)
        .store::<VenueResource>(
            FormData::new()
                .set(Venue::name, "Saigon Assembly Hall")
                .set(Venue::address, "45 Le Loi, District 1")
                .set(Venue::city, "Ho Chi Minh City")
                .set(Venue::country_code, "VN")
                .set(Venue::capacity, 150)
                .set(Venue::latitude, 10.7731)
                .set(Venue::longitude, 106.7009),
        )
        .acting_as_past_challenge(&moderator)
        .await
        .assert_redirect_contains("/edit");
    let hall = saved("Saigon Assembly Hall").await?;
    assert_eq!((hall.latitude, hall.longitude), (Some(10.7731), Some(106.7009)));

    app.halogen()
        .tenant(&forge)
        .show::<VenueResource>(hall.id)
        .acting_as_past_challenge(&moderator)
        .await
        .assert_halogen()
        .equals("record.place", json!({ "lat": 10.7731, "lng": 106.7009 }));

    app.halogen()
        .tenant(&forge)
        .update_raw::<VenueResource>(
            hall.id,
            venue_input("Saigon Assembly Hall", json!({ "latitude": null, "longitude": null })),
        )
        .acting_as_past_challenge(&moderator)
        .await
        .assert_redirect_to(format!("/admin/forge/venues/{}/edit", hall.id));
    let hall = Venue::find_or_fail(hall.id).await?;
    assert_eq!((hall.latitude, hall.longitude), (None, None));
    Ok(())
}

#[laravel::test]
async fn the_venue_form_writes_its_logistics(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    app.halogen()
        .tenant(&forge)
        .store_raw::<VenueResource>(venue_input(
            "The Forge Loft",
            json!({
                "postal_code": "100000",
                "phone": "+84 24 3826 0100",
                "website": "https://loft.theforge.example",
                "amenities": ["wifi", "projector"],
                "details": [["Wi-Fi", "Forge-Guest"], ["Door code", "2468#"]],
            }),
        ))
        .acting_as_past_challenge(&moderator)
        .await
        .assert_redirect_contains("/edit");
    let loft = saved("The Forge Loft").await?;
    assert_eq!(loft.postal_code.as_deref(), Some("100000"));
    assert_eq!(loft.phone.as_deref(), Some("+842438260100"));
    assert_eq!(loft.amenities.0, [Amenity::Wifi, Amenity::Projector]);
    assert_eq!(
        loft.details.0,
        pairs(&[("Wi-Fi", "Forge-Guest"), ("Door code", "2468#")])
    );

    // The team moves the door code first, as the organiser opens the door before they need the Wi-Fi.
    let edit = app.halogen().tenant(&forge).edit_url::<VenueResource>(loft.id);
    app.halogen()
        .tenant(&forge)
        .update_raw::<VenueResource>(
            loft.id,
            venue_input(
                "The Forge Loft",
                json!({ "details": [["Door code", "2468#"], ["Wi-Fi", "Forge-Guest"]] }),
            ),
        )
        .acting_as_past_challenge(&moderator)
        .submitted_from(&edit)
        .await
        .assert_redirect_contains("/edit");
    let reordered = [("Door code", "2468#"), ("Wi-Fi", "Forge-Guest")];
    assert_eq!(saved("The Forge Loft").await?.details.0, pairs(&reordered));
    app.halogen()
        .tenant(&forge)
        .edit::<VenueResource>(loft.id)
        .acting_as_past_challenge(&moderator)
        .await
        .assert_halogen()
        .equals(
            "record.details",
            json!([["Door code", "2468#"], ["Wi-Fi", "Forge-Guest"]]),
        );

    let invalid = [
        (json!({ "postal_code": "1000" }), "postal_code"),
        (json!({ "postal_code": "10000a" }), "postal_code"),
        (json!({ "postal_code": "1000000" }), "postal_code"),
        (json!({ "country_code": "US" }), "country_code"),
        (json!({ "country_code": "V1" }), "country_code"),
        (json!({ "phone": "+1 415 555 2671" }), "phone"),
        (json!({ "website": "loft.theforge.example" }), "website"),
        (json!({ "amenities": ["sauna"] }), "amenities"),
        (json!({ "details": [["Floor", 2]] }), "details"),
        (json!({ "details": [["Floor"]] }), "details"),
        (json!({ "details": { "Floor": "2" } }), "details"),
        (json!({ "capacity": 0 }), "capacity"),
    ];
    for (fields, name) in invalid {
        app.halogen()
            .tenant(&forge)
            .update_raw::<VenueResource>(loft.id, venue_input("The Forge Loft", fields))
            .acting_as_past_challenge(&moderator)
            .submitted_from(&edit)
            .await
            .assert_redirect_back_with_errors(&[name]);
    }
    assert_eq!(saved("The Forge Loft").await?.postal_code.as_deref(), Some("100000"));

    // A Bangkok venue's postcode has five digits.
    app.halogen()
        .tenant(&forge)
        .update_raw::<VenueResource>(
            loft.id,
            venue_input(
                "The Forge Loft",
                json!({ "postal_code": "10110", "country_code": "TH" }),
            ),
        )
        .acting_as_past_challenge(&moderator)
        .submitted_from(&edit)
        .await
        .assert_redirect_contains("/edit");
    assert_eq!(saved("The Forge Loft").await?.postal_code.as_deref(), Some("10110"));
    Ok(())
}

#[laravel::test]
async fn the_view_page_shows_the_logistics_and_the_meetups_held_there(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let loft = create!(Venue::factory() {
        name: "The Forge Loft",
        photos: Json(vec!["venues/hanoi-1.jpg".to_owned(), "venues/hanoi-2.jpg".to_owned()]),
        details: Json(pairs(&[("Door code", "2468#"), ("Wi-Fi", "Forge-Guest")])),
    })
    .await?;
    create!(Meetup::factory() { title: "Rust night", venue: &loft, paid: true, price: 150_000 }).await?;

    let show = app
        .halogen()
        .tenant(&forge)
        .show::<VenueResource>(loft.id)
        .acting_as_past_challenge(&moderator)
        .await
        .assert_halogen();
    show.equals("resource.infolist.columns", json!({ "default": 1, "md": 2, "2xl": 3, "4xl": 4 }))
        .equals(
            "record.details",
            json!([["Door code", "2468#"], ["Wi-Fi", "Forge-Guest"]]),
        )
        .equals("record.meetups.0.values.title", "Rust night")
        .equals("record.meetups.0.values.price", 150_000)
        .has_count("record.photos", 2);
    let entries = show.prop("resource.infolist.components").expect("the entries").clone();
    assert_eq!(entries[0]["icon"], "map-pin");
    assert_eq!(
        (&entries[3]["name"], &entries[3]["nameOf"]),
        (&json!("country_code"), &json!("country"))
    );
    assert_eq!(
        (&entries[5]["component"], &entries[5]["stacked"], &entries[5]["limit"]),
        (&json!("ImageEntry"), &json!(true), &json!(4))
    );
    assert_eq!(
        (&entries[6]["component"], &entries[6]["keyLabel"]),
        (&json!("KeyValueEntry"), &json!("Detail"))
    );
    let meetups = entries
        .as_array()
        .and_then(|entries| entries.iter().find(|entry| entry["component"] == "RepeatableEntry"))
        .expect("the meetups held there");
    assert_eq!(meetups["grid"], json!({ "default": 1, "md": 2 }));
    assert_eq!(meetups["children"][3]["numeric"], json!({ "currency": "VND" }));
    assert_eq!(meetups["children"][2]["format"], "time");

    // The door code and the Wi-Fi stay with the community team: a board member reads the rest.
    app.halogen()
        .tenant(&forge)
        .show::<VenueResource>(loft.id)
        .acting_as_past_challenge(&staff(Role::Viewer).await?)
        .await
        .assert_halogen()
        .missing("record.details")
        .equals("record.meetups.0.values.title", "Rust night");
    Ok(())
}

#[laravel::test]
async fn the_view_page_counts_the_meetups_booked_there_and_draws_them_per_month(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let loft = create!(Venue::factory() { name: "The Forge Loft" }).await?;
    for title in ["Rust night", "Go night"] {
        create!(Meetup::factory() { title, venue: &loft, starts_at: laravel::now().timestamp() }).await?;
    }
    let counted = Queries::matching(|sql| {
        sql.contains("from meetups") && sql.contains("count(") && sql.contains("group by meetups.venue_id")
    });

    app.halogen()
        .tenant(&forge)
        .show::<VenueResource>(loft.id)
        .acting_as_past_challenge(&staff(Role::Moderator).await?)
        .await
        .assert_halogen()
        .equals("resource.infolist.components.8.name", "meetups_count")
        .equals("resource.infolist.components.8.label", "Meetups booked")
        .equals("record.meetups_count", 2)
        .equals(
            "record.meetups_trend_starts_at",
            json!([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2]),
        );
    assert_eq!(counted.count(), 1, "one grouped query counts the bookings by venue");
    Ok(())
}

#[laravel::test]
async fn the_meetups_manager_comes_with_the_page_and_writes_nothing_of_its_own_on_the_view_page(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let loft = create!(Venue::factory() { name: "The Forge Loft" }).await?;
    let held = create!(Meetup::factory() { title: "Rust night", venue: &loft }).await?;
    let elsewhere = create!(Meetup::factory() { title: "Elsewhere" }).await?;

    // A venue's page is about its meetups: their table comes with it, without a tab's request.
    let show = app
        .halogen()
        .tenant(&forge)
        .show::<VenueResource>(loft.id)
        .acting_as_past_challenge(&moderator)
        .await
        .assert_halogen();
    show.equals("relationManagers.0.name", "meetups")
        .has_count("relationManager:meetups.records.data", 1)
        .equals("relationManager:meetups.records.data.0.id", held.id)
        .equals("relationManager:meetups.resource.table.headerActions", json!([]))
        .equals(
            "relationManager:meetups.resource.table.recordActions.0.name",
            "cancel-meetup",
        )
        .missing("relationManager:meetups.resource.table.recordActions.1");
    let kind = show
        .prop("relationManager:meetups.resource.table.columns.0")
        .expect("the kind column");
    assert_eq!(
        (
            &kind["component"],
            &kind["icons"][1]["icon"],
            &kind["colors"][1]["color"]
        ),
        (&json!("IconColumn"), &json!("hammer"), &json!("warning"))
    );
    let edit = app
        .halogen()
        .tenant(&forge)
        .edit::<VenueResource>(loft.id)
        .acting_as_past_challenge(&moderator)
        .await
        .assert_halogen();
    edit.has("relationManager:meetups.records")
        .equals("relationManager:meetups.resource.table.headerActions.0.name", "create");

    // A meetup booked from the venue's edit page takes place there.
    let meetups = app
        .halogen::<User>()
        .tenant(&forge)
        .relation_manager::<VenueResource, MeetupsRelationManager>(loft.id);
    meetups
        .store(
            FormData::new()
                .set(Meetup::title, "Postgres night")
                .set(Meetup::kind, MeetupKind::Talk)
                .set(Meetup::starts_at, laravel::now().plus(1.week()).timestamp()),
        )
        .acting_as_past_challenge(&moderator)
        .await
        .assert_redirect();
    let booked = Meetup::first_where(Meetup::title.eq("Postgres night"))
        .await?
        .expect("booked");
    assert_eq!(booked.venue_id, Some(loft.id));
    assert_eq!(Meetup::find_or_fail(elsewhere.id).await?.venue_id, None);
    Ok(())
}
