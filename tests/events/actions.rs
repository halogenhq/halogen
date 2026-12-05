//! `AddSpeakers` and `AddSpeakersToSelected`: a repeater in an action's slide-over, whose items are
//! validated with the item form's rules and keep only the values of its fields, whatever a direct
//! request sends.

use app::admin::actions::{AddSpeakers, AddSpeakersInput, AddSpeakersToSelected};
use app::admin::resources::MeetupResource;
use app::models::{Meetup, Role, Speaker};
use halogen::Status;
use halogen::testing::prelude::*;
use laravel::db::Json;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::{Dates, ToSpan};
use serde_json::json;

use crate::support::staff;
use crate::{error_names, meetup};

fn speaker(name: &str, minutes: i32, email: Option<&str>) -> Speaker {
    Speaker {
        name: name.into(),
        topic: "Rust".into(),
        minutes,
        email: email.map(Into::into),
        keynote: email.is_some(),
        github: None,
    }
}

fn adding(speakers: Vec<Speaker>) -> AddSpeakersInput {
    AddSpeakersInput {
        speakers: Json(speakers),
    }
}

/// Speakers whose second one has no name and talks too briefly.
fn invalid() -> AddSpeakersInput {
    adding(vec![speaker("Linh", 30, None), speaker("", 1, None)])
}

/// A speaker who sends an email and a keynote, which the modal's item form doesn't hold.
fn with_extra_fields() -> AddSpeakersInput {
    adding(vec![speaker("Linh", 30, Some("linh@example.com"))])
}

const INVALID: [&str; 2] = ["speakers.1.name", "speakers.1.minutes"];

#[laravel::test]
async fn the_actions_open_a_slide_over_with_at_least_one_speaker(app: Application) -> laravel::Result<()> {
    let moderator = staff(Role::Moderator).await?;
    let saved = meetup("Rust Hanoi").await?;
    let index = app
        .halogen()
        .index::<MeetupResource>()
        .acting_as(&moderator)
        .await
        .assert_halogen();
    index.assert_record_action_visible::<AddSpeakers>(saved.id);
    for actions in ["recordActions", "toolbarActions"] {
        let action = &index
            .prop(&format!("resource.table.{actions}.0"))
            .expect("the action")
            .clone();
        assert_eq!(
            (&action["label"], &action["slideOver"]),
            (&json!("Add speakers"), &json!(true))
        );
        let speakers = &action["schema"][0];
        assert_eq!(
            (
                &speakers["minItems"],
                &speakers["reorderable"],
                &speakers["addActionLabel"]
            ),
            (&json!(1), &json!(false), &json!("Add speaker"))
        );
    }

    // At least one speaker, appended at the end of the lineup.
    app.halogen()
        .call_action::<MeetupResource, AddSpeakers>(saved.id, adding(vec![]))
        .acting_as(&moderator)
        .header("accept", "application/json")
        .await
        .assert_unprocessable()
        .assert_invalid(&["speakers"]);
    Ok(())
}

#[laravel::test]
async fn a_record_actions_items_are_validated_and_keep_only_their_fields(app: Application) -> laravel::Result<()> {
    let moderator = staff(Role::Moderator).await?;
    let saved = create!(Meetup::factory() {
        title: "Rust Hanoi",
        speakers: Json(vec![speaker("Minh", 20, None)]),
    })
    .await?;
    let refused = app
        .halogen()
        .call_action::<MeetupResource, AddSpeakers>(saved.id, invalid())
        .acting_as(&moderator)
        .header("accept", "application/json")
        .await;
    assert_eq!(error_names(&refused), INVALID);
    assert_eq!(Meetup::find_or_fail(saved.id).await?.speakers.0.len(), 1);

    let added = app
        .halogen()
        .call_action::<MeetupResource, AddSpeakers>(saved.id, with_extra_fields())
        .acting_as(&moderator)
        .await;
    added.assert_redirect();
    app.halogen()
        .index::<MeetupResource>()
        .acting_as(&moderator)
        .with_cookies_from(&added)
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Speakers added.");
    assert_eq!(
        Meetup::find_or_fail(saved.id).await?.speakers.0,
        [speaker("Minh", 20, None), speaker("Linh", 30, None)],
        "the speakers join the end of the lineup"
    );
    Ok(())
}

#[laravel::test]
async fn a_bulk_actions_items_are_validated_and_keep_only_their_fields(app: Application) -> laravel::Result<()> {
    let moderator = staff(Role::Moderator).await?;
    let (hanoi, saigon) = (meetup("Rust Hanoi").await?, meetup("Rust Saigon").await?);
    let refused = app
        .halogen()
        .call_bulk_action::<MeetupResource, AddSpeakersToSelected>([hanoi.id, saigon.id], invalid())
        .acting_as(&moderator)
        .header("accept", "application/json")
        .await;
    assert_eq!(error_names(&refused), INVALID);
    assert!(Meetup::find_or_fail(hanoi.id).await?.speakers.0.is_empty());

    app.halogen()
        .call_bulk_action::<MeetupResource, AddSpeakersToSelected>([hanoi.id, saigon.id], with_extra_fields())
        .acting_as(&moderator)
        .await
        .assert_redirect();
    for key in [hanoi.id, saigon.id] {
        assert_eq!(Meetup::find_or_fail(key).await?.speakers.0, [speaker("Linh", 30, None)]);
    }
    Ok(())
}

#[laravel::test]
async fn a_touring_speaker_joins_every_upcoming_meetup(app: Application) -> laravel::Result<()> {
    let moderator = staff(Role::Moderator).await?;
    let (hanoi, saigon) = (meetup("Rust Hanoi").await?, meetup("Rust Saigon").await?);
    let past = create!(Meetup::factory() {
        title: "Rust Da Nang",
        starts_at: laravel::now().minus(1.week()).timestamp(),
    })
    .await?;
    // The list opens on its upcoming meetups, whose filter its "select all" sends.
    app.halogen()
        .filter_named("upcoming", true)
        .call_bulk_action_on_matching::<MeetupResource, AddSpeakersToSelected>(adding(vec![speaker("Linh", 30, None)]))
        .acting_as(&moderator)
        .await
        .assert_redirect();
    for key in [hanoi.id, saigon.id] {
        assert_eq!(Meetup::find_or_fail(key).await?.speakers.0, [speaker("Linh", 30, None)]);
    }
    assert!(
        Meetup::find_or_fail(past.id).await?.speakers.0.is_empty(),
        "the past meetup isn't among the matching records"
    );
    Ok(())
}

#[laravel::test]
async fn only_the_community_team_adds_speakers(app: Application) -> laravel::Result<()> {
    let viewer = staff(Role::Viewer).await?;
    let saved = meetup("Rust Hanoi").await?;
    app.halogen()
        .index::<MeetupResource>()
        .acting_as(&viewer)
        .await
        .assert_halogen()
        .assert_record_action_hidden::<AddSpeakers>(saved.id);
    // The row doesn't offer it, so a forced request is forbidden.
    app.halogen()
        .call_action::<MeetupResource, AddSpeakers>(saved.id, with_extra_fields())
        .acting_as(&viewer)
        .await
        .assert_forbidden();

    // A selection skips the records that the action may not change, and says so.
    let index = app.halogen().index_url::<MeetupResource>();
    let skipped = app
        .halogen()
        .call_bulk_action::<MeetupResource, AddSpeakersToSelected>([saved.id], with_extra_fields())
        .acting_as(&viewer)
        .from(&index)
        .await;
    skipped.assert_redirect_to(&index);
    app.halogen()
        .index::<MeetupResource>()
        .acting_as(&viewer)
        .with_cookies_from(&skipped)
        .await
        .assert_halogen()
        .assert_notified(Status::Danger, "Add speakers: done for 0, skipped 1.");
    assert!(Meetup::find_or_fail(saved.id).await?.speakers.0.is_empty());
    Ok(())
}
