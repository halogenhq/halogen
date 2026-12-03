//! A repeater in an action's modal: record, bulk and page actions validate each item with the item
//! form's rules, and keep only the values of its fields, whatever a direct request sends.

use app::admin::actions::{AddSpeakers, AddSpeakersInput, AddSpeakersToSelected, ProposeMeetup};
use app::admin::pages::ProfilePage;
use app::admin::resources::MeetupResource;
use app::models::{Meetup, Speaker, User};
use halogen::testing::prelude::*;
use laravel::db::Json;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::civil;

async fn meetup(title: &str) -> laravel::Result<Meetup> {
    Meetup::create().title(title).starts_at(civil::time(18, 0, 0, 0)).await
}

fn speaker(name: &str, minutes: i32, email: Option<&str>) -> Speaker {
    Speaker {
        name: name.into(),
        topic: "Rust".into(),
        minutes,
        email: email.map(Into::into),
        keynote: email.is_some(),
    }
}

/// Speakers whose second one has no name and talks too briefly.
fn invalid() -> AddSpeakersInput {
    AddSpeakersInput {
        speakers: Json(vec![speaker("Ann", 30, None), speaker("", 1, None)]),
    }
}

/// A speaker who sends an email and a keynote, which the modal's item form doesn't hold.
fn with_extra_fields() -> AddSpeakersInput {
    AddSpeakersInput {
        speakers: Json(vec![speaker("Ann", 30, Some("ann@example.test"))]),
    }
}

/// The names of the fields that a JSON response's errors name, in order.
#[track_caller]
fn error_names(response: &TestResponse) -> Vec<String> {
    response.assert_status(422);
    let errors = response.json()["errors"].clone();
    errors.as_object().expect("the errors").keys().cloned().collect()
}

const INVALID: [&str; 2] = ["speakers.1.name", "speakers.1.minutes"];

#[laravel::test]
async fn a_record_actions_items_are_validated_and_keep_only_their_fields(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let saved = meetup("RustConf").await?;
    let refused = app
        .halogen()
        .call_action::<MeetupResource, AddSpeakers>(saved.id, invalid())
        .acting_as(&admin)
        .header("accept", "application/json")
        .await;
    assert_eq!(error_names(&refused), INVALID);
    assert!(Meetup::find_or_fail(saved.id).await?.speakers.0.is_empty());

    app.halogen()
        .call_action::<MeetupResource, AddSpeakers>(saved.id, with_extra_fields())
        .acting_as(&admin)
        .await
        .assert_redirect();
    assert_eq!(
        Meetup::find_or_fail(saved.id).await?.speakers.0,
        [speaker("Ann", 30, None)]
    );
    Ok(())
}

#[laravel::test]
async fn a_bulk_actions_items_are_validated_and_keep_only_their_fields(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let (first, second) = (meetup("RustConf").await?, meetup("RustFest").await?);
    let refused = app
        .halogen()
        .call_bulk_action::<MeetupResource, AddSpeakersToSelected>([first.id, second.id], invalid())
        .acting_as(&admin)
        .header("accept", "application/json")
        .await;
    assert_eq!(error_names(&refused), INVALID);
    assert!(Meetup::find_or_fail(first.id).await?.speakers.0.is_empty());

    app.halogen()
        .call_bulk_action::<MeetupResource, AddSpeakersToSelected>([first.id, second.id], with_extra_fields())
        .acting_as(&admin)
        .await
        .assert_redirect();
    for key in [first.id, second.id] {
        assert_eq!(Meetup::find_or_fail(key).await?.speakers.0, [speaker("Ann", 30, None)]);
    }
    Ok(())
}

#[laravel::test]
async fn a_page_actions_items_are_validated_and_keep_only_their_fields(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let refused = app
        .halogen()
        .call_page_action::<ProfilePage, ProposeMeetup>(invalid())
        .acting_as(&admin)
        .header("accept", "application/json")
        .await;
    assert_eq!(error_names(&refused), INVALID);
    assert_eq!(Meetup::query().count().await?, 0);

    app.halogen()
        .call_page_action::<ProfilePage, ProposeMeetup>(with_extra_fields())
        .acting_as(&admin)
        .await
        .assert_redirect();
    let proposed = Meetup::query().first_or_fail().await?;
    assert_eq!(proposed.speakers.0, [speaker("Ann", 30, None)]);
    Ok(())
}
