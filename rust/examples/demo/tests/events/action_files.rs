//! The files that an action makes for the page: one that opens over it, and one in a relation manager. The Forge makes no
//! file to read in the browser and its managers offer none, so the venues are a panel of this test's own.

use std::sync::Mutex;

use app::models::{DatabaseNotification, Meetup, MeetupPolicy, Role, User, Venue};
use halogen::action::Actions;
use halogen::form::{Form, TextInput};
use halogen::relation_manager::RelationManagers;
use halogen::table::{Table, TextColumn};
use halogen::testing::prelude::*;
use halogen::{Action, ActionDefinition, ActionResult, Notification, Panel, PanelId, any_user};
use halogen_react::React;
use laravel::auth::{Access, policy};
use laravel::http::Download;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::{notification, queue, storage};
use serde_json::Value;

use crate::support::staff;

const PLAN: &[u8] = include_bytes!("../../../../../examples/forge/media/slides/shipping-rust.pdf");

struct Rooms;

impl PanelId for Rooms {
    const ID: &'static str = "rooms";
}

#[derive(Action)]
struct FloorPlan;

impl Action for FloorPlan {
    type Model = Venue;
    type User = User;
    type Input = ();

    fn definition(definition: ActionDefinition<Venue>) -> ActionDefinition<Venue> {
        definition.openable()
    }

    async fn authorize(_user: &User, _venue: &Venue) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(venue: &mut Venue, _user: &User, _input: ()) -> laravel::Result<ActionResult> {
        Ok(ActionResult::download(Download::new(
            format!("{}.pdf", venue.name),
            PLAN,
        )))
    }
}

#[derive(Action)]
struct DraftPlan;

impl Action for DraftPlan {
    type Model = Venue;
    type User = User;
    type Input = ();

    fn definition(definition: ActionDefinition<Venue>) -> ActionDefinition<Venue> {
        definition.openable().queued()
    }

    async fn authorize(_user: &User, _venue: &Venue) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(venue: &mut Venue, user: &User, input: ()) -> laravel::Result<ActionResult> {
        FloorPlan::handle(venue, user, input).await
    }
}

/// Keeps a room that holds nobody from its readers, and a closed one from its editors.
pub struct RoomPolicy;

#[policy]
impl RoomPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn view(_user: &User, venue: &Venue) -> bool {
        venue.capacity > 0
    }

    pub fn create(_user: &User) -> bool {
        true
    }

    pub fn update(_user: &User, venue: &Venue) -> bool {
        venue.name != "The loft (closed)"
    }

    pub fn delete(_user: &User, _venue: &Venue) -> bool {
        true
    }
}

#[derive(Action)]
struct DoorList;

impl Action for DoorList {
    type Model = Meetup;
    type User = User;
    type Input = ();

    fn definition(definition: ActionDefinition<Meetup>) -> ActionDefinition<Meetup> {
        definition.downloads()
    }

    async fn authorize(_user: &User, _meetup: &Meetup) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(meetup: &mut Meetup, _user: &User, _input: ()) -> laravel::Result<ActionResult> {
        Ok(ActionResult::download(Download::new(
            format!("{}.pdf", meetup.title),
            PLAN,
        )))
    }
}

#[halogen::resource(model = Venue, policy = RoomPolicy, user = User, slug = "rooms", without_tenant_scope)]
impl halogen::ResourceHooks for RoomResource {
    fn form(form: Form<Venue>) -> Form<Venue> {
        form.components((TextInput::new(Venue::name).required(),))
    }

    fn table(table: Table<Venue>) -> Table<Venue> {
        table.columns((TextColumn::new(Venue::name),))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<FloorPlan>().add::<DraftPlan>()
    }

    fn relation_managers(managers: RelationManagers<Self>) -> RelationManagers<Self> {
        managers.add::<NightsRelationManager>()
    }
}

#[halogen::resource(model = Meetup, policy = MeetupPolicy, user = User, slug = "nights", without_tenant_scope)]
impl halogen::ResourceHooks for NightResource {
    fn form(form: Form<Meetup>) -> Form<Meetup> {
        form.components((TextInput::new(Meetup::title).required(),))
    }

    fn table(table: Table<Meetup>) -> Table<Meetup> {
        table.columns((TextColumn::new(Meetup::title),))
    }
}

#[halogen::relation_manager(relationship = Venue::meetups, user = User, foreign_key = Meetup::venue_id)]
impl halogen::RelationManagerHooks for NightsRelationManager {
    fn form(form: Form<Meetup>) -> Form<Meetup> {
        form
    }

    fn table(table: Table<Meetup>) -> Table<Meetup> {
        table.columns((TextColumn::new(Meetup::title),))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<DoorList>()
    }
}

fn with_rooms() -> Application {
    app::testing::configure()
        .with_providers(|providers| {
            providers.add(
                Panel::new(any_user::<User>)
                    .id::<Rooms>()
                    .path("/rooms")
                    .renderer::<React>()
                    .files_disk("local")
                    .database_notifications::<DatabaseNotification>()
                    .resource::<RoomResource>()
                    .resource::<NightResource>(),
            );
        })
        .create()
}

#[laravel::test(app = with_rooms)]
async fn an_actions_file_is_kept_to_open_over_the_page_and_in_a_manager(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    let admin = staff(Role::Admin).await?;
    let loft = create!(Venue::factory() { name: "The loft" }).await?;
    let night = create!(Meetup::factory() { title: "Rust night", venue_id: loft.id }).await?;
    let panel = app.halogen().panel::<Rooms>();

    let page = panel
        .call_action::<RoomResource, FloorPlan>(loft.id, ())
        .acting_as(&admin)
        .from(&panel.index_url::<RoomResource>())
        .follow_redirects()
        .await
        .assert_halogen();
    page.assert_not_notified();
    let plan = page.page().flash.get("file").expect("the plan").clone();
    assert_eq!(
        (plan["name"].as_str(), plan["viewer"].as_str()),
        (Some("The loft.pdf"), Some("pdf"))
    );
    app.get(plan["url"].as_str().expect("its URL"))
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_header("content-type", "application/pdf");
    app.get(plan["downloadUrl"].as_str().expect("its download"))
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_download("The loft.pdf");

    let nights = panel.relation_manager::<RoomResource, NightsRelationManager>(loft.id);
    let page = nights
        .call_action::<DoorList>(night.id, ())
        .acting_as(&admin)
        .from(&nights.page_url())
        .follow_redirects()
        .await
        .assert_halogen();
    let list = page.page().flash.get("file").expect("the list").clone();
    assert_eq!((list.get("viewer"), list.get("url")), (None::<&Value>, None));
    app.get(list["downloadUrl"].as_str().expect("its download"))
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_download("Rust night.pdf");
    Ok(())
}

#[laravel::test(app = with_rooms)]
async fn the_file_of_a_queued_run_opens_while_its_user_may_view_the_record(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    let admin = staff(Role::Admin).await?;
    let mut loft = create!(Venue::factory() { name: "The loft" }).await?;
    let panel = app.halogen().panel::<Rooms>();
    let list = panel.index_url::<RoomResource>();
    let queue = queue::fake();
    let notifications = notification::fake();
    panel
        .call_action::<RoomResource, DraftPlan>(loft.id, ())
        .acting_as(&admin)
        .from(&list)
        .await
        .assert_redirect();
    queue.assert_action_queued::<DraftPlan>();
    let (jobs, finished) = queue.queued_run::<RoomResource, DatabaseNotification, _>();
    for job in jobs {
        app.job(job).await.assert_succeeded();
    }
    app.callback(finished).finally().await?;
    app.job(queue.queued_run_finish::<DatabaseNotification>())
        .await
        .assert_succeeded();
    let run_url = Mutex::new(String::new());
    notifications.assert_database_notification_sent::<Notification>(&admin, |notification| {
        let [action] = &notification.actions[..] else {
            return false;
        };
        *run_url.lock().unwrap() = action.run_url.clone().unwrap_or_default();
        action.label == "Open"
    });
    let run_url = run_url.into_inner().unwrap();

    // The run often leaves its record in a state that the policy's `update` refuses.
    loft.update().name("The loft (closed)").await?;
    let page = app
        .post(&run_url)
        .acting_as(&admin)
        .from(&list)
        .follow_redirects()
        .await
        .assert_halogen();
    let plan = page.page().flash.get("file").expect("the plan").clone();
    assert_eq!(
        (plan["name"].as_str(), plan["viewer"].as_str()),
        (Some("The loft.pdf"), Some("pdf"))
    );

    loft.update().capacity(0).await?;
    app.post(&run_url)
        .acting_as(&admin)
        .from(&list)
        .await
        .assert_forbidden();
    Ok(())
}
