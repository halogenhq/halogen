//! An action that leaves the transaction of a panel whose writes run in one. No database answers in these tests, so
//! an action that takes the transaction fails before it runs.

use std::sync::atomic::{AtomicUsize, Ordering};

use halogen::action::{PageAction, PageActions, PanelAction};
use halogen::form::Form;
use halogen::i18n::Label;
use halogen::{Action, ActionDefinition, ActionResult, MenuItem, Page, Panel, PanelPage, any_user};
use laravel::auth::Access;
use laravel::testing::prelude::*;
use serde_json::json;

pub mod support;

use support::renderer::Fixture;
use support::{EDITOR, User};

static CALLS: AtomicUsize = AtomicUsize::new(0);

struct Partners;

impl PanelPage for Partners {
    type User = User;
    const SLUG: &'static str = "partners";

    fn title() -> Label {
        "Partners".into()
    }
}

impl Page for Partners {
    type Data = ();

    async fn authorize(_user: &User) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    fn components(form: Form<()>) -> Form<()> {
        form
    }

    fn header_actions(actions: PageActions<Self>) -> PageActions<Self> {
        actions
            .add::<Ping>()
            .add_with::<PingInATransaction>(|definition| definition.label("Ping"))
    }
}

/// Calls the partners' service, which a transaction has no part in.
#[derive(Action)]
struct Ping;

impl PageAction<Partners> for Ping {
    type Input = ();

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition.without_database_transactions()
    }

    async fn authorize(_user: &User) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(_user: &User, _input: ()) -> laravel::Result<ActionResult> {
        CALLS.fetch_add(1, Ordering::SeqCst);
        Ok(ActionResult::success("The partners answered."))
    }
}

impl PanelAction<User> for Ping {
    type Input = ();

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition.without_database_transactions()
    }

    async fn authorize(_user: &User) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(_user: &User, _input: ()) -> laravel::Result<ActionResult> {
        CALLS.fetch_add(1, Ordering::SeqCst);
        Ok(ActionResult::success("The partners answered."))
    }
}

#[derive(Action)]
struct PingInATransaction;

impl PageAction<Partners> for PingInATransaction {
    type Input = ();

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition
    }

    async fn authorize(_user: &User) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(_user: &User, _input: ()) -> laravel::Result<ActionResult> {
        unreachable!("the transaction has no database to open on")
    }
}

fn create() -> Application {
    support::create(
        Panel::new(any_user::<User>)
            .renderer::<Fixture>()
            .database_transactions()
            .page::<Partners>()
            .user_menu_items([MenuItem::action::<Ping>()]),
    )
}

#[laravel::test(app = create)]
async fn an_action_runs_outside_the_panels_transaction_when_it_says_so(app: Application) {
    for url in ["/admin/partners/actions/ping", "/admin/user-menu/actions/ping"] {
        let before = CALLS.load(Ordering::SeqCst);
        app.post(url).json(json!({})).acting_as(&EDITOR).await.assert_redirect();
        assert_eq!(CALLS.load(Ordering::SeqCst), before + 1, "{url}");
    }

    app.post("/admin/partners/actions/ping-in-a-transaction")
        .json(json!({}))
        .acting_as(&EDITOR)
        .await
        .assert_server_error();
}
