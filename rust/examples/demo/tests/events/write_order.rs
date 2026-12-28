//! A write's after hook runs before its event, so a listener finds what the hook did. The journal is a panel of these
//! tests whose rooms note each step.

use std::sync::Mutex;

use app::models::{Meetup, MeetupPolicy, Role, User, Venue, VenuePolicy};
use app::policies::AdminPolicy;
use halogen::action::{Actions, CreateAction, DeleteAction, EditAction};
use halogen::events::{RecordCreated, RecordDeleted, RecordUpdated};
use halogen::form::{DateTimePicker, Form, TextInput};
use halogen::relation_manager::{HeaderActions, RelationManagers};
use halogen::table::{Table, TextColumn};
use halogen::testing::prelude::*;
use halogen::{Panel, PanelId};
use halogen_react::React;
use laravel::Application;
use laravel::event::Event;
use laravel::model::create;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::STARTS_AT;
use crate::support::staff;

struct Journal;

impl PanelId for Journal {
    const ID: &'static str = "journal";
}

#[derive(Default)]
struct Steps(Mutex<Vec<&'static str>>);

async fn step(name: &'static str) -> laravel::Result<()> {
    laravel::resolve::<Steps>().await?.0.lock().unwrap().push(name);
    Ok(())
}

#[halogen::resource(model = Venue, policy = VenuePolicy, without_tenant_scope, user = User, slug = "rooms")]
impl halogen::ResourceHooks for RoomResource {
    fn form(form: Form<Venue>) -> Form<Venue> {
        form.components((
            TextInput::new(Venue::name).required(),
            TextInput::new(Venue::capacity).required(),
            TextInput::new(Venue::address).required(),
            TextInput::new(Venue::city).required(),
            TextInput::new(Venue::country_code).required(),
        ))
    }

    fn table(table: Table<Venue>) -> Table<Venue> {
        table.columns((TextColumn::new(Venue::name),))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<DeleteAction>()
    }

    fn relation_managers(managers: RelationManagers<Self>) -> RelationManagers<Self> {
        managers.add::<BookingsRelationManager>()
    }

    async fn after_create(_venue: &Venue, _input: &(), _user: &User) -> laravel::Result<()> {
        step("after_create").await
    }

    async fn after_save(_venue: &Venue, _input: &(), _user: &User) -> laravel::Result<()> {
        step("after_save").await
    }

    async fn after_delete(_venue: &Venue, _user: &User) -> laravel::Result<()> {
        step("after_delete").await
    }
}

#[halogen::resource(model = Meetup, policy = MeetupPolicy, user = User, without_tenant_scope)]
impl halogen::ResourceHooks for JournalMeetupResource {
    fn form(form: Form<Meetup>) -> Form<Meetup> {
        form.components((TextInput::new(Meetup::title).required(),))
    }

    fn table(table: Table<Meetup>) -> Table<Meetup> {
        table.columns((TextColumn::new(Meetup::title),))
    }
}

/// What a booking asks besides the meetup's columns.
#[derive(halogen::Input, Serialize, Deserialize)]
pub struct BookingInput {
    #[serde(default)]
    pub reference: String,
}

#[halogen::relation_manager(
    relationship = Venue::meetups,
    user = User,
    foreign_key = Meetup::venue_id,
    input = BookingInput
)]
impl halogen::RelationManagerHooks for BookingsRelationManager {
    fn form(form: Form<Meetup>) -> Form<Meetup> {
        form.components((
            TextInput::new(Meetup::title).required(),
            DateTimePicker::new(Meetup::starts_at).required(),
            TextInput::new(BookingInput::reference).required(),
        ))
    }

    fn table(table: Table<Meetup>) -> Table<Meetup> {
        table.columns((TextColumn::new(Meetup::title),))
    }

    fn header_actions(actions: HeaderActions<Self>) -> HeaderActions<Self> {
        actions.add_with::<CreateAction>(CreateAction::create_with(book))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add_with::<EditAction>(EditAction::save_with(rename))
    }
}

async fn book(data: FormData<Meetup>, input: &BookingInput, _user: &User) -> laravel::Result<Meetup> {
    step("book").await?;
    let title = data.get(Meetup::title).expect("the required title");
    let venue_id = data.get(Meetup::venue_id).expect("the owner's key");
    create!(Meetup::factory() {
        venue_id,
        title: format!("{}: {title}", input.reference)
    })
    .await
}

async fn rename(
    mut meetup: Meetup,
    data: FormData<Meetup>,
    input: &BookingInput,
    _user: &User,
) -> laravel::Result<Meetup> {
    step("rename").await?;
    let title = data.get(Meetup::title).expect("the required title");
    meetup.update().title(format!("{}: {title}", input.reference)).await?;
    Ok(meetup)
}

fn with_journal() -> Application {
    app::testing::configure()
        .with_providers(|providers| {
            providers.add(
                Panel::new(AdminPolicy::view_panel)
                    .id::<Journal>()
                    .path("/journal")
                    .renderer::<React>()
                    .resource::<RoomResource>()
                    .resource::<JournalMeetupResource>(),
            );
        })
        .with_services(|app| {
            app.instance(Steps::default());
        })
        .with_events(|events, _| {
            events.listen(async |_: Event<RecordCreated>| step("created").await);
            events.listen(async |_: Event<RecordUpdated>| step("updated").await);
            events.listen(async |_: Event<RecordDeleted>| step("deleted").await);
        })
        .create()
}

fn booking(title: &str) -> Value {
    json!({ "title": title, "starts_at": STARTS_AT, "reference": "Booking" })
}

fn room(name: &str) -> Value {
    json!({ "name": name, "address": "12 Lê Lợi", "city": "Huế", "country_code": "VN", "capacity": 80 })
}

#[laravel::test(app = with_journal)]
async fn an_after_hook_runs_before_its_writes_event(app: Application) -> laravel::Result<()> {
    let admin = staff(Role::Admin).await?;
    let panel = || app.halogen().panel::<Journal>();

    panel()
        .store_raw::<RoomResource>(room("Hue Hall"))
        .acting_as(&admin)
        .await
        .assert_redirect();
    let hall = Venue::query()
        .filter(Venue::name.eq("Hue Hall"))
        .first_or_fail()
        .await?;
    panel()
        .update_raw::<RoomResource>(hall.id, room("Hue Loft"))
        .acting_as(&admin)
        .await
        .assert_redirect();
    panel()
        .call_action::<RoomResource, DeleteAction>(hall.id, ())
        .acting_as(&admin)
        .await
        .assert_redirect();

    let steps = app.resolve::<Steps>().await;
    assert_eq!(
        *steps.0.lock().unwrap(),
        [
            "after_create",
            "created",
            "after_save",
            "updated",
            "after_delete",
            "deleted"
        ]
    );
    Ok(())
}

#[laravel::test(app = with_journal)]
async fn only_a_submitted_edit_runs_the_booking_managers_save(app: Application) -> laravel::Result<()> {
    let organiser = staff(Role::Moderator).await?;
    let hall = Venue::factory().create().await?;
    let meetup = create!(Meetup::factory() { venue: &hall, title: "Rust night" }).await?;
    let bookings = app
        .halogen()
        .panel::<Journal>()
        .relation_manager::<RoomResource, BookingsRelationManager>(hall.id);
    let edit = || {
        bookings
            .update_raw(meetup.id, booking("Go night"))
            .acting_as(&organiser)
    };
    let steps = app.resolve::<Steps>().await;

    edit().precognitive().await.assert_successful_precognition();
    assert!(steps.0.lock().unwrap().is_empty());
    assert_eq!(Meetup::find_or_fail(meetup.id).await?.title, "Rust night");

    edit().await.assert_redirect();
    assert_eq!(*steps.0.lock().unwrap(), ["rename", "updated"]);
    let saved = Meetup::find_or_fail(meetup.id).await?;
    assert_eq!(saved.title, "Booking: Go night");
    assert_eq!(saved.venue_id, Some(hall.id));
    Ok(())
}

#[laravel::test(app = with_journal)]
async fn create_with_reads_the_forms_extra_input(app: Application) -> laravel::Result<()> {
    let organiser = staff(Role::Moderator).await?;
    let hall = Venue::factory().create().await?;
    let bookings = app
        .halogen()
        .panel::<Journal>()
        .relation_manager::<RoomResource, BookingsRelationManager>(hall.id);

    bookings
        .store_raw(booking("Rust night"))
        .acting_as(&organiser)
        .await
        .assert_redirect();

    let steps = app.resolve::<Steps>().await;
    assert_eq!(*steps.0.lock().unwrap(), ["book", "created"]);
    let booked = Meetup::query().first_or_fail().await?;
    assert_eq!(booked.title, "Booking: Rust night");
    assert_eq!(booked.venue_id, Some(hall.id));
    Ok(())
}

#[laravel::test(app = with_journal)]
async fn save_with_reads_the_forms_extra_input(app: Application) -> laravel::Result<()> {
    let organiser = staff(Role::Moderator).await?;
    let hall = Venue::factory().create().await?;
    let meetup = create!(Meetup::factory() { venue: &hall, title: "Rust night" }).await?;

    app.halogen()
        .panel::<Journal>()
        .relation_manager::<RoomResource, BookingsRelationManager>(hall.id)
        .update_raw(
            meetup.id,
            json!({ "title": "Go night", "starts_at": STARTS_AT, "reference": "#12" }),
        )
        .acting_as(&organiser)
        .await
        .assert_redirect();

    assert_eq!(Meetup::find_or_fail(meetup.id).await?.title, "#12: Go night");
    Ok(())
}
