//! A panel's action request on the 2 MiB stack of a test thread and of a server's worker, in a debug build: its
//! middlewares build their futures in calls of their own, which keep them off the stack, and so does the action's run.

use std::sync::atomic::{AtomicUsize, Ordering};

use halogen::action::{PageAction, PageActions};
use halogen::form::Form;
use halogen::i18n::Label;
use halogen::{Action, ActionDefinition, ActionResult, Page, Panel, PanelPage, any_user};
use laravel::auth::Access;
use laravel::testing::prelude::*;
use serde_json::json;

pub mod support;

use support::renderer::Fixture;
use support::{EDITOR, User};

static SENT: AtomicUsize = AtomicUsize::new(0);

struct Newsletter;

impl PanelPage for Newsletter {
    type User = User;
    const SLUG: &'static str = "newsletter";

    fn title() -> Label {
        "Newsletter".into()
    }
}

impl Page for Newsletter {
    type Data = ();

    async fn authorize(_user: &User) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    fn components(form: Form<()>) -> Form<()> {
        form
    }

    fn header_actions(actions: PageActions<Self>) -> PageActions<Self> {
        actions.add::<Send>()
    }
}

/// Sends the issue, which no transaction holds.
#[derive(Action)]
struct Send;

impl PageAction<Newsletter> for Send {
    type Input = ();

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition.without_database_transactions()
    }

    async fn authorize(_user: &User) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(_user: &User, _input: ()) -> laravel::Result<ActionResult> {
        SENT.fetch_add(1, Ordering::SeqCst);
        Ok(ActionResult::success("The issue went out."))
    }
}

fn create() -> Application {
    support::create(
        Panel::new(any_user::<User>)
            .renderer::<Fixture>()
            .database_transactions()
            .page::<Newsletter>(),
    )
}

#[laravel::test(app = create)]
async fn an_action_runs_through_the_panels_middleware(app: Application) {
    let before = SENT.load(Ordering::SeqCst);
    app.post("/admin/newsletter/actions/send")
        .json(json!({}))
        .acting_as(&EDITOR)
        .await
        .assert_redirect();
    // The run on a 2 MiB thread sends one too, at the same time.
    assert!(SENT.load(Ordering::SeqCst) > before);
}

// `RUST_MIN_STACK` may raise a test thread's stack, so the run takes a thread of a worker's 2 MiB.
#[test]
fn an_action_runs_through_the_panels_middleware_on_a_two_mib_stack() {
    std::thread::Builder::new()
        .stack_size(2 * 1024 * 1024)
        .spawn(an_action_runs_through_the_panels_middleware)
        .expect("a thread")
        .join()
        .expect("the request shouldn't overflow the stack");
}
