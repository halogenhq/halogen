//! Server-side reactivity: choosing a meetup's venue fills its capacity from the room's, through the
//! venue select's `after_state_updated`, which writes nothing and is authorized as the save is.

use app::admin::resources::MeetupResource;
use app::models::{Meetup, Role, Venue};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

use super::meetup;
use crate::support::ActingAsStaff;
use crate::support::{Queries, forge, staff};

/// A venue whose room holds `capacity` people.
async fn venue(capacity: i32) -> laravel::Result<Venue> {
    create!(Venue::factory() { capacity: capacity }).await
}

#[laravel::test]
async fn choosing_a_venue_fills_the_capacity_without_writing(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let organiser = staff(Role::Moderator).await?;
    let hall = venue(120).await?;
    let writes = Queries::matching(|sql| ["insert", "update", "delete"].iter().any(|verb| sql.starts_with(verb)));
    app.halogen()
        .tenant(&forge)
        .form_state::<MeetupResource>(
            FormData::new()
                .set(Meetup::title, "Rust Hanoi")
                .set(Meetup::capacity, 30),
        )
        .set(Meetup::venue_id, hall.id)
        .acting_as_staff(&organiser)
        .await
        .assert_set(Meetup::capacity, 120)
        .assert_not_set(Meetup::title);
    assert_eq!(writes.count(), 0, "a live update writes nothing");
    assert_eq!(Meetup::query().count().await?, 0);
    Ok(())
}

#[laravel::test]
async fn clearing_the_venue_keeps_the_capacity(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let organiser = staff(Role::Moderator).await?;
    app.halogen()
        .tenant(&forge)
        .form_state::<MeetupResource>(FormData::new().set(Meetup::capacity, 30))
        .set(Meetup::venue_id, None::<i64>)
        .acting_as_staff(&organiser)
        .await
        .assert_not_set(Meetup::capacity);
    Ok(())
}

#[laravel::test]
async fn the_edit_page_fills_the_capacity_of_its_record(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let organiser = staff(Role::Moderator).await?;
    let talk = meetup("Async Rust").await?;
    let hall = venue(80).await?;
    app.halogen()
        .tenant(&forge)
        .form_state::<MeetupResource>(FormData::new())
        .record(talk.id)
        .set(Meetup::venue_id, hall.id)
        .acting_as_staff(&organiser)
        .await
        .assert_set(Meetup::capacity, 80);
    let talk = Meetup::find(talk.id).await?.expect("the meetup");
    assert_eq!((talk.venue_id, talk.capacity), (None, None), "the record is unchanged");
    Ok(())
}

#[laravel::test]
async fn a_user_who_may_not_save_the_form_gets_no_update(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let author = staff(Role::Author).await?;
    let talk = meetup("Async Rust").await?;
    let hall = venue(80).await?;
    let change = || {
        app.halogen()
            .tenant(&forge)
            .form_state::<MeetupResource>(FormData::new())
            .set(Meetup::venue_id, hall.id)
            .acting_as_staff(&author)
    };
    change().await.assert_forbidden();
    change().record(talk.id).await.assert_forbidden();
    let organiser = staff(Role::Moderator).await?;
    app.halogen()
        .tenant(&forge)
        .form_state::<MeetupResource>(FormData::new())
        .record(talk.id + 1_000)
        .set(Meetup::venue_id, hall.id)
        .acting_as_staff(&organiser)
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn only_a_live_field_runs_a_hook(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let organiser = staff(Role::Moderator).await?;
    app.halogen()
        .tenant(&forge)
        .form_state::<MeetupResource>(FormData::new())
        .set(Meetup::title, "Rust Hanoi")
        .acting_as_staff(&organiser)
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn the_venue_select_is_live(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let organiser = staff(Role::Moderator).await?;
    let page = app
        .halogen()
        .tenant(&forge)
        .create::<MeetupResource>()
        .acting_as_staff(&organiser)
        .await
        .assert_halogen();
    assert_eq!(page.form_field("venue_id")["live"], serde_json::json!({}));
    assert!(page.form_field("capacity").get("live").is_none());
    Ok(())
}

#[laravel::test]
async fn live_changes_share_the_live_validation_throttle(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    // The limit refills one request a second, so a slow run would earn the 61st back.
    app.freeze_time();
    let organiser = staff(Role::Moderator).await?;
    let hall = venue(80).await?;
    let change = || {
        app.halogen()
            .tenant(&forge)
            .form_state::<MeetupResource>(FormData::new())
            .set(Meetup::venue_id, hall.id)
            .acting_as_staff(&organiser)
    };
    for _ in 0..59 {
        change().await.assert_ok();
    }
    app.halogen()
        .tenant(&forge)
        .store::<MeetupResource>(FormData::new())
        .acting_as_staff(&organiser)
        .header("accept", "application/json")
        .header("precognition", "true")
        .header("precognition-validate-only", "title")
        .await
        .assert_status(422);
    change().await.assert_status(429).assert_header_present("retry-after");
    Ok(())
}
