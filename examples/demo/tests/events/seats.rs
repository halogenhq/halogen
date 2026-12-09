//! The meetup's seats: the sponsors' count that a capacity asks for, the callout that warns the
//! organiser once the sponsors' reserved seats take the whole capacity, a condition that compares two
//! fields in the browser, and the list's capacity, colored as the sponsors take the seats.

use app::admin::resources::MeetupResource;
use app::models::{Meetup, Role};
use halogen::table::SortDirection;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::{Dates, ToSpan};
use serde_json::json;

use crate::input;
use crate::support::staff;
use crate::support::{ActingAsStaff, forge};

#[laravel::test]
async fn a_capacity_asks_how_many_of_its_seats_the_sponsors_hold(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let organiser = staff(Role::Moderator).await?;
    let create = app
        .halogen()
        .tenant(&forge)
        .create::<MeetupResource>()
        .acting_as_staff(&organiser)
        .await
        .assert_halogen();
    assert_eq!(create.form_field("reserved_seats")["required"], json!(true));
    app.halogen()
        .tenant(&forge)
        .store_raw::<MeetupResource>(input("Rust Hanoi", json!({ "capacity": 40, "reserved_seats": null })))
        .acting_as_staff(&organiser)
        .await
        .assert_unprocessable()
        .assert_invalid(&["reserved_seats"]);
    Ok(())
}

#[laravel::test]
async fn a_callout_warns_once_the_reserved_seats_reach_the_capacity(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let organiser = staff(Role::Moderator).await?;
    let create = app
        .halogen()
        .tenant(&forge)
        .create::<MeetupResource>()
        .acting_as_staff(&organiser)
        .await
        .assert_halogen();
    let components = create.prop("resource.form.components").expect("the form's components");
    let callout = components
        .as_array()
        .unwrap()
        .iter()
        .find(|component| component["heading"] == "Sponsors hold every seat")
        .expect("the seats' callout");
    assert_eq!(
        (&callout["component"], &callout["status"]),
        (&json!("Callout"), &json!("warning"))
    );
    assert_eq!(
        callout["visibleWhen"],
        json!({ "op": "gte", "field": "reserved_seats", "than": { "field": "capacity" } })
    );
    Ok(())
}

#[laravel::test]
async fn the_list_colors_a_meetups_capacity_as_the_sponsors_take_its_seats(app: Application) -> laravel::Result<()> {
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
        .acting_as_staff(&viewer)
        .await
        .assert_halogen()
        .equals(
            "records.data.0.$cells.capacity",
            json!({ "color": "danger", "description": "20 for sponsors" }),
        )
        .equals(
            "records.data.1.$cells.capacity",
            json!({ "color": "warning", "description": "10 for sponsors" }),
        )
        .missing("records.data.2.$cells.capacity")
        .missing("records.data.3.$cells.capacity");
    Ok(())
}
