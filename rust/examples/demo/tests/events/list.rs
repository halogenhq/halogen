//! The meetups list: organisers plan ahead, so it shows the upcoming meetups first, by their next
//! occurrence, tells which have no programme yet, and colors a capacity as the sponsors take its
//! seats.

use app::admin::resources::MeetupResource;
use app::models::{Meetup, Role, Venue};
use halogen::table::SortDirection;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::{Dates, ToSpan, civil};
use serde_json::json;

use crate::support::{forge, staff};

#[laravel::test]
async fn organisers_find_the_meetups_in_a_city_by_their_venue(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let viewer = staff(Role::Viewer).await?;
    let loft = create!(Venue::factory() { name: "The Forge Loft", city: "Hanoi" }).await?;
    let hub = create!(Venue::factory() { name: "Beach Hub", city: "Da Nang" }).await?;
    let hanoi = create!(Meetup::factory() {
        title: "Rust night",
        starts_at: laravel::now().plus(1.week()).timestamp(),
        venue: &loft,
    })
    .await?;
    let danang = create!(Meetup::factory() {
        title: "Go night",
        starts_at: laravel::now().plus(2.weeks()).timestamp(),
        venue: &hub,
    })
    .await?;

    // The list shows the venue's name alone, and the search looks in its city too.
    app.halogen()
        .tenant(&forge)
        .search("nang")
        .index::<MeetupResource>()
        .acting_as_past_challenge(&viewer)
        .await
        .assert_halogen()
        .assert_can_see_table_records([danang.id])
        .assert_can_not_see_table_records([hanoi.id])
        .missing("records.data.0.venue__city");
    Ok(())
}

#[laravel::test]
async fn the_list_shows_upcoming_meetups_by_start(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let viewer = staff(Role::Viewer).await?;
    let loft = create!(Venue::factory() { name: "The Forge Loft" }).await?;
    let later = create!(Meetup::factory() {
        title: "Later",
        starts_at: laravel::now().plus(3.weeks()).timestamp(),
        venue: &loft,
        price: 150_000,
    })
    .await?;
    let sooner =
        create!(Meetup::factory() { title: "Sooner", starts_at: laravel::now().plus(1.day()).timestamp() }).await?;
    let past =
        create!(Meetup::factory() { title: "Past", starts_at: laravel::now().minus(1.week()).timestamp() }).await?;
    sooner
        .agenda_items()
        .create()
        .title("Doors open")
        .starts_at(civil::time(18, 30, 0, 0))
        .await?;

    let index = app
        .halogen()
        .tenant(&forge)
        .index::<MeetupResource>()
        .acting_as_past_challenge(&viewer)
        .await
        .assert_halogen();
    index
        .assert_table_filter_exists("upcoming")
        .assert_can_see_table_records([sooner.id, later.id])
        .assert_can_not_see_table_records([past.id])
        .equals(
            "query.sort",
            json!([{ "name": "next_occurrence", "descending": false }]),
        )
        .equals("records.data.0.title", "Sooner")
        .equals("records.data.0.agenda_items_exists", true)
        .equals("records.data.1.agenda_items_exists", false)
        .equals("records.data.1.venue__name", "The Forge Loft")
        .equals("records.data.1.price", 150_000);
    let filter = index.prop("resource.table.filters.0").expect("the filter");
    assert_eq!((&filter["toggle"], &filter["default"]), (&json!(true), &json!("1")));
    // The Agenda column shows whether a meetup has a programme as a check or a cross.
    let agenda = index
        .prop("resource.table.columns")
        .and_then(|columns| columns.as_array())
        .and_then(|columns| columns.iter().find(|column| column["name"] == "agenda_items_exists"))
        .expect("the Agenda column");
    assert_eq!(
        (&agenda["component"], &agenda["label"], &agenda["boolean"]),
        (&json!("IconColumn"), &json!("Agenda"), &json!(true))
    );
    // The Where column names its camera or its pin on hover, and to a screen reader.
    let place = index
        .prop("resource.table.columns")
        .and_then(|columns| columns.as_array())
        .and_then(|columns| columns.iter().find(|column| column["name"] == "online"))
        .expect("the Where column");
    assert_eq!(
        (&place["labels"], &place["iconOnly"]),
        (
            &json!([{ "value": true, "label": "Streamed" }, { "value": false, "label": "In the room only" }]),
            &json!(true)
        )
    );

    // Turning the filter off lists the past meetups too, after the upcoming ones.
    app.halogen()
        .tenant(&forge)
        .filter_named("upcoming", false)
        .index::<MeetupResource>()
        .acting_as_past_challenge(&viewer)
        .await
        .assert_halogen()
        .assert_count_table_records(3)
        .equals("records.data.0.title", "Sooner")
        .equals("records.data.1.title", "Later")
        .equals("records.data.2.title", "Past");
    Ok(())
}

#[laravel::test]
async fn a_streamed_meetups_where_cell_opens_its_stream_and_its_footer_counts_them(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let viewer = staff(Role::Viewer).await?;
    create!(Meetup::factory() {
        title: "Rust night",
        starts_at: laravel::now().plus(1.week()).timestamp(),
        online: true,
        stream_url: Some("https://stream.example/rust-night".to_owned()),
    })
    .await?;
    create!(Meetup::factory() {
        title: "Go night",
        starts_at: laravel::now().plus(2.weeks()).timestamp(),
        online: false,
        stream_url: Some("https://stream.example/go-night".to_owned()),
    })
    .await?;

    // The camera links to the stream, in a new tab; a meetup in the room only keeps its row's link.
    let index = app
        .halogen()
        .tenant(&forge)
        .index::<MeetupResource>()
        .acting_as_past_challenge(&viewer)
        .await
        .assert_halogen();
    index
        .equals("records.data.0.title", "Rust night")
        .equals("records.data.0.$cells.online.url", "https://stream.example/rust-night")
        .equals("records.data.1.title", "Go night")
        .missing("records.data.1.$cells.online");
    let place = index
        .prop("resource.table.columns")
        .and_then(|columns| columns.as_array())
        .and_then(|columns| columns.iter().find(|column| column["name"] == "online"))
        .expect("the Where column");
    assert_eq!(place["openUrlInNewTab"], json!(true));
    // The column's footer counts the meetups that stream and those in the room alone.
    assert_eq!(place["summarizers"], json!([{ "kind": "count", "icons": true }]));
    index.reload_only(&["allSummaries"]).await.equals(
        "allSummaries.online",
        json!({ "count": 2, "icons": [{ "value": true, "count": 1 }, { "value": false, "count": 1 }] }),
    );
    Ok(())
}

#[laravel::test]
async fn the_list_fills_a_bar_as_the_sponsors_take_a_meetups_seats(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let viewer = staff(Role::Viewer).await?;
    let soon = laravel::now().plus(1.day()).timestamp();
    for (title, capacity, reserved_seats) in [
        ("Full", Some(20), 20),
        ("Half", Some(20), 10),
        ("Open", Some(20), 0),
        ("Unlimited", None, 0),
    ] {
        create!(Meetup::factory() { title: title, starts_at: soon, capacity: capacity, reserved_seats: reserved_seats })
            .await?;
    }

    app.halogen()
        .tenant(&forge)
        .sort(Meetup::title, SortDirection::Asc)
        .index::<MeetupResource>()
        .acting_as_past_challenge(&viewer)
        .await
        .assert_halogen()
        .equals("records.data.0.reserved_seats", 20)
        .equals("records.data.0.$maxValues", json!({ "reserved_seats": 20 }))
        .missing("records.data.0.$cells.reserved_seats")
        .equals("records.data.1.reserved_seats", 10)
        .equals("records.data.2.$maxValues", json!({ "reserved_seats": 20 }))
        // A meetup without a limit fills nothing, and says so.
        .missing("records.data.3.$maxValues")
        .equals(
            "records.data.3.$cells.reserved_seats",
            json!({ "description": "Unlimited" }),
        );
    Ok(())
}
