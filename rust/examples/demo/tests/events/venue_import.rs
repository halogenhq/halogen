//! A venue's season of meetups, which comes as a sheet into the venue's own. The Forge books its nights
//! one at a time, so the resource and its manager are this test's.

use app::models::{DatabaseNotification, Meetup, Role, User, Venue, VenuePolicy};
use halogen::action::Actions;
use halogen::events::{QueuedActionEnd, QueuedActionEnded, QueuedActionStarted};
use halogen::form::{DateTimePicker, Form, TextInput};
use halogen::import::{DurableImport, ImportAction, ImportColumn};
use halogen::relation_manager::RelationManagers;
use halogen::table::{Table, TextColumn};
use halogen::testing::ImportMapping;
use halogen::testing::prelude::*;
use halogen::{Action, ActionDefinition, ActionResult, Notification, Status};
use laravel::auth::Access;
use laravel::event;
use laravel::model::create;
use laravel::testing::TestRun;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;
use laravel::{notification, queue, workflow};

use crate::STARTS_AT;
use crate::support::{forge, staff};

/// The queue batch of the run's chunk, whose dispatch the test replaces and which the queue doesn't keep.
const BATCH: &str = "0198c3a0-7d6e-7c41-9a55-2f1f6f2f7a10";

#[halogen::resource(model = Venue, policy = VenuePolicy, without_tenant_scope, user = User, slug = "season-venues")]
impl halogen::ResourceHooks for SeasonVenueResource {
    fn form(form: Form<Venue>) -> Form<Venue> {
        form.components((TextInput::new(Venue::name).required(),))
    }

    fn table(table: Table<Venue>) -> Table<Venue> {
        table.columns((TextColumn::new(Venue::name),))
    }

    fn relation_managers(managers: RelationManagers<Self>) -> RelationManagers<Self> {
        managers.add::<SeasonRelationManager>()
    }
}

#[halogen::relation_manager(relationship = Venue::meetups, user = User)]
impl halogen::RelationManagerHooks for SeasonRelationManager {
    fn form(form: Form<Meetup>) -> Form<Meetup> {
        form.components((
            TextInput::new(Meetup::title).required(),
            DateTimePicker::new(Meetup::starts_at).required(),
        ))
    }

    fn table(table: Table<Meetup>) -> Table<Meetup> {
        table.columns((TextColumn::new(Meetup::title),))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<ConfirmBooking>()
    }

    fn import(action: ImportAction<Meetup>) -> ImportAction<Meetup> {
        action.columns([
            ImportColumn::new(Meetup::title).required_mapping(),
            ImportColumn::new(Meetup::starts_at).required_mapping(),
        ])
    }
}

#[derive(Action)]
struct ConfirmBooking;

impl Action for ConfirmBooking {
    type Model = Meetup;
    type User = User;
    type Input = ();

    fn definition(definition: ActionDefinition<Meetup, ()>) -> ActionDefinition<Meetup, ()> {
        definition.queued()
    }

    async fn authorize(_user: &User, _meetup: &Meetup) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(meetup: &mut Meetup, _user: &User, _input: ()) -> laravel::Result<ActionResult> {
        let title = format!("{} (confirmed)", meetup.title);
        meetup.update().title(title).await?;
        Ok(ActionResult::success("Booking confirmed."))
    }
}

fn with_seasons() -> Application {
    app::testing::configure()
        .with_providers(|providers| {
            *providers = app::providers();
            providers.add(app::admin::panel().resource::<SeasonVenueResource>());
            providers.add(app::write::panel());
        })
        .create()
}

#[laravel::test(app = with_seasons)]
async fn a_queued_booking_runs_on_the_venues_meetup(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let organiser = staff(Role::Moderator).await?;
    let loft = Venue::factory().create().await?;
    let night = create!(Meetup::factory() { title: "Rust night", venue: &loft }).await?;
    let queue = queue::fake();
    let notifications = notification::fake();

    app.halogen()
        .tenant(&forge)
        .relation_manager::<SeasonVenueResource, SeasonRelationManager>(loft.id)
        .call_action::<ConfirmBooking>(night.id, ())
        .acting_as_past_challenge(&organiser)
        .await
        .assert_redirect();
    queue.assert_action_queued::<ConfirmBooking>().assert_bulk_batch(1);
    let (jobs, finished) =
        queue.queued_relation_manager_run::<SeasonVenueResource, SeasonRelationManager, DatabaseNotification, _>();
    assert_eq!(Meetup::find_or_fail(night.id).await?.title, "Rust night");
    for job in jobs {
        app.job(job).await.assert_succeeded();
    }
    let booked = Meetup::find_or_fail(night.id).await?;
    assert_eq!(booked.venue_id, Some(loft.id));
    assert_eq!(booked.title, "Rust night (confirmed)");
    app.callback(finished).finally().await?;
    app.job(queue.queued_run_finish::<DatabaseNotification>())
        .await
        .assert_succeeded();
    notifications.assert_database_notification_sent::<Notification>(&organiser, |notification| {
        notification.title == "Booking confirmed." && notification.status == Status::Success
    });
    Ok(())
}

#[laravel::test(app = with_seasons)]
async fn a_queued_booking_of_a_venue_that_is_gone_ends_without_a_start(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let organiser = staff(Role::Moderator).await?;
    let loft = Venue::factory().create().await?;
    let night = create!(Meetup::factory() { venue: &loft }).await?;
    let queue = queue::fake();
    app.halogen()
        .tenant(&forge)
        .relation_manager::<SeasonVenueResource, SeasonRelationManager>(loft.id)
        .call_action::<ConfirmBooking>(night.id, ())
        .acting_as_past_challenge(&organiser)
        .await
        .assert_redirect();
    let (jobs, finished) =
        queue.queued_relation_manager_run::<SeasonVenueResource, SeasonRelationManager, DatabaseNotification, _>();
    night.delete().await?;
    loft.delete().await?;

    let events = event::fake().only::<QueuedActionStarted>().only::<QueuedActionEnded>();
    for job in jobs {
        app.job(job).await.assert_failed();
    }
    app.callback(finished).finally().await?;
    app.job(queue.queued_run_finish::<DatabaseNotification>())
        .await
        .assert_succeeded();
    events.assert_not_dispatched::<QueuedActionStarted>();
    let ended = events.dispatched::<QueuedActionEnded>();
    assert_eq!(ended.len(), 1);
    assert_eq!((ended[0].end, ended[0].succeeded), (QueuedActionEnd::Failed, 0));
    Ok(())
}

#[laravel::test(app = with_seasons)]
async fn the_view_page_of_a_venue_takes_no_season(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let organiser = staff(Role::Moderator).await?;
    let loft = Venue::factory().create().await?;
    let panel = app.halogen::<User>().tenant(&forge);
    for (page, takes) in [
        (panel.edit_url::<SeasonVenueResource>(loft.id), true),
        (panel.show_url::<SeasonVenueResource>(loft.id), false),
    ] {
        let page = app
            .get(format!("{page}?relation=meetups"))
            .acting_as_past_challenge(&organiser)
            .await
            .assert_halogen();
        let importer = page.prop("relationManager:meetups.resource.table.importer");
        assert_eq!(importer.is_some_and(|importer| !importer.is_null()), takes);
    }
    Ok(())
}

/// Moves `organiser` to the newsroom until `run` has stopped, which books no meetup for an author.
async fn stop(app: &Application, run: &TestRun, organiser: &mut User) -> laravel::Result<()> {
    organiser.update().role(Role::Author).await?;
    for wait in [10.seconds(), 60.seconds()] {
        run.advance().await.assert_retrying("complete batch 0");
        app.travel(wait);
    }
    run.advance().await.assert_failed();
    organiser.update().role(Role::Moderator).await?;
    Ok(())
}

/// An organiser moves to the newsroom while a venue's season imports, so the run stops. Back on the
/// community team, they try it again from its notification, and from their runs once it has stopped
/// again, at the venue that it fills and no other.
#[laravel::test(app = with_seasons)]
async fn a_venues_season_that_stopped_goes_on_into_its_venue(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let mut organiser = staff(Role::Moderator).await?;
    let loft = Venue::factory().create().await?;
    let hall = Venue::factory().create().await?;
    let notifications = notification::fake();
    let starts = workflow::fake();

    app.halogen()
        .tenant(&forge)
        .relation_manager::<SeasonVenueResource, SeasonRelationManager>(loft.id)
        .import(
            format!("Title,Starts at\r\nRust night,{STARTS_AT}\r\n"),
            ImportMapping::new(),
        )
        .acting_as_past_challenge(&organiser)
        .await
        .assert_redirect();
    let season = starts
        .started::<<SeasonRelationManager as DurableImport>::Workflow>()
        .pop()
        .expect("the season's import starts");
    drop(starts);
    // The run reads the batch itself once its callback is late.
    let run = app.workflow(season).with_step("dispatch batch 0", BATCH).await;
    app.travel(11.minutes());
    stop(&app, &run, &mut organiser).await?;

    let retry = notifications
        .sent::<Notification>()
        .iter()
        .filter_map(|sent| sent.message::<halogen::Database>())
        .find(|notification| notification.title == "Import stopped")
        .and_then(|notification| notification.actions.first()?.run_url.clone())
        .expect("the notification tries the import again");
    let meetups_of = |venue: &Venue| format!("/admin/forge/season-venues/{}/relations/meetups/", venue.id);
    let (_, import) = retry
        .split_once(&format!("{}imports/retry/", meetups_of(&loft)))
        .unwrap_or_else(|| panic!("the notification tries again at {retry}"));
    app.post(format!("{}imports/retry/{import}", meetups_of(&hall)))
        .acting_as_past_challenge(&organiser)
        .await
        .assert_not_found();

    let _queue = queue::fake();
    let edit = format!("/admin/forge/season-venues/{}/edit", loft.id);
    let try_again = async |user: &User| {
        app.post(retry.as_str())
            .acting_as_past_challenge(user)
            .from(edit.as_str())
            .follow_redirects()
            .await
            .assert_halogen()
            .assert_not_notified()
            .equals("queuedRuns.0.isWaiting", true)
            .missing("queuedRuns.0.notification")
            .missing("queuedRuns.1");
    };
    try_again(&organiser).await;

    stop(&app, &run, &mut organiser).await?;
    app.halogen()
        .tenant(&forge)
        .edit::<SeasonVenueResource>(loft.id)
        .acting_as_past_challenge(&organiser)
        .await
        .assert_halogen()
        .equals("queuedRuns.0.notification.title", "Import stopped")
        .equals("queuedRuns.0.notification.actions.0.runUrl", retry.as_str());
    try_again(&organiser).await;
    run.advance().await.assert_completed();

    let booked = Meetup::query().filter(Meetup::title.eq("Rust night")).get().await?;
    let venues: Vec<_> = booked.iter().map(|meetup| meetup.venue_id).collect();
    assert_eq!(venues, [Some(loft.id)], "the season fills its venue once");
    Ok(())
}
