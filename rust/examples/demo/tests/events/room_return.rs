//! "Hand back the room" on a meetup's page, with the Signature plugin (`halogen-signature`): the venue's caretaker signs
//! on the organiser's tablet, once. The shared HTTP case covers what the page shows and who clears the signature, and
//! the crate's own tests the rest of it.

use app::admin::actions::{HandBackRoom, HandBackRoomInput};
use app::admin::resources::MeetupResource;
use app::admin::room_return::{STATEMENT, room_return};
use app::models::{Meetup, Role, User, Venue};
use halogen::action::{DeleteAction, ReplicateAction};
use halogen::testing::prelude::*;
use halogen_permissions::spatie_permission::{Identifier, Registrar, TeamRole};
use halogen_signature::{SignatureValue, SigningMethod};
use laravel::http::client::Attachment;
use laravel::model::create;
use laravel::storage;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::{Timestamp, ToSpan, Unit};
use serde_json::Value;

use crate::support::{forge, staff};

/// A meetup at a venue that began `hours` ago, on the quarter hour that venues book by.
async fn held(hours: i64) -> laravel::Result<Meetup> {
    let venue = Venue::factory().create().await?;
    let starts_at = laravel::now()
        .minus(hours.hours())
        .timestamp()
        .round((Unit::Minute, 15))?;
    create!(Meetup::factory() {
        title: "Rust night",
        venue_id: venue.id,
        starts_at: starts_at,
        ends_at: starts_at + 2.hours(),
    })
    .await
}

/// Passes the tablet to the caretaker, who signs, and runs the action as `user`.
async fn hand_back(app: &Application, user: &User, meetup: &Meetup) -> laravel::Result<TestResponse> {
    let forge = forge().await?;
    let picture = Attachment::fake_image("signature.png", 40, 20);
    let uploaded = app
        .halogen()
        .tenant(&forge)
        .action_upload::<MeetupResource, HandBackRoom>(meetup.id, HandBackRoomInput::room_return, picture)
        .acting_as_past_challenge(user)
        .await;
    let room_return = SignatureValue {
        signer: "Quang Dinh".to_owned(),
        method: Some(SigningMethod::Drawn),
        upload: Some(uploaded.assert_upload_token()),
        ..SignatureValue::default()
    };
    Ok(app
        .halogen()
        .tenant(&forge)
        .call_action::<MeetupResource, HandBackRoom>(meetup.id, HandBackRoomInput { room_return })
        .acting_as_past_challenge(user)
        .with_cookies_from(&uploaded)
        .await)
}

#[laravel::test]
async fn the_caretaker_signs_that_the_room_is_back(app: Application) -> laravel::Result<()> {
    let _local = storage::fake("local")?;
    let moderator = staff(Role::Moderator).await?;
    let meetup = held(4).await?;
    hand_back(&app, &moderator, &meetup).await?.assert_redirect();

    let signed = room_return().find(&meetup).await?.expect("the caretaker's signature");
    assert_eq!(signed.signer, "Quang Dinh");
    assert_eq!(signed.statement.as_deref(), Some(STATEMENT));
    assert_eq!(signed.collected_by, Some(moderator.id.to_string()));
    assert!(signed.picture().await?.starts_with(b"\x89PNG"));
    Ok(())
}

#[laravel::test]
async fn a_room_goes_back_once_a_meetup_took_place_in_it(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let mut cancelled = held(4).await?;
    cancelled.update().cancelled_at(Some(Timestamp::now())).await?;
    let online = create!(Meetup::factory() {
        title: "Rust online",
        online: true,
        starts_at: laravel::now().minus(4.hours()).timestamp(),
    })
    .await?;
    let show = async |meetup: &Meetup| {
        app.halogen()
            .tenant(&forge)
            .show::<MeetupResource>(meetup.id)
            .acting_as_past_challenge(&moderator)
            .await
            .assert_halogen()
    };
    show(&held(4).await?)
        .await
        .assert_header_action_visible::<HandBackRoom>();
    for meetup in [held(-4).await?, cancelled, online] {
        show(&meetup).await.assert_header_action_hidden::<HandBackRoom>();
    }
    Ok(())
}

/// Next month's meetup takes another evening's signature, and a deleted one takes its own along.
#[laravel::test]
async fn a_signature_belongs_to_one_evening(app: Application) -> laravel::Result<()> {
    let _local = storage::fake("local")?;
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let meetup = held(4).await?;
    hand_back(&app, &moderator, &meetup).await?.assert_redirect();
    let signed = room_return().find(&meetup).await?.expect("the caretaker's signature");

    app.halogen()
        .tenant(&forge)
        .call_action::<MeetupResource, ReplicateAction>(meetup.id, ())
        .acting_as_past_challenge(&moderator)
        .await
        .assert_redirect();
    let copy = Meetup::query().order_by(Meetup::id.desc()).first_or_fail().await?;
    assert_ne!(copy.id, meetup.id);
    assert!(!room_return().is_signed(&copy).await?);

    app.halogen()
        .tenant(&forge)
        .call_action::<MeetupResource, DeleteAction>(meetup.id, ())
        .acting_as_past_challenge(&moderator)
        .await
        .assert_redirect();
    assert!(!room_return().is_signed(&meetup).await?);
    assert!(signed.picture().await.is_err(), "the picture goes with its signature");
    Ok(())
}

/// A persona's role only narrows what the policy allows, so the editors clear a signature until the editor-in-chief
/// takes that from them.
#[laravel::test]
async fn a_role_without_the_ability_clears_no_signature(app: Application) -> laravel::Result<()> {
    let _local = storage::fake("local")?;
    let forge = forge().await?;
    let (moderator, editor) = (staff(Role::Moderator).await?, staff(Role::Editor).await?);
    let meetup = held(4).await?;
    hand_back(&app, &moderator, &meetup).await?.assert_redirect();
    let clearable = async || {
        let page = app
            .halogen()
            .tenant(&forge)
            .edit::<MeetupResource>(meetup.id)
            .acting_as_past_challenge(&editor)
            .await
            .assert_halogen();
        page.prop("record.room_return.clearable").and_then(Value::as_bool)
    };
    assert_eq!(clearable().await, Some(true));

    let editors = TeamRole::query()
        .filter(TeamRole::name.eq("editor"))
        .first_or_fail()
        .await?;
    let registrar = laravel::resolve::<Registrar<TeamRole>>().await?;
    let assignments = registrar.role(&editors).await?;
    let clears = Identifier::Name("MeetupPolicy::clear_room_return".to_owned());
    Box::pin(assignments.revoke_permission_to(clears)).await?;
    assert_eq!(clearable().await, Some(false));
    Ok(())
}
