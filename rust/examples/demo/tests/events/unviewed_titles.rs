//! The meetups that a bulk action runs on for a program whose user may not view each of them. The Forge shows its whole
//! calendar to its staff, so the resource, its policy and its actions are these tests'.

use app::models::{DatabaseNotification, Meetup, Role, User};
use halogen::action::BulkActions;
use halogen::ai::{AiAccess, Scope, Tool};
use halogen::api::ApiAccess;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::testing::prelude::*;
use halogen::{Action, ActionDefinition, BulkAction};
use laravel::auth::{Access, policy};
use laravel::foundation::Providers;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::{notification, queue};
use serde_json::json;

use crate::support::{forge, staff};

struct AgendaPolicy;

/// The staff list every meetup and view those that are online.
#[policy]
impl AgendaPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn view(_user: &User, meetup: &Meetup) -> bool {
        meetup.online
    }

    pub fn create(_user: &User) -> bool {
        false
    }

    pub fn update(_user: &User, _meetup: &Meetup) -> bool {
        true
    }

    pub fn delete(_user: &User, _meetup: &Meetup) -> bool {
        false
    }
}

#[halogen::resource(
    model = Meetup,
    policy = AgendaPolicy,
    without_tenant_scope,
    user = User,
    slug = "agendas",
    record_title_attribute = Meetup::title,
)]
impl halogen::ResourceHooks for AgendaResource {
    fn form(form: Form<Meetup>) -> Form<Meetup> {
        form.components((TextInput::new(Meetup::title).required(),))
    }

    fn table(table: Table<Meetup>) -> Table<Meetup> {
        table.columns((TextColumn::new(Meetup::starts_at),))
    }

    fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
        actions.add::<StampSelected>().add::<StampLater>()
    }

    fn api() -> ApiAccess<Self> {
        ApiAccess::read()
            .bulk_action::<StampSelected>()
            .bulk_action::<StampLater>()
    }

    fn ai() -> AiAccess<Self> {
        AiAccess::read().bulk_action::<StampSelected>()
    }
}

#[derive(Action)]
struct StampSelected;

impl BulkAction for StampSelected {
    type Model = Meetup;
    type User = User;
    type Input = ();

    async fn authorize(_user: &User, _meetup: &Meetup) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(_meetup: &mut Meetup, _user: &User, _input: &()) -> laravel::Result<()> {
        Ok(())
    }
}

#[derive(Action)]
struct StampLater;

impl BulkAction for StampLater {
    type Model = Meetup;
    type User = User;
    type Input = ();

    fn definition(definition: ActionDefinition<Meetup>) -> ActionDefinition<Meetup> {
        definition.queued()
    }

    async fn authorize(_user: &User, _meetup: &Meetup) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(_meetup: &mut Meetup, _user: &User, _input: &()) -> laravel::Result<()> {
        Ok(())
    }
}

fn with_agendas() -> Application {
    app::testing::configure()
        .with_providers(|providers| {
            *providers = Providers::default();
            providers.add(app::admin::panel().resource::<AgendaResource>());
            providers.add(app::write::panel());
        })
        .create()
}

#[laravel::test(app = with_agendas)]
async fn a_program_s_bulk_run_names_only_the_records_that_its_user_may_view(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let user = staff(Role::Admin).await?;
    let open = create!(Meetup::factory() { title: "Rust Hanoi", online: true }).await?;
    let closed = create!(Meetup::factory() { title: "The acquisition", online: false }).await?;
    let keys = [open.id.to_string(), closed.id.to_string()];
    let expected = json!([
        { "key": keys[0], "title": "Rust Hanoi", "outcome": "succeeded" },
        { "key": keys[1], "outcome": "succeeded" },
    ]);
    let panel = app.halogen().tenant(&forge);
    let script = panel.api(&user).scopes([Scope::Read, Scope::Actions]);
    let selection = json!({ "selection": { "keys": keys } });

    let ran = script.action::<StampSelected>(selection.clone()).await;
    ran.assert_ok();
    assert_eq!(ran.json()["records"], expected);

    let agent = panel
        .mcp(&user)
        .scopes([Scope::Read, Scope::Actions])
        .tool(
            Tool::RunAction,
            json!({ "resource": "agendas", "action": "stamp-selected", "keys": keys }),
        )
        .await;
    agent.assert_ok();
    // The user may edit both, so each has the URL of its edit page.
    let edit = |key: &str| format!("http://localhost/admin/forge/agendas/{key}/edit");
    assert_eq!(
        agent.structured()["outcomes"],
        json!([
            { "key": keys[0], "title": "Rust Hanoi", "outcome": "succeeded", "url": edit(&keys[0]) },
            { "key": keys[1], "outcome": "succeeded", "url": edit(&keys[1]) },
        ])
    );

    // A token that reads no record gets no title at all.
    let blind = panel.api(&user).scopes([Scope::Actions]);
    let unnamed = json!([
        { "key": keys[0], "outcome": "succeeded" },
        { "key": keys[1], "outcome": "succeeded" },
    ]);
    for (script, expected) in [(script, expected), (blind, unnamed)] {
        let queue = queue::fake();
        let started = script.action::<StampLater>(selection.clone()).await;
        started.assert_accepted();
        let location = started.header("location").expect("the run's URL").to_owned();
        let (jobs, finished) = queue.queued_run::<AgendaResource, DatabaseNotification, _>();
        for job in jobs {
            app.job(job).await.assert_succeeded();
        }
        let _notifications = notification::fake();
        app.callback(finished).finally().await?;
        app.job(queue.queued_run_finish::<DatabaseNotification>())
            .await
            .assert_succeeded();
        assert_eq!(script.run(&location).await.json()["records"], expected);
    }
    Ok(())
}
