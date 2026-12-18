//! A plugin with a queued action conforms on the test kit's own panel, which shows the test kit's database
//! notifications, as a panel with a queued action must.

use std::marker::PhantomData;

use halogen::action::{PageAction, PageActions};
use halogen::form::Form;
use halogen::i18n::Label;
use halogen::testing::{FixtureUser, assert_plugin_conforms};
use halogen::{Action, ActionDefinition, ActionResult, Page, Panel, PanelId, PanelPage, PanelUser, Plugin};
use laravel::auth::Access;
use laravel::time::ToSpan;

pub mod support;

use support::renderer::Fixture;

/// A plugin's maintenance page, whose header starts a long task on the queue.
struct Maintenance<U>(PhantomData<fn() -> U>);

impl<U: PanelUser> PanelPage for Maintenance<U> {
    type User = U;
    const SLUG: &'static str = "maintenance";

    fn title() -> Label {
        "Maintenance".into()
    }
}

impl<U: PanelUser> Page for Maintenance<U> {
    type Data = ();

    async fn authorize(_user: &U) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    fn components(form: Form<()>) -> Form<()> {
        form
    }

    fn header_actions(actions: PageActions<Self>) -> PageActions<Self> {
        actions.add::<Rebuild>()
    }
}

#[derive(Action)]
struct Rebuild;

impl<U: PanelUser> PageAction<Maintenance<U>> for Rebuild {
    type Input = ();

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition.queue("maintenance").timeout(1.hours()).without_overlapping()
    }

    async fn authorize(_user: &U) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(_user: &U, _input: ()) -> laravel::Result<ActionResult> {
        Ok(ActionResult::success("Rebuilt."))
    }
}

#[derive(Default)]
struct Upkeep;

impl<U: PanelUser, P: PanelId> Plugin<U, P> for Upkeep {
    const ID: &'static str = "upkeep";
    const SCHEMA: u32 = halogen::schema::VERSION;
    type Config = ();

    fn register(&self, panel: Panel<U, P>, _config: &()) -> Panel<U, P> {
        panel.page::<Maintenance<U>>()
    }
}

#[test]
fn a_plugin_with_a_queued_action_conforms() {
    assert_plugin_conforms::<FixtureUser, Fixture>(Upkeep);
}
