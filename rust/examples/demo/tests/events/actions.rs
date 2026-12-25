//! The meetups' actions. `AddSpeakers` and `AddSpeakersToSelected`: a repeater in an action's
//! slide-over, whose items are validated with the item form's rules and keep only the values of its
//! fields, whatever a direct request sends, a touring speaker whose name fills their talk, and a tour
//! that goes on every selected meetup or on none, even where the resource's writes run without the
//! panel's transactions. "Duplicate as next month's meetup", which copies a meetup through its form, and
//! whose check creates no copy.

use app::admin::actions::{AddSpeakers, AddSpeakersInput, AddSpeakersToSelected};
use app::admin::resources::MeetupResource;
use app::models::{Meetup, MeetupPolicy, Role, Speaker, User};
use halogen::action::{ActionName, BulkActions, Fail, RecordOutcome, ReplicateAction, Skip};
use halogen::events::RecordCreated;
use halogen::form::{Form, TextInput};
use halogen::json::Map;
use halogen::macro_support::{ResourceCapabilities, RunInput};
use halogen::records::RunTarget;
use halogen::table::{Table, TextColumn};
use halogen::testing::assert_write_event;
use halogen::testing::prelude::*;
use halogen::{ActionDefinition, BulkAction, Notification, Status};
use laravel::auth::Access;
use laravel::db::Json;
use laravel::event;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::{Dates, Timestamp, ToSpan};
use serde_json::json;

use crate::meetup;
use crate::support::{error_names, forge, staff};

fn speaker(name: &str, minutes: i32, email: Option<&str>) -> Speaker {
    Speaker {
        name: name.into(),
        topic: "Rust".into(),
        minutes,
        email: email.map(Into::into),
        keynote: email.is_some(),
        github: None,
        headshot: None,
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
async fn a_record_actions_items_are_validated_and_keep_only_their_fields(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let saved = create!(Meetup::factory() {
        title: "Rust Hanoi",
        speakers: Json(vec![speaker("Minh", 20, None)]),
    })
    .await?;
    let refused = app
        .halogen()
        .tenant(&forge)
        .call_action::<MeetupResource, AddSpeakers>(saved.id, invalid())
        .acting_as_past_challenge(&moderator)
        .header("accept", "application/json")
        .await;
    assert_eq!(error_names(&refused), INVALID);
    assert_eq!(Meetup::find_or_fail(saved.id).await?.speakers.0.len(), 1);

    let added = app
        .halogen()
        .tenant(&forge)
        .call_action::<MeetupResource, AddSpeakers>(saved.id, with_extra_fields())
        .acting_as_past_challenge(&moderator)
        .await;
    added.assert_redirect();
    app.halogen()
        .tenant(&forge)
        .index::<MeetupResource>()
        .acting_as_past_challenge(&moderator)
        .with_cookies_from(&added)
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Speakers added");
    assert_eq!(
        Meetup::find_or_fail(saved.id).await?.speakers.0,
        [speaker("Minh", 20, None), speaker("Linh", 30, None)],
        "the speakers join the end of the lineup"
    );
    Ok(())
}

#[laravel::test]
async fn a_touring_speaker_joins_every_upcoming_meetup(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let (hanoi, saigon) = (meetup("Rust Hanoi").await?, meetup("Rust Saigon").await?);
    let past = create!(Meetup::factory() {
        title: "Rust Da Nang",
        starts_at: laravel::now().minus(1.week()).timestamp(),
    })
    .await?;
    // The list opens on its upcoming meetups, whose filter its "select all" sends.
    app.halogen()
        .tenant(&forge)
        .filter_named("upcoming", true)
        .call_bulk_action_on_matching::<MeetupResource, AddSpeakersToSelected>(adding(vec![speaker("Linh", 30, None)]))
        .acting_as_past_challenge(&moderator)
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
    let forge = forge().await?;
    let viewer = staff(Role::Viewer).await?;
    let saved = meetup("Rust Hanoi").await?;
    app.halogen()
        .tenant(&forge)
        .index::<MeetupResource>()
        .acting_as_past_challenge(&viewer)
        .await
        .assert_halogen()
        .assert_record_action_hidden::<AddSpeakers>(saved.id);
    // The row doesn't offer it, so a forced request is forbidden.
    app.halogen()
        .tenant(&forge)
        .call_action::<MeetupResource, AddSpeakers>(saved.id, with_extra_fields())
        .acting_as_past_challenge(&viewer)
        .await
        .assert_forbidden();

    // A selection skips the records that the action may not change, and says so.
    let index = app.halogen().tenant(&forge).index_url::<MeetupResource>();
    let skipped = app
        .halogen()
        .tenant(&forge)
        .call_bulk_action::<MeetupResource, AddSpeakersToSelected>([saved.id], with_extra_fields())
        .acting_as_past_challenge(&viewer)
        .from(&index)
        .await;
    skipped.assert_redirect_to(&index);
    app.halogen()
        .tenant(&forge)
        .index::<MeetupResource>()
        .acting_as_past_challenge(&viewer)
        .with_cookies_from(&skipped)
        .await
        .assert_halogen()
        .assert_notified(Status::Danger, "Not every meetup got the speakers");
    assert!(Meetup::find_or_fail(saved.id).await?.speakers.0.is_empty());
    Ok(())
}

#[laravel::test]
async fn a_tour_goes_on_every_selected_meetup_or_on_none(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let hanoi = meetup("Rust Hanoi").await?;
    let lineup: Vec<Speaker> = (1..=8).map(|n| speaker(&format!("Speaker {n}"), 20, None)).collect();
    let full = create!(Meetup::factory() { title: "Rust Saigon", speakers: Json(lineup.clone()) }).await?;
    let index = app.halogen().tenant(&forge).index_url::<MeetupResource>();

    // Saigon's lineup is full, so Hanoi, which ran first, rolls back too, and counts as not
    // attempted rather than failed.
    let refused = app
        .halogen()
        .tenant(&forge)
        .call_bulk_action::<MeetupResource, AddSpeakersToSelected>([hanoi.id, full.id], with_extra_fields())
        .acting_as_past_challenge(&moderator)
        .from(&index)
        .await;
    refused.assert_redirect_to(&index);
    app.halogen()
        .tenant(&forge)
        .index::<MeetupResource>()
        .acting_as_past_challenge(&moderator)
        .with_cookies_from(&refused)
        .await
        .assert_halogen()
        .assert_notification(
            Notification::new("Not every meetup got the speakers")
                .body("Rust Hanoi not attempted: Rust Saigon's lineup is full. Rust Saigon failed: Rust Saigon's lineup is full.")
                .status(Status::Danger),
        );
    assert!(Meetup::find_or_fail(hanoi.id).await?.speakers.0.is_empty());
    assert_eq!(Meetup::find_or_fail(full.id).await?.speakers.0, lineup);
    Ok(())
}

#[laravel::test]
async fn a_touring_speaker_brings_their_talk_into_the_modal(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    create!(Meetup::factory() {
        title: "Rust Hanoi",
        speakers: Json(vec![speaker("Ferris", 40, None)]),
    })
    .await?;
    let adding = |name: &str, topic: &str| {
        let guest = Speaker {
            topic: topic.into(),
            ..speaker("", 20, None)
        };
        app.halogen()
            .tenant(&forge)
            .bulk_action_form_state::<MeetupResource, AddSpeakersToSelected>(
                FormData::new().set(AddSpeakersInput::speakers, vec![speaker("Corro", 20, None), guest]),
            )
            .set_item(AddSpeakersInput::speakers, 1, Speaker::name, name)
            .acting_as_past_challenge(&moderator)
    };

    adding("Ferris", "")
        .await
        .assert_ok()
        .assert_exact_json(json!({ "state": { "speakers.1.topic": "Rust", "speakers.1.minutes": 40 } }));
    adding("Nobody", "").await.assert_ok().assert_exact_json(json!({}));
    // What the organiser wrote stays.
    adding("Ferris", "Unsafe Rust")
        .await
        .assert_ok()
        .assert_exact_json(json!({}));
    Ok(())
}

#[laravel::test]
async fn a_tour_rolls_back_without_the_panels_transactions(_app: Application) -> laravel::Result<()> {
    let moderator = staff(Role::Moderator).await?;
    let hanoi = meetup("Rust Hanoi").await?;
    let lineup: Vec<Speaker> = (1..=8).map(|n| speaker(&format!("Speaker {n}"), 20, None)).collect();
    let full = create!(Meetup::factory() { title: "Rust Saigon", speakers: Json(lineup.clone()) }).await?;

    let outcome = ToursWithoutTransactions::new()
        .actions()
        .run_bulk_action(
            &moderator,
            AddThenFailFull::NAME,
            &[hanoi.id.to_string(), full.id.to_string()],
            Default::default(),
            RunInput::default(),
        )
        .await?;
    assert_eq!((outcome.total(), outcome.succeeded(), outcome.failed()), (2, 0, 1));
    assert!(matches!(
        outcome.outcome(&hanoi.id.to_string()),
        Some(RecordOutcome::NotAttempted(_))
    ));
    assert!(Meetup::find_or_fail(hanoi.id).await?.speakers.0.is_empty());
    assert_eq!(Meetup::find_or_fail(full.id).await?.speakers.0, lineup);
    Ok(())
}

#[laravel::test]
async fn a_skip_after_a_write_rolls_back_its_meetup_without_the_panels_transactions(
    _app: Application,
) -> laravel::Result<()> {
    let moderator = staff(Role::Moderator).await?;
    let hanoi = meetup("Rust Hanoi").await?;
    let lineup: Vec<Speaker> = (1..=8).map(|n| speaker(&format!("Speaker {n}"), 20, None)).collect();
    let full = create!(Meetup::factory() { title: "Rust Saigon", speakers: Json(lineup.clone()) }).await?;

    let outcome = ToursWithoutTransactions::new()
        .actions()
        .run_bulk_action(
            &moderator,
            AddThenSkipFull::NAME,
            &[hanoi.id.to_string(), full.id.to_string()],
            Default::default(),
            RunInput::default(),
        )
        .await?;
    assert_eq!((outcome.total(), outcome.succeeded(), outcome.failed()), (2, 1, 0));
    assert_eq!(
        Meetup::find_or_fail(hanoi.id).await?.speakers.0,
        [speaker("Linh", 30, None)]
    );
    assert_eq!(Meetup::find_or_fail(full.id).await?.speakers.0, lineup);
    Ok(())
}

// A fixture of the meetups' writes without a transaction, and of a write before a skip or a failure:
// `handle` adds the speaker first, then skips or fails a meetup that it took past a full lineup,
// which must keep the lineup it had.

#[halogen::resource(
    model = Meetup,
    policy = MeetupPolicy,
    without_tenant_scope,
    user = User,
    slug = "tours-without-transactions",
    database_transactions = false
)]
impl halogen::ResourceHooks for ToursWithoutTransactions {
    fn form(form: Form<Meetup>) -> Form<Meetup> {
        form.components((TextInput::new(Meetup::title).required(),))
    }

    fn table(table: Table<Meetup>) -> Table<Meetup> {
        table.columns((TextColumn::new(Meetup::title),))
    }

    fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
        actions.add::<AddThenSkipFull>().add::<AddThenFailFull>()
    }
}

#[derive(halogen::Action)]
pub struct AddThenSkipFull;

impl BulkAction for AddThenSkipFull {
    type Model = Meetup;
    type User = User;
    type Input = ();

    fn definition(definition: ActionDefinition<Meetup>) -> ActionDefinition<Meetup> {
        definition.atomic()
    }

    async fn authorize(_user: &User, _meetup: &Meetup) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(meetup: &mut Meetup, _user: &User, _input: &()) -> laravel::Result<()> {
        let mut lineup = meetup.speakers.0.clone();
        lineup.push(speaker("Linh", 30, None));
        let full = lineup.len() > 8;
        meetup.update().speakers(Json(lineup)).await?;
        if full {
            return Err(Skip("lineup is full".into()).into());
        }
        Ok(())
    }
}

#[derive(halogen::Action)]
pub struct AddThenFailFull;

impl BulkAction for AddThenFailFull {
    type Model = Meetup;
    type User = User;
    type Input = ();

    fn definition(definition: ActionDefinition<Meetup>) -> ActionDefinition<Meetup> {
        definition.atomic()
    }

    async fn authorize(_user: &User, _meetup: &Meetup) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(meetup: &mut Meetup, _user: &User, _input: &()) -> laravel::Result<()> {
        let mut lineup = meetup.speakers.0.clone();
        lineup.push(speaker("Linh", 30, None));
        let full = lineup.len() > 8;
        meetup.update().speakers(Json(lineup)).await?;
        if full {
            return Err(Fail("lineup is full".into()).into());
        }
        Ok(())
    }
}

#[laravel::test]
async fn a_meetup_is_duplicated_as_next_months_through_its_form(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let viewer = staff(Role::Viewer).await?;
    let starts_at: Timestamp = "2027-03-04T11:00:00Z".parse()?;
    let march = create!(Meetup::factory() {
        title: "Rust Hanoi monthly",
        starts_at: starts_at,
        ends_at: Some(starts_at.plus(2.hours())),
        slides: Json(vec!["slides/march.pdf".to_owned()]),
        speakers: Json(vec![Speaker {
            headshot: Some("speakers/linh.png".to_owned()),
            ..speaker("Linh", 30, None)
        }]),
        description: Some(json!({ "type": "doc", "content": [
            { "type": "paragraph", "content": [{ "type": "text", "text": "Every month" }] },
            { "type": "image", "attrs": { "id": "meetups/poster.png", "src": "/storage/meetups/poster.png" } },
        ] })),
    })
    .await?;
    app.halogen()
        .tenant(&forge)
        .index::<MeetupResource>()
        .acting_as_past_challenge(&moderator)
        .await
        .assert_halogen()
        .assert_record_action_visible::<ReplicateAction>(march.id)
        .assert_action_has_label::<ReplicateAction>("Duplicate as next month's meetup");
    // A client's check of the copy, before it asks the moderator to confirm, creates none.
    app.halogen::<User>()
        .tenant(&forge)
        .scope(async || {
            let panel = halogen::panel::<User>().await?;
            let meetups = panel.records(&moderator, "meetups").await?;
            let target = RunTarget::Record {
                key: march.id.to_string(),
                version: None,
            };
            meetups.check_run(ReplicateAction::NAME, &target, Map::new()).await?;
            Ok(())
        })
        .await?;
    assert_eq!(Meetup::query().count().await?, 1);
    let events = event::fake();

    let copied = app
        .halogen()
        .tenant(&forge)
        .call_action::<MeetupResource, ReplicateAction>(march.id, ())
        .acting_as_past_challenge(&moderator)
        .await;
    let april = Meetup::first_where(Meetup::id.ne(march.id)).await?.expect("the copy");
    copied.assert_redirect_to(app.halogen().tenant(&forge).edit_url::<MeetupResource>(april.id));
    assert_eq!(april.title, "Rust Hanoi monthly");
    assert_eq!(april.starts_at, "2027-04-04T11:00:00Z".parse::<Timestamp>()?);
    assert_eq!(april.ends_at, Some("2027-04-04T13:00:00Z".parse()?));
    assert!(april.slides.0.is_empty(), "this month's slides stay this month's");
    assert_eq!(april.speakers.0, [speaker("Linh", 30, None)]);
    let description = april.description.expect("the copy's description");
    assert_eq!(
        description["content"].as_array().map(Vec::len),
        Some(1),
        "{description}"
    );
    let march = Meetup::find_or_fail(march.id).await?;
    assert_eq!(march.slides.0, ["slides/march.pdf"]);
    assert_eq!(march.speakers.0[0].headshot.as_deref(), Some("speakers/linh.png"));
    assert_write_event::<RecordCreated>(&events, |event| {
        event.resource == "meetups" && event.key == json!(april.id) && event.actor == json!(moderator.id)
    });

    // The policy's `create` decides: a viewer, who creates no meetup, isn't offered a copy.
    app.halogen()
        .tenant(&forge)
        .index::<MeetupResource>()
        .acting_as_past_challenge(&viewer)
        .await
        .assert_halogen()
        .assert_record_action_hidden::<ReplicateAction>(march.id);
    app.halogen()
        .tenant(&forge)
        .call_action::<MeetupResource, ReplicateAction>(march.id, ())
        .acting_as_past_challenge(&viewer)
        .await
        .assert_forbidden();
    assert_eq!(Meetup::query().count().await?, 2);
    Ok(())
}
