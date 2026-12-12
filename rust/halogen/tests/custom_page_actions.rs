//! A custom page's typed header actions, with the fixture renderer: the page's props carry the
//! actions that the user may see, with what each is for them, and each runs at the page's URL under
//! the page's policy and its own `authorize`, with its modal's input, whether a custom element or a
//! renderer's component draws the page's content. A wizard in a modal runs a step's
//! `after_validation` on the Precognition request of its "Next".
use std::future::Future;
use std::sync::Mutex;

use halogen::action::{PageAction, PageActions};
use halogen::custom::CustomPage;
use halogen::form::{FormState, Step, TextInput, Wizard};
use halogen::testing::prelude::*;
use halogen::{
    Action, ActionDefinition, ActionResult, AssetModule, Badge, CustomElements, Input, Panel, PanelPage, Renderer,
    any_user,
};
use laravel::auth::{Access, Authenticatable, UserProvider};
use laravel::embed::Embedded;
use laravel::foundation::ApplicationBuilder;
use laravel::hash::PasswordHash;
use laravel::testing::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::json;

#[path = "support/renderer/mod.rs"]
mod renderer;

use halogen::schema;
use renderer::Fixture;

#[derive(Clone, Serialize)]
struct User {
    id: i64,
    is_editor: bool,
}

impl Authenticatable for User {
    type Id = i64;

    fn auth_id(&self) -> i64 {
        self.id
    }

    fn auth_password(&self) -> Option<&PasswordHash> {
        None
    }

    fn remember_token(&self) -> Option<&str> {
        None
    }
}

/// The session guard's provider, which finds no user: each request is sent `acting_as` its user.
struct Users;

impl UserProvider for Users {
    type User = User;

    async fn find(&self, _id: &i64) -> laravel::Result<Option<User>> {
        Ok(None)
    }

    async fn find_for_login(&self, _login: &str) -> laravel::Result<Option<User>> {
        Ok(None)
    }

    async fn update_password(&self, _user: &User, _password: &PasswordHash) -> laravel::Result<()> {
        Ok(())
    }

    async fn update_remember_token(&self, _user: &User, _token: &str) -> laravel::Result<()> {
        Ok(())
    }
}

const EDITOR: User = User { id: 1, is_editor: true };
const VIEWER: User = User {
    id: 2,
    is_editor: false,
};

/// The reasons that the runs of [`Archive`] were given, which its modal collects.
static ARCHIVED: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// A page whose content a custom element draws, which the custom-element module registers.
struct BoardPage;

impl CustomPage for BoardPage {
    type User = User;
    type Props = ();
    type Query = ();

    const COMPONENT: &'static str = "Board";
    const SLUG: &'static str = "board";
    fn title() -> halogen::i18n::Label {
        "Board".into()
    }

    async fn authorize(_user: &User) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn props(_user: &User, _query: ()) -> laravel::Result<()> {
        Ok(())
    }

    fn header_actions(actions: PageActions<Self>) -> PageActions<Self> {
        header(actions)
    }
}

/// A page whose content a component of the renderer draws, which the fixture's module registers,
/// and which only editors open.
struct ReportsPage;

impl CustomPage for ReportsPage {
    type User = User;
    type Props = ();
    type Query = ();

    const COMPONENT: &'static str = "Reports";
    const SLUG: &'static str = "reports";
    fn title() -> halogen::i18n::Label {
        "Reports".into()
    }

    fn authorize(user: &User) -> impl Future<Output = laravel::Result<Access>> + Send {
        let access = match user.is_editor {
            true => Access::allow(),
            false => Access::deny("Only editors read the reports."),
        };
        async move { Ok(access) }
    }

    async fn props(_user: &User, _query: ()) -> laravel::Result<()> {
        Ok(())
    }

    fn header_actions(actions: PageActions<Self>) -> PageActions<Self> {
        header(actions)
    }
}

/// The same actions on either page.
fn header<P: PanelPage<User = User>>(actions: PageActions<P>) -> PageActions<P> {
    actions
        .add::<Share>()
        .add::<Archive>()
        .add::<Retired>()
        .add::<Locked>()
        .add::<Relocate>()
}

#[derive(Input, Serialize, Deserialize)]
struct RelocateInput {
    city: String,
    office: String,
}

/// Fills the office from the city that the first step names, as the step's "Next" passes it.
async fn name_the_office(state: &mut FormState<RelocateInput>, _user: &User) -> laravel::Result<()> {
    let city = state.get(RelocateInput::city).unwrap_or_default();
    state.set(RelocateInput::office, format!("{city} office"));
    Ok(())
}

/// An action whose modal is a wizard: where to, then the office there.
#[derive(Action)]
struct Relocate;

impl<P: PanelPage<User = User>> PageAction<P> for Relocate {
    type Input = RelocateInput;

    fn definition(definition: ActionDefinition<(), RelocateInput>) -> ActionDefinition<(), RelocateInput> {
        definition.label("Relocate").schema((Wizard::new()
            .step(
                Step::new("Where")
                    .schema((TextInput::new(RelocateInput::city).required(),))
                    .after_validation(name_the_office),
            )
            .step(Step::new("Office").schema((TextInput::new(RelocateInput::office).required(),))),))
    }

    async fn authorize(_user: &User) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(_user: &User, _input: RelocateInput) -> laravel::Result<ActionResult> {
        Ok(ActionResult::success("Relocated."))
    }
}

/// An action that every user may run, without a modal, with a count of the user's own.
#[derive(Action)]
struct Share;

impl<P: PanelPage<User = User>> PageAction<P> for Share {
    type Input = ();

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition
            .label("Share")
            .count_badge_with(|user: User| async move { Ok(Some(Badge::new(user.id * 10))) })
    }

    async fn authorize(_user: &User) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(_user: &User, _input: ()) -> laravel::Result<ActionResult> {
        Ok(ActionResult::success("Shared."))
    }
}

#[derive(Input, Serialize, Deserialize)]
struct ArchiveInput {
    reason: String,
}

/// An action that only editors may run, whose modal asks why, and which the others see disabled
/// with the denial's message.
#[derive(Action)]
struct Archive;

impl<P: PanelPage<User = User>> PageAction<P> for Archive {
    type Input = ArchiveInput;

    fn definition(definition: ActionDefinition<(), ArchiveInput>) -> ActionDefinition<(), ArchiveInput> {
        definition
            .label("Archive")
            .schema((TextInput::new(ArchiveInput::reason).required(),))
            .authorization_tooltip()
    }

    async fn authorize(user: &User) -> laravel::Result<Access> {
        Ok(match user.is_editor {
            true => Access::allow(),
            false => Access::deny("Only editors archive."),
        })
    }

    async fn handle(_user: &User, input: ArchiveInput) -> laravel::Result<ActionResult> {
        ARCHIVED.lock().unwrap().push(input.reason);
        Ok(ActionResult::success("Archived."))
    }
}

/// An action that its `visible` hides from everyone.
#[derive(Action)]
struct Retired;

impl<P: PanelPage<User = User>> PageAction<P> for Retired {
    type Input = ();

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition.label("Retired").visible_with(|_| false)
    }

    async fn authorize(_user: &User) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(_user: &User, _input: ()) -> laravel::Result<ActionResult> {
        unreachable!("a hidden action never runs")
    }
}

/// An action that its `disabled` turns off for everyone.
#[derive(Action)]
struct Locked;

impl<P: PanelPage<User = User>> PageAction<P> for Locked {
    type Input = ();

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition.label("Locked").disabled_with(|_| true)
    }

    async fn authorize(_user: &User) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(_user: &User, _input: ()) -> laravel::Result<ActionResult> {
        unreachable!("a disabled action never runs")
    }
}

/// A panel drawn by the fixture, with a page of each kind and the modules that register them.
fn panel() -> Panel<User> {
    Panel::new(any_user::<User>)
        .renderer::<Fixture>()
        .custom_page::<BoardPage>()
        .custom_page::<ReportsPage>()
        .asset_module(
            AssetModule::embedded::<CustomElements>(
                "elements",
                laravel::embed!("tests/support/elements"),
                "elements.js",
            )
            .pages(["Board"]),
        )
        .asset_module(
            AssetModule::embedded::<Fixture>(
                "extensions",
                laravel::embed!("tests/support/renderer/extensions"),
                "extensions.js",
            )
            .pages(["Reports"]),
        )
}

fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_services(|app| {
            app.instance(Users);
        })
        .with_auth(|auth, _| {
            auth.session::<Users>();
        })
        .with_providers(|providers| {
            providers.add(panel());
        })
}

fn create() -> Application {
    configure().create()
}

#[test]
fn a_panel_with_custom_pages_header_actions_boots() {
    assert_panel_boots(&panel());
}

#[laravel::test(app = create)]
async fn the_header_shows_only_the_actions_that_the_user_may_run(app: Application) {
    for page in ["board", "reports"] {
        let page = app
            .get(format!("/admin/{page}"))
            .acting_as(&EDITOR)
            .await
            .assert_ok()
            .assert_halogen();
        page.assert_page_action_enabled::<Share>()
            .equals("actionStates.share.badge.label", "10")
            .assert_page_action_enabled::<Archive>()
            .assert_action_has_label::<Archive>("Archive")
            .assert_page_action_hidden::<Retired>()
            .missing("actionStates.retired")
            .equals("headerActions.1.schema.0.name", "reason")
            .equals("headerActions.2.name", "locked")
            .assert_page_action_disabled::<Locked>(None);
    }

    app.halogen()
        .page::<BoardPage>()
        .acting_as(&VIEWER)
        .await
        .assert_ok()
        .assert_halogen()
        .component("Board")
        .equals("title", "Board")
        .equals("props", json!(null))
        .equals("actionStates.share.badge.label", "20")
        .assert_page_action_disabled::<Archive>(Some("Only editors archive."));
}

#[laravel::test(app = create)]
async fn a_hidden_disabled_or_denied_action_is_forbidden_and_an_unknown_one_not_found(app: Application) {
    let panel = app.halogen::<User>();
    panel
        .call_page_action::<BoardPage, Retired>(())
        .acting_as(&EDITOR)
        .await
        .assert_forbidden();
    panel
        .call_page_action::<ReportsPage, Locked>(())
        .acting_as(&EDITOR)
        .await
        .assert_forbidden();
    panel
        .call_page_action::<BoardPage, Archive>(ArchiveInput {
            reason: "denied".into(),
        })
        .acting_as(&VIEWER)
        .await
        .assert_forbidden();
    // The page's own policy comes first.
    panel
        .call_page_action::<ReportsPage, Share>(())
        .acting_as(&VIEWER)
        .await
        .assert_forbidden();
    for page in ["board", "reports"] {
        app.post(format!("/admin/{page}/actions/unknown"))
            .json(json!({}))
            .acting_as(&EDITOR)
            .await
            .assert_not_found();
    }
    assert!(!ARCHIVED.lock().unwrap().contains(&"denied".to_owned()));
}

#[laravel::test(app = create)]
async fn an_allowed_action_runs_with_its_modals_input(app: Application) {
    let panel = app.halogen::<User>();
    panel
        .call_page_action::<BoardPage, Archive>(ArchiveInput {
            reason: "from the board".into(),
        })
        .acting_as(&EDITOR)
        .await
        .assert_redirect();
    panel
        .call_page_action::<ReportsPage, Archive>(ArchiveInput {
            reason: "from the reports".into(),
        })
        .acting_as(&EDITOR)
        .await
        .assert_redirect();
    let archived = ARCHIVED.lock().unwrap().clone();
    assert!(archived.contains(&"from the board".to_owned()), "{archived:?}");
    assert!(archived.contains(&"from the reports".to_owned()), "{archived:?}");

    // The modal's rules hold, and a Precognition request validates without running the action.
    panel
        .call_page_action::<BoardPage, Archive>(ArchiveInput { reason: String::new() })
        .acting_as(&EDITOR)
        .await
        .assert_invalid(&["reason"]);
    panel
        .call_page_action::<ReportsPage, Archive>(ArchiveInput {
            reason: "precognitive".into(),
        })
        .header("precognition", "true")
        .acting_as(&EDITOR)
        .await
        .assert_no_content();
    assert!(!ARCHIVED.lock().unwrap().contains(&"precognitive".to_owned()));

    // The wizard's "Next" validates the step's fields, whose `after_validation` fills the next step.
    let next = panel
        .call_page_action::<BoardPage, Relocate>(RelocateInput {
            city: "Da Nang".into(),
            office: String::new(),
        })
        .header("precognition", "true")
        .header("precognition-validate-only", "city")
        .acting_as(&EDITOR)
        .await;
    next.assert_no_content();
    let header = next.header("halogen-form-state").expect("the step's changes");
    let state: serde_json::Value =
        serde_json::from_str(&percent_encoding::percent_decode_str(header).decode_utf8().unwrap()).unwrap();
    assert_eq!(state["state"], json!({ "office": "Da Nang office" }));
    panel
        .call_page_action::<BoardPage, Share>(())
        .acting_as(&VIEWER)
        .await
        .assert_redirect();
}
