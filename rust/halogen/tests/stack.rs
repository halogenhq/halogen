//! A panel's action request in a debug build, on 1,152 KiB of stack, well within the 2 MiB of a test thread and of a
//! server's worker: its middlewares build their futures in calls of their own, which keep them off the stack, and so
//! does the action's run. The parts of the panel's stack that no route leaves out run as one middleware each, since
//! each middleware takes about 30 KiB in the framework's own frames. The request reaches the action about 970 KiB
//! deep on macOS arm64, where it took 1,176 KiB with each part a middleware of its own.

use std::sync::atomic::{AtomicUsize, Ordering};

use halogen::action::{PageAction, PageActions};
use halogen::form::Form;
use halogen::i18n::Label;
use halogen::testing::prelude::*;
use halogen::{Action, ActionDefinition, ActionResult, Page, Panel, PanelPage, any_user};
use laravel::auth::Access;
use laravel::http::{Next, Request, Response, middleware};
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
    // The run on the smaller thread sends one too, at the same time.
    assert!(SENT.load(Ordering::SeqCst) > before);
}

// `RUST_MIN_STACK` may raise a test thread's stack, so the run takes a thread of its own.
#[test]
fn an_action_runs_through_the_panels_middleware_on_1152_kib_of_stack() {
    std::thread::Builder::new()
        .stack_size(1152 * 1024)
        .spawn(an_action_runs_through_the_panels_middleware)
        .expect("a thread")
        .join()
        .expect("the request shouldn't overflow the stack");
}

fn at_the_root() -> Application {
    support::create(
        Panel::new(any_user::<User>)
            .path("/")
            .renderer::<Fixture>()
            .page::<Newsletter>(),
    )
}

// A browser reads `//newsletter` as the host `newsletter`.
#[laravel::test(app = at_the_root)]
async fn a_panel_at_the_root_without_tenants_has_no_path_before_its_pages(app: Application) {
    let page = app.get("/newsletter").acting_as(&EDITOR).await;
    page.assert_ok();
    assert_eq!(page.assert_inertia().page().props["panel"]["path"], "");
}

#[middleware]
async fn share_organization(request: Request, next: Next) -> laravel::Result<Response> {
    laravel::inertia::share("organization", json!({ "name": "Acme" }))?;
    Ok(next.run(request).await)
}

fn create_sharing() -> Application {
    support::create(
        Panel::new(any_user::<User>)
            .renderer::<Fixture>()
            .page::<Newsletter>()
            .middleware(share_organization),
    )
}

#[laravel::test(app = create_sharing)]
async fn a_page_passes_with_a_prop_that_the_host_shares(app: Application) {
    app.get("/admin/newsletter")
        .acting_as(&EDITOR)
        .await
        .assert_halogen()
        .equals("organization.name", "Acme");
}
