//! A write's after hook runs before its event, so a listener finds what the hook did. The journal is a panel of these
//! tests whose rooms note each step.

use std::sync::Mutex;

use app::models::{Role, User, Venue, VenuePolicy};
use app::policies::AdminPolicy;
use halogen::action::{Actions, DeleteAction};
use halogen::events::{RecordCreated, RecordDeleted, RecordUpdated};
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::testing::prelude::*;
use halogen::{Panel, PanelId};
use halogen_react::React;
use laravel::Application;
use laravel::event::Event;
use serde_json::{Value, json};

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

fn with_journal() -> Application {
    app::testing::configure()
        .with_providers(|providers| {
            providers.add(
                Panel::new(AdminPolicy::view_panel)
                    .id::<Journal>()
                    .path("/journal")
                    .renderer::<React>()
                    .resource::<RoomResource>(),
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
