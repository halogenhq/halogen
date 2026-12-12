//! Venues: the form, whose map picker is a host field with typed props and a typed `Location`, which
//! "Locate on map" fills from the address through OpenStreetMap; the list's and the View page's location, host components
//! too, whose props are what their `.schema.json` describes; the View page's logistics, its meetups and the footer widget that counts them; "Schedule a
//! meetup", the View page's wizard; and the Meetups manager.

use std::collections::BTreeMap;

use app::admin::actions::{
    CancelMeetup, CancelMeetupInput, LocateOnMap, NOMINATIM, ScheduleMeetup, ScheduleMeetupInput,
};
use app::admin::relation_managers::MeetupsRelationManager;
use app::admin::resources::{MeetupResource, VenueResource};
use app::models::{Amenity, Location, Meetup, MeetupKind, Role, User, Venue};
use halogen::Status;
use halogen::action::EditAction;
use halogen::testing::prelude::*;
use laravel::db::Json;
use laravel::http::client;
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::{Dates, Timestamp, ToSpan};
use laravel::url;
use serde_json::{Value, json};

use crate::error_names;
use crate::support::{ActingAsStaff, forge};
use crate::support::{Queries, names, staff};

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

async fn saved(name: &str) -> laravel::Result<Venue> {
    Ok(Venue::first_where(Venue::name.eq(name))
        .await?
        .expect("the venue is saved"))
}

#[laravel::test]
async fn a_host_field_receives_its_typed_props(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let create = app
        .halogen()
        .tenant(&forge)
        .create::<VenueResource>()
        .acting_as_staff(&moderator)
        .await
        .assert_halogen();
    let picker = create.form_field("location");
    assert_eq!(picker["component"], "MapPicker");
    assert_eq!(picker["custom"], "field");
    assert_eq!(picker["label"], "Location");
    assert_eq!(picker["props"], json!({ "center": [21.0285, 105.8542], "zoom": 12 }));
    Ok(())
}

#[test]
fn the_venues_host_components_receive_what_their_schemas_describe() {
    let panel = app::admin::panel();
    assert_custom_props(
        &panel,
        "MapPicker",
        include_str!("../../resources/js/halogen/map-picker.schema.json"),
    );
    for component in ["LocationColumn", "LocationEntry"] {
        assert_custom_props(
            &panel,
            component,
            include_str!("../../resources/js/halogen/location.schema.json"),
        );
    }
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
        .acting_as_staff(&moderator)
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
        .acting_as_staff(&moderator)
        .await
        .assert_set(
            Venue::location,
            Location {
                lat: 21.0245,
                lng: 105.8532,
            },
        );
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
    let pinned = Location { lat: 21.0, lng: 105.8 };
    let venue = create!(Venue::factory() { location: pinned }).await?;

    let http = client::fake().with("nominatim.openstreetmap.org/*", json!([]));
    app.halogen()
        .tenant(&forge)
        .call_form_action::<VenueResource, LocateOnMap>(address())
        .record(venue.id)
        .acting_as_staff(&moderator)
        .await
        .assert_not_set(Venue::location)
        .assert_json_path("notification.status", "warning");

    app.halogen()
        .tenant(&forge)
        .call_form_action::<VenueResource, LocateOnMap>(FormData::new().set(Venue::city, "Hanoi"))
        .acting_as_staff(&moderator)
        .await
        .assert_status(422);
    http.assert_sent_count(1);

    app.halogen()
        .tenant(&forge)
        .call_form_action::<VenueResource, LocateOnMap>(address())
        .acting_as_staff(&staff(Role::Viewer).await?)
        .await
        .assert_forbidden();
    http.assert_sent_count(1);
    Ok(())
}

#[laravel::test]
async fn a_host_field_round_trips_its_value(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let location = Location {
        lat: 10.7731,
        lng: 106.7009,
    };

    app.halogen()
        .tenant(&forge)
        .store::<VenueResource>(
            FormData::new()
                .set(Venue::name, "Saigon Assembly Hall")
                .set(Venue::address, "45 Le Loi, District 1")
                .set(Venue::city, "Ho Chi Minh City")
                .set(Venue::country_code, "VN")
                .set(Venue::capacity, 150)
                .set(Venue::location, location),
        )
        .acting_as_staff(&moderator)
        .await
        .assert_redirect_contains("/edit");
    let hall = saved("Saigon Assembly Hall").await?;
    assert_eq!(hall.location, Some(location));

    app.halogen()
        .tenant(&forge)
        .edit::<VenueResource>(hall.id)
        .acting_as_staff(&moderator)
        .await
        .assert_halogen()
        .equals("record.location", json!({ "lat": 10.7731, "lng": 106.7009 }));

    // Clearing the picker stores no location.
    app.halogen()
        .tenant(&forge)
        .update_raw::<VenueResource>(
            hall.id,
            venue_input("Saigon Assembly Hall", json!({ "location": null })),
        )
        .acting_as_staff(&moderator)
        .await
        .assert_redirect_to(format!("/admin/forge/venues/{}/edit", hall.id));
    assert_eq!(Venue::find_or_fail(hall.id).await?.location, None);
    Ok(())
}

#[laravel::test]
async fn a_host_field_refuses_a_point_without_both_coordinates(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let pinned = Location {
        lat: 21.0245,
        lng: 105.8532,
    };
    let loft = create!(Venue::factory() { name: "The Forge Loft", location: pinned }).await?;
    let edit = app.halogen().tenant(&forge).edit_url::<VenueResource>(loft.id);

    // The picker's text inputs hold one coordinate while the organiser types the other.
    for point in [
        json!({ "lat": null, "lng": 105.8532 }),
        json!({ "lat": 21.0245 }),
        json!({ "lat": "north", "lng": 105.8532 }),
        json!([21.0245, 105.8532]),
    ] {
        app.halogen()
            .tenant(&forge)
            .update_raw::<VenueResource>(loft.id, venue_input("The Forge Loft", json!({ "location": point })))
            .acting_as_staff(&moderator)
            .submitted_from(&edit)
            .await
            .assert_redirect_back_with_errors(&["location"]);
    }
    assert_eq!(Venue::find_or_fail(loft.id).await?.location, Some(pinned));
    Ok(())
}

#[laravel::test]
async fn the_list_and_the_view_page_show_the_location_with_host_components(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let viewer = staff(Role::Viewer).await?;
    let pinned = Location {
        lat: 21.0245,
        lng: 105.8532,
    };
    let loft = create!(Venue::factory() { name: "The Forge Loft", location: pinned }).await?;
    let location = json!({ "lat": 21.0245, "lng": 105.8532 });

    let index = app
        .halogen()
        .tenant(&forge)
        .index::<VenueResource>()
        .acting_as_staff(&viewer)
        .await
        .assert_halogen();
    index
        .resource::<VenueResource>()
        .assert_table_column_exists(Venue::location)
        .equals("resource.table.clientSide", true)
        .equals("records.data.0.location", &location);
    let column = index.prop("resource.table.columns.4").expect("the location column");
    assert_eq!(
        (&column["component"], &column["custom"], &column["props"]),
        (&json!("LocationColumn"), &json!("column"), &json!({ "zoom": 15 }))
    );

    let show = app
        .halogen()
        .tenant(&forge)
        .show::<VenueResource>(loft.id)
        .acting_as_staff(&viewer)
        .await
        .assert_halogen();
    show.equals("record.location", &location);
    // The details are the community team's, so a viewer's map follows the photos.
    let entry = show.prop("resource.infolist.components.5").expect("the location entry");
    assert_eq!(
        (&entry["component"], &entry["custom"], &entry["props"]),
        (&json!("LocationEntry"), &json!("entry"), &json!({ "zoom": 16 }))
    );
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
                "details": { "Wi-Fi": "Forge-Guest", "Door code": "2468#" },
            }),
        ))
        .acting_as_staff(&moderator)
        .await
        .assert_redirect_contains("/edit");
    let loft = saved("The Forge Loft").await?;
    assert_eq!(loft.postal_code.as_deref(), Some("100000"));
    assert_eq!(loft.amenities.0, [Amenity::Wifi, Amenity::Projector]);
    assert_eq!(
        loft.details.0,
        BTreeMap::from([
            ("Door code".to_owned(), "2468#".to_owned()),
            ("Wi-Fi".to_owned(), "Forge-Guest".to_owned())
        ])
    );

    let edit = app.halogen().tenant(&forge).edit_url::<VenueResource>(loft.id);
    let invalid = [
        (json!({ "postal_code": "1000" }), "postal_code"),
        (json!({ "postal_code": "10000a" }), "postal_code"),
        (json!({ "postal_code": "1000000" }), "postal_code"),
        (json!({ "country_code": "US" }), "country_code"),
        (json!({ "country_code": "V1" }), "country_code"),
        (json!({ "website": "loft.theforge.example" }), "website"),
        (json!({ "amenities": ["sauna"] }), "amenities"),
        (json!({ "details": { "Floor": 2 } }), "details"),
        (json!({ "capacity": 0 }), "capacity"),
    ];
    for (fields, name) in invalid {
        app.halogen()
            .tenant(&forge)
            .update_raw::<VenueResource>(loft.id, venue_input("The Forge Loft", fields))
            .acting_as_staff(&moderator)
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
        .acting_as_staff(&moderator)
        .submitted_from(&edit)
        .await
        .assert_redirect_contains("/edit");
    assert_eq!(saved("The Forge Loft").await?.postal_code.as_deref(), Some("10110"));
    Ok(())
}

#[laravel::test]
async fn the_venue_form_suggests_the_cities_and_names_its_amenities_by_icon(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let create = app
        .halogen()
        .tenant(&forge)
        .create::<VenueResource>()
        .acting_as_staff(&moderator)
        .await
        .assert_halogen();

    let city = create.form_field("city");
    assert_eq!(city["datalist"][0], "Hà Nội");
    assert_eq!(
        (&city["autocapitalize"], &city["autocomplete"]),
        (&json!("words"), &json!("address-level2"))
    );
    assert_eq!(create.form_field("postal_code")["autocomplete"], "postal-code");
    assert_eq!(create.form_field("phone")["copyable"], true);
    let amenities = create.form_field("amenities");
    assert_eq!(
        (
            &amenities["tooltips"]["step_free_access"],
            &amenities["hiddenButtonLabels"]
        ),
        (&json!("Step-free access"), &json!(true))
    );

    // The suggestions only help: a city the list doesn't hold is saved as typed.
    app.halogen()
        .tenant(&forge)
        .store_raw::<VenueResource>(venue_input("Hue Hall", json!({ "city": "Huế" })))
        .acting_as_staff(&moderator)
        .await
        .assert_redirect_contains("/edit");
    assert_eq!(saved("Hue Hall").await?.city, "Huế");
    Ok(())
}

#[laravel::test]
async fn the_view_page_shows_the_logistics_and_the_meetups_held_there(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let loft = create!(Venue::factory() {
        name: "The Forge Loft",
        photos: Json(vec!["venues/hanoi-1.jpg".to_owned(), "venues/hanoi-2.jpg".to_owned()]),
        details: Json(BTreeMap::from([("Wi-Fi".to_owned(), "Forge-Guest".to_owned())])),
    })
    .await?;
    create!(Meetup::factory() { title: "Rust night", venue: &loft, paid: true, price: 150_000 }).await?;

    let show = app
        .halogen()
        .tenant(&forge)
        .show::<VenueResource>(loft.id)
        .acting_as_staff(&moderator)
        .await
        .assert_halogen();
    show.equals("resource.infolist.columns", json!({ "default": 1, "md": 2 }))
        .equals("record.details", json!({ "Wi-Fi": "Forge-Guest" }))
        .equals("record.meetups.0.values.title", "Rust night")
        .equals("record.meetups.0.values.price", 150_000)
        .has_count("record.photos", 2);
    let entries = show.prop("resource.infolist.components").expect("the entries").clone();
    assert_eq!(
        (&entries[0]["inlineLabel"], &entries[0]["icon"]),
        (&json!(true), &json!("map-pin"))
    );
    assert_eq!(entries[1]["alignment"], "end");
    // The address, the capacity, the city and the phone pair up in the two columns.
    for entry in &entries.as_array().expect("a list of entries")[..4] {
        assert_eq!(entry["columnSpan"], json!({ "default": 1 }));
    }
    assert_eq!(
        (&entries[4]["component"], &entries[4]["stacked"], &entries[4]["limit"]),
        (&json!("ImageEntry"), &json!(true), &json!(4))
    );
    assert_eq!(
        (&entries[5]["component"], &entries[5]["keyLabel"]),
        (&json!("KeyValueEntry"), &json!("Detail"))
    );
    let meetups = &entries[8];
    assert_eq!(
        (&meetups["component"], &meetups["grid"]),
        (&json!("RepeatableEntry"), &json!({ "default": 1, "md": 2 }))
    );
    assert_eq!(meetups["children"][3]["numeric"], json!({ "currency": "VND" }));
    assert_eq!(meetups["children"][2]["format"], "time");

    // The door code and the Wi-Fi stay with the community team: a board member reads the rest.
    app.halogen()
        .tenant(&forge)
        .show::<VenueResource>(loft.id)
        .acting_as_staff(&staff(Role::Viewer).await?)
        .await
        .assert_halogen()
        .missing("record.details")
        .equals("record.meetups.0.values.title", "Rust night");
    Ok(())
}

#[laravel::test]
async fn the_view_page_counts_the_meetups_booked_there_with_the_record(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let loft = create!(Venue::factory() { name: "The Forge Loft" }).await?;
    create!(Meetup::factory() { title: "Rust night", venue: &loft }).await?;
    create!(Meetup::factory() { title: "Go night", venue: &loft }).await?;
    // laravel-rust counts a relation of the records it finds in one query, grouped by the venue.
    let counted = Queries::matching(|sql| names(sql, "meetups") && sql.contains("count(") && sql.contains("group by"));

    app.halogen()
        .tenant(&forge)
        .show::<VenueResource>(loft.id)
        .acting_as_staff(&staff(Role::Moderator).await?)
        .await
        .assert_halogen()
        .equals("resource.infolist.components.7.name", "meetups_count")
        .equals("resource.infolist.components.7.label", "Meetups booked")
        .equals("record.meetups_count", 2);
    assert_eq!(
        counted.count(),
        1,
        "one query counts the venue's meetups with the record"
    );
    Ok(())
}

fn night(title: &str, starts_at: &str, ends_at: &str) -> ScheduleMeetupInput {
    ScheduleMeetupInput {
        title: title.into(),
        kind: MeetupKind::Workshop,
        starts_at: starts_at.parse().expect("a time"),
        ends_at: Some(ends_at.parse().expect("a time")),
    }
}

#[laravel::test]
async fn schedule_a_meetup_plans_a_night_at_the_venue_in_two_steps(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let loft = create!(Venue::factory() { name: "The Forge Loft", capacity: 60 }).await?;

    app.halogen()
        .tenant(&forge)
        .show::<VenueResource>(loft.id)
        .acting_as_staff(&moderator)
        .await
        .assert_halogen()
        .assert_header_action_visible::<ScheduleMeetup>()
        .assert_header_action_visible::<EditAction>()
        .equals("headerActions.0.schema.0.component", "Wizard")
        .equals("headerActions.0.schema.0.children.0.label", "Event")
        .equals("headerActions.0.schema.0.children.0.key", "event")
        .equals("headerActions.0.schema.0.children.1.label", "Time")
        .equals("headerActions.0.schema.0.children.1.key", "time");

    // The night ends after it starts.
    let refused = app
        .halogen()
        .tenant(&forge)
        .call_action::<VenueResource, ScheduleMeetup>(
            loft.id,
            night("Async Rust workshop", "2027-03-04T12:00:00Z", "2027-03-04T11:00:00Z"),
        )
        .acting_as_staff(&moderator)
        .header("accept", "application/json")
        .await;
    assert_eq!(error_names(&refused), ["ends_at"]);
    assert_eq!(Meetup::query().count().await?, 0);

    let scheduled = app
        .halogen()
        .tenant(&forge)
        .call_action::<VenueResource, ScheduleMeetup>(
            loft.id,
            night("Async Rust workshop", "2027-03-04T11:00:00Z", "2027-03-04T13:00:00Z"),
        )
        .acting_as_staff(&moderator)
        .await;
    let meetup = Meetup::first_where(Meetup::title.eq("Async Rust workshop"))
        .await?
        .expect("the meetup");
    scheduled.assert_redirect_to(app.halogen().tenant(&forge).edit_url::<MeetupResource>(meetup.id));
    assert_eq!(
        (meetup.venue_id, meetup.kind, meetup.capacity),
        (Some(loft.id), MeetupKind::Workshop, Some(60))
    );
    assert_eq!(meetup.starts_at, "2027-03-04T11:00:00Z".parse::<Timestamp>()?);
    app.halogen()
        .tenant(&forge)
        .edit::<MeetupResource>(meetup.id)
        .acting_as_staff(&moderator)
        .with_cookies_from(&scheduled)
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Meetup scheduled.");
    Ok(())
}

#[laravel::test]
async fn only_the_community_team_schedules_a_meetup(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let viewer = staff(Role::Viewer).await?;
    let loft = create!(Venue::factory() { name: "The Forge Loft" }).await?;
    app.halogen()
        .tenant(&forge)
        .show::<VenueResource>(loft.id)
        .acting_as_staff(&viewer)
        .await
        .assert_halogen()
        .assert_header_action_hidden::<ScheduleMeetup>();
    app.halogen()
        .tenant(&forge)
        .call_action::<VenueResource, ScheduleMeetup>(
            loft.id,
            night("Rust night", "2027-03-04T11:00:00Z", "2027-03-04T13:00:00Z"),
        )
        .acting_as_staff(&viewer)
        .await
        .assert_forbidden();
    assert_eq!(Meetup::query().count().await?, 0);
    Ok(())
}

/// The Inertia version of the panel's pages.
async fn version(app: &Application, user: &User) -> String {
    app.get("/admin/forge")
        .acting_as_staff(user)
        .await
        .assert_halogen()
        .page()
        .version
        .clone()
}

/// Reloads the venue's View page for the props named in `props` alone, as a widget's deferred load
/// does.
async fn reload_view(app: &Application, user: &User, venue: &Venue, props: &str) -> TestResponse {
    let forge = forge().await.expect("The Forge");
    let version = version(app, user).await;
    app.get(app.halogen::<User>().tenant(&forge).show_url::<VenueResource>(venue.id))
        .header("x-inertia", "true")
        .header("x-inertia-version", version)
        .header("x-inertia-partial-component", "Halogen/Resources/View")
        .header("x-inertia-partial-data", props)
        .acting_as_staff(user)
        .await
}

#[laravel::test]
async fn the_footer_widget_counts_the_meetups_held_and_the_seats_reserved(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let viewer = staff(Role::Viewer).await?;
    let loft = create!(Venue::factory() { name: "The Forge Loft" }).await?;
    let elsewhere = create!(Venue::factory() { name: "Han River Studio" }).await?;
    let past = || laravel::now().minus(1.week()).timestamp();
    create!(Meetup::factory() { venue: &loft, starts_at: past(), capacity: 80, reserved_seats: 10 }).await?;
    create!(Meetup::factory() { venue: &loft, starts_at: past(), capacity: 80, reserved_seats: 5 }).await?;
    create!(Meetup::factory() { venue: &loft, capacity: 80, reserved_seats: 20 }).await?;
    create!(Meetup::factory() { venue: &elsewhere, starts_at: past(), capacity: 40, reserved_seats: 8 }).await?;

    app.halogen()
        .tenant(&forge)
        .show::<VenueResource>(loft.id)
        .acting_as_staff(&viewer)
        .await
        .assert_halogen()
        .equals("footerWidgets.0.name", "venue-activity")
        .missing("widget:venue-activity");
    // The venue's activity is about the venue, under its View page alone.
    app.halogen()
        .tenant(&forge)
        .index::<VenueResource>()
        .acting_as_staff(&viewer)
        .await
        .assert_halogen()
        .equals("footerWidgets", json!([]));
    app.halogen()
        .tenant(&forge)
        .edit::<VenueResource>(loft.id)
        .acting_as_staff(&staff(Role::Moderator).await?)
        .await
        .assert_halogen()
        .equals("footerWidgets", json!([]));
    reload_view(&app, &viewer, &loft, "widget:venue-activity")
        .await
        .assert_halogen_partial_reload()
        .equals("widget:venue-activity.stats.0.label", "Meetups held")
        .equals("widget:venue-activity.stats.0.value", 2)
        .equals("widget:venue-activity.stats.1.label", "Seats reserved")
        .equals("widget:venue-activity.stats.1.value", 15);
    Ok(())
}

#[laravel::test]
async fn a_venue_that_has_held_no_meetup_offers_to_plan_one(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let viewer = staff(Role::Viewer).await?;
    let moderator = staff(Role::Moderator).await?;
    let studio = create!(Venue::factory() { name: "Han River Studio" }).await?;
    create!(Meetup::factory() { venue: &studio, capacity: 40, reserved_seats: 8 }).await?;

    reload_view(&app, &moderator, &studio, "widget:venue-activity")
        .await
        .assert_halogen_partial_reload()
        .equals("widget:venue-activity.stats", json!([]))
        .equals("widget:venue-activity.emptyState.heading", "No meetups held yet")
        .equals("widget:venue-activity.emptyState.icon", "calendar-days")
        .equals("widget:venue-activity.emptyState.action.label", "Plan a meetup")
        .equals(
            "widget:venue-activity.emptyState.action.url",
            url::to(&app.halogen::<User>().tenant(&forge).create_url::<MeetupResource>()),
        );
    // Only the community team plans meetups.
    reload_view(&app, &viewer, &studio, "widget:venue-activity")
        .await
        .assert_halogen_partial_reload()
        .equals("widget:venue-activity.emptyState.heading", "No meetups held yet")
        .missing("widget:venue-activity.emptyState.action");
    Ok(())
}

#[laravel::test]
async fn the_meetups_manager_comes_with_the_page_and_is_read_only_on_the_view_page(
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
        .acting_as_staff(&moderator)
        .await
        .assert_halogen();
    show.equals("relationManagers.0.name", "meetups")
        .has_count("relationManager:meetups.records.data", 1)
        .equals("relationManager:meetups.records.data.0.id", held.id)
        .equals("relationManager:meetups.resource.table.headerActions", json!([]))
        .equals("relationManager:meetups.resource.table.recordActions", json!([]));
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
        .acting_as_staff(&moderator)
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
        .acting_as_staff(&moderator)
        .await
        .assert_redirect();
    let booked = Meetup::first_where(Meetup::title.eq("Postgres night"))
        .await?
        .expect("booked");
    assert_eq!(booked.venue_id, Some(loft.id));
    assert_eq!(Meetup::find_or_fail(elsewhere.id).await?.venue_id, None);
    Ok(())
}

#[laravel::test]
async fn the_community_team_cancels_a_meetup_from_its_venue_in_a_slide_over(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let author = staff(Role::Author).await?;
    let loft = create!(Venue::factory() { name: "The Forge Loft" }).await?;
    let coming = create!(Meetup::factory() { title: "Rust night", venue: &loft }).await?;
    let held = create!(Meetup::factory() {
        title: "Last month's",
        venue: &loft,
        starts_at: laravel::now().minus(1.week()).timestamp(),
    })
    .await?;
    let meetups = app
        .halogen::<User>()
        .tenant(&forge)
        .relation_manager::<VenueResource, MeetupsRelationManager>(loft.id);

    // The row's Cancel meetup opens a slide-over, on the meetups that haven't started.
    let page = meetups.page().acting_as_staff(&moderator).await.assert_halogen();
    let cancel = page
        .prop(&format!("{}.resource.table.recordActions.1", meetups.prop()))
        .expect("the row's Cancel meetup");
    assert_eq!(
        (&cancel["name"], &cancel["label"], &cancel["slideOver"]),
        (&json!("cancel-meetup"), &json!("Cancel meetup"), &json!(true))
    );
    let states = page
        .prop(&format!("{}.recordActions", meetups.prop()))
        .expect("the rows' actions");
    assert!(states[coming.id.to_string()].get("cancel-meetup").is_some(), "{states}");
    assert!(states[held.id.to_string()].get("cancel-meetup").is_none(), "{states}");

    let reason = || CancelMeetupInput {
        reason: "The loft floods.".to_owned(),
    };
    meetups
        .call_action::<CancelMeetup>(coming.id, CancelMeetupInput { reason: String::new() })
        .acting_as_staff(&moderator)
        .await
        .assert_status(422);
    // Only the community team organises meetups, and it doesn't cancel one that has happened.
    meetups
        .call_action::<CancelMeetup>(coming.id, reason())
        .acting_as_staff(&author)
        .await
        .assert_status(403);
    meetups
        .call_action::<CancelMeetup>(held.id, reason())
        .acting_as_staff(&moderator)
        .await
        .assert_status(403);
    assert!(Meetup::find_or_fail(held.id).await?.cancelled_at.is_none());

    meetups
        .call_action::<CancelMeetup>(coming.id, reason())
        .acting_as_staff(&moderator)
        .from(&meetups.page_url())
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Meetup cancelled.");
    let cancelled = Meetup::find_or_fail(coming.id).await?;
    assert!(cancelled.cancelled_at.is_some());
    assert_eq!(cancelled.cancellation_reason.as_deref(), Some("The loft floods."));
    Ok(())
}
