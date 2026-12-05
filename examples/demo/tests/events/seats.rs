//! The meetup's seats: the callout that warns the organiser once the sponsors' reserved seats take
//! the whole capacity, a condition that compares two fields in the browser.

use app::admin::resources::MeetupResource;
use app::models::Role;
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;
use serde_json::json;

use crate::support::staff;

#[laravel::test]
async fn a_callout_warns_once_the_reserved_seats_reach_the_capacity(app: Application) -> laravel::Result<()> {
    let organiser = staff(Role::Moderator).await?;
    let create = app
        .halogen()
        .create::<MeetupResource>()
        .acting_as(&organiser)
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
