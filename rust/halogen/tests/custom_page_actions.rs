//! A custom page's typed header actions, with the fixture renderer: the page's props carry the
//! actions that the user may see, with what each is for them, and each runs at the page's URL under
//! the page's policy and its own `authorize`, with its modal's input, whether a custom element or a
//! renderer's component draws the page's content. A wizard in a modal runs a step's
//! `after_validation` on the Precognition request of its "Next", which the host's middleware can tell.
use std::future::Future;
use std::sync::Mutex;

use halogen::action::{PageAction, PageActionGroup, PageActions, PageUrlAction};
use halogen::custom::CustomPage;
use halogen::form::{FormState, Step, TextInput, Wizard};
use halogen::testing::prelude::*;
use halogen::{
    Action, ActionDefinition, ActionResult, AssetModule, Badge, CustomElements, Input, Panel, PanelPage, any_user,
};
use laravel::auth::Access;
use laravel::http::{Next, Request, Response, middleware};
use laravel::testing::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::json;

pub mod support;

use support::renderer::Fixture;
use support::{EDITOR, User};

const VIEWER: User = User::new(2, "Bao");

/// The reasons that the runs of [`Archive`] were given, which its modal collects.
static ARCHIVED: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// A page whose content a custom element draws, which the custom-element module registers.
struct BoardPage;

impl PanelPage for BoardPage {
    type User = User;
    const SLUG: &'static str = "board";

    fn title() -> halogen::i18n::Label {
        "Board".into()
    }
}

impl CustomPage for BoardPage {
    type Props = ();
    type Query = ();

    const COMPONENT: &'static str = "Board";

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

impl PanelPage for ReportsPage {
    type User = User;
    const SLUG: &'static str = "reports";

    fn title() -> halogen::i18n::Label {
        "Reports".into()
    }
}

impl CustomPage for ReportsPage {
    type Props = ();
    type Query = ();

    const COMPONENT: &'static str = "Reports";

    fn authorize(user: &User) -> impl Future<Output = laravel::Result<Access>> + Send {
        let access = if user.is_editor {
            Access::allow()
        } else {
            Access::deny("Only editors read the reports.")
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
        .add_url(
            PageUrlAction::new("Handbook")
                .url_with(|user: &User| Ok(format!("https://example.com/handbook?user={}", user.id)))
                .open_url_in_new_tab(),
        )
        .group(
            PageActionGroup::new()
                .label("More")
                .add_url(
                    PageUrlAction::new("Minutes")
                        .url_with(|_: &User| Ok("/minutes".to_owned()))
                        .visible_for(only_editors),
                )
                .add_url(PageUrlAction::new("Unsafe").url_with(|_: &User| Ok("javascript:alert(1)".to_owned()))),
        )
}

fn only_editors(user: &User) -> Access {
    if user.is_editor {
        Access::allow()
    } else {
        Access::deny("Only editors read the minutes.")
    }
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
        Ok(if user.is_editor {
            Access::allow()
        } else {
            Access::deny("Only editors archive.")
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
            AssetModule::embedded(
                CustomElements,
                "elements",
                laravel::embed!("tests/support/elements"),
                "elements.js",
            )
            .pages(["Board"]),
        )
        .asset_module(
            AssetModule::embedded(
                Fixture,
                "extensions",
                laravel::embed!("tests/support/renderer/extensions"),
                "extensions.js",
            )
            .pages(["Reports"]),
        )
}

fn create() -> Application {
    support::create(panel())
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
            .equals("headerActions.0.countBadge", true)
            .missing("actionStates.share.badge")
            .missing("actionBadges")
            .assert_page_action_enabled::<Archive>()
            .assert_action_has_label::<Archive>("Archive")
            .assert_page_action_hidden::<Retired>()
            .missing("actionStates.retired")
            .equals("headerActions.1.schema.0.name", "reason")
            .equals("headerActions.2.name", "locked")
            .assert_page_action_disabled::<Locked>(None);
        page.deferred("default", &["actionBadges"])
            .load_deferred_props()
            .await
            .equals("actionBadges", json!({ "share": { "label": "10" } }));
    }

    let page = app
        .halogen()
        .page::<BoardPage>()
        .acting_as(&VIEWER)
        .await
        .assert_ok()
        .assert_halogen()
        .component("Board")
        .equals("title", "Board")
        .equals("props", json!(null))
        .assert_page_action_disabled::<Archive>(Some("Only editors archive."))
        .clone();
    page.load_deferred_props()
        .await
        .equals("actionBadges.share.label", "20");
}

#[laravel::test(app = create)]
async fn a_link_opens_its_url_for_the_users_who_may_see_it_and_runs_nothing(app: Application) {
    for path in ["board", "reports"] {
        let page = app
            .get(format!("/admin/{path}"))
            .acting_as(&EDITOR)
            .await
            .assert_ok()
            .assert_halogen();
        page.equals("headerActions.3.name", "relocate")
            .equals("headerActions.4.name", "handbook")
            .equals("headerActions.4.openUrlInNewTab", true)
            .missing("headerActions.4.resourceAction")
            .equals("actionStates.handbook.url", "https://example.com/handbook?user=1")
            .equals("headerActions.5.group.0.name", "minutes")
            .missing("headerActions.5.group.1")
            .equals("actionStates.minutes.url", "/minutes")
            .missing("actionStates.unsafe");
        app.post(format!("/admin/{path}/actions/handbook"))
            .json(json!({}))
            .acting_as(&EDITOR)
            .await
            .assert_not_found();
    }
    // A menu whose links are all hidden doesn't show.
    app.get("/admin/board")
        .acting_as(&VIEWER)
        .await
        .assert_ok()
        .assert_halogen()
        .equals("actionStates.handbook.url", "https://example.com/handbook?user=2")
        .missing("headerActions.5")
        .missing("actionStates.minutes");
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
        .precognitive()
        .acting_as(&EDITOR)
        .await
        .assert_successful_precognition();
    assert!(!ARCHIVED.lock().unwrap().contains(&"precognitive".to_owned()));

    // The wizard's "Next" validates the step's fields, whose `after_validation` fills the next step.
    let next = panel
        .call_page_action::<BoardPage, Relocate>(RelocateInput {
            city: "Da Nang".into(),
            office: String::new(),
        })
        .precognitive()
        .header("precognition-validate-only", "city")
        .acting_as(&EDITOR)
        .await;
    next.assert_successful_precognition();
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

#[middleware]
async fn tell_live_validation(request: Request, next: Next) -> Response {
    let sees = format!(
        "attempting={} precognitive={}",
        request.is_attempting_precognition(),
        request.is_precognitive()
    );
    next.run(request).await.with_header("x-precognition", sees)
}

fn create_with_middleware() -> Application {
    support::create(panel().middleware(tell_live_validation))
}

#[laravel::test(app = create_with_middleware)]
async fn a_hosts_middleware_tells_live_validation_from_a_run(app: Application) {
    let archive = |reason: &str| {
        app.halogen::<User>()
            .call_page_action::<BoardPage, Archive>(ArchiveInput { reason: reason.into() })
            .acting_as(&EDITOR)
    };
    archive("told apart")
        .precognitive()
        .await
        .assert_successful_precognition()
        .assert_header("x-precognition", "attempting=true precognitive=false")
        .assert_header_contains("vary", "Precognition");
    archive("told apart")
        .await
        .assert_redirect()
        .assert_header("x-precognition", "attempting=false precognitive=false")
        .assert_header_contains("vary", "Precognition");
}
