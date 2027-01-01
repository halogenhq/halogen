//! The fields of an action's modal ask at the action's own address, wherever the action stands: a
//! record's row, the modal it opens from, the list's selection, a dashboard and the user menu. A live
//! field asks what its change does, and a select whose options the server finds asks for them. Each
//! request is authorized as the run is, runs nothing and writes no session. The run checks the choices
//! of the modal's own selects, though no form of the panel has them.

use halogen::action::{Actions, BulkActions, FooterAction, PageAction, PageActions, PanelAction};
use halogen::form::{Form, FormState, Select, TextInput};
use halogen::i18n::Label;
use halogen::store::{Capability, RecordStore};
use halogen::table::{SourcePage, SourceQuery, Table, TableSource, TextColumn};
use halogen::testing::prelude::*;
use halogen::widgets::Widgets;
use halogen::{
    Action, ActionDefinition, ActionResult, BulkAction, Dashboard, Input, MenuItem, Panel, PanelPage, Row, any_user,
};
use laravel::auth::Access;
use laravel::testing::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::json;

pub mod support;

use support::renderer::Fixture;
use support::{EDITOR, User, WRITER};

#[derive(Debug, Clone, PartialEq, Serialize, Row)]
pub struct Parcel {
    #[row(key)]
    name: String,
}

#[derive(Default)]
pub struct Parcels;

impl TableSource<User> for Parcels {
    type Row = Parcel;

    const SORTABLE: &'static [&'static str] = &["name"];

    async fn records(&self, _query: &SourceQuery, _user: &User) -> laravel::Result<SourcePage<Parcel>> {
        Ok(SourcePage::new(Vec::new()).total(0))
    }
}

impl RecordStore<User> for Parcels {
    const CAPABILITIES: &'static [Capability] = &[Capability::Find];

    async fn find(&self, key: &str, _user: &User) -> laravel::Result<Option<Parcel>> {
        Ok((key == "hanoi").then(|| Parcel { name: key.to_owned() }))
    }
}

pub struct ParcelPolicy;

impl ParcelPolicy {
    pub fn view_any(user: &User) -> bool {
        user.is_editor
    }

    pub fn create(_user: &User) -> bool {
        false
    }

    pub fn update(_user: &User, _parcel: &Parcel) -> bool {
        false
    }

    pub fn delete(_user: &User, _parcel: &Parcel) -> bool {
        false
    }
}

#[halogen::resource(store = Parcels, policy = ParcelPolicy, user = User, without_create_page, without_edit_page)]
impl halogen::StoreHooks for ParcelResource {
    fn form(form: Form<Parcel>) -> Form<Parcel> {
        form
    }

    fn table(table: Table<Parcel>) -> Table<Parcel> {
        table.columns((TextColumn::new(Parcel::name),))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add_with::<Stamp>(|definition| definition.extra_footer_action::<StampInstead>())
    }

    fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
        actions.add::<Stamp>()
    }
}

#[derive(Input, Serialize, Deserialize)]
pub struct StampInput {
    carrier: String,
    number: String,
    service: Option<String>,
    depot: Option<String>,
}

async fn number_it(state: &mut FormState<StampInput>, _user: &User) -> laravel::Result<()> {
    let carrier = state.get(StampInput::carrier).unwrap_or_default();
    state.set(StampInput::number, format!("{carrier}-1"));
    Ok(())
}

async fn services(carrier: String) -> laravel::Result<Vec<(&'static str, &'static str)>> {
    Ok(match carrier.as_str() {
        "VNP" => vec![("ems", "EMS"), ("parcel", "Parcel post")],
        "GHN" => vec![("express", "Express")],
        _ => Vec::new(),
    })
}

const DEPOTS: [(&str, &str); 2] = [("hn", "Hanoi"), ("hp", "Haiphong")];

async fn depots(search: String) -> laravel::Result<Vec<(&'static str, &'static str)>> {
    Ok(DEPOTS
        .into_iter()
        .filter(|(_, name)| name.to_lowercase().contains(&search.to_lowercase()))
        .collect())
}

async fn depot(code: String) -> laravel::Result<Option<&'static str>> {
    Ok(DEPOTS
        .into_iter()
        .find(|(depot, _)| *depot == code)
        .map(|(_, name)| name))
}

fn stamp<M: 'static>(definition: ActionDefinition<M, StampInput>) -> ActionDefinition<M, StampInput> {
    definition.schema((
        TextInput::new(StampInput::carrier)
            .required()
            .after_state_updated(number_it),
        TextInput::new(StampInput::number).required(),
        Select::new(StampInput::service).options_with(StampInput::carrier, services),
        Select::new(StampInput::depot)
            .default("hn")
            .search_results_with(depots)
            .option_label_with(depot),
    ))
}

fn stamps(user: &User) -> Access {
    if user.is_editor {
        Access::allow()
    } else {
        Access::deny("Only the post room stamps.")
    }
}

#[derive(Action)]
pub struct Stamp;

impl Action for Stamp {
    type Model = Parcel;
    type User = User;
    type Input = StampInput;

    fn definition(definition: ActionDefinition<Parcel, StampInput>) -> ActionDefinition<Parcel, StampInput> {
        stamp(definition)
    }

    async fn authorize(user: &User, _parcel: &Parcel) -> laravel::Result<Access> {
        Ok(stamps(user))
    }

    async fn handle(_parcel: &mut Parcel, _user: &User, _input: StampInput) -> laravel::Result<ActionResult> {
        unreachable!("no test runs the action")
    }
}

impl BulkAction for Stamp {
    type Model = Parcel;
    type User = User;
    type Input = StampInput;

    fn definition(definition: ActionDefinition<Parcel, StampInput>) -> ActionDefinition<Parcel, StampInput> {
        stamp(definition)
    }

    async fn authorize(user: &User, _parcel: &Parcel) -> laravel::Result<Access> {
        Ok(stamps(user))
    }

    async fn handle(_parcel: &mut Parcel, _user: &User, _input: &StampInput) -> laravel::Result<()> {
        unreachable!("no test runs the action")
    }
}

impl PageAction<Desk> for Stamp {
    type Input = StampInput;

    fn definition(definition: ActionDefinition<(), StampInput>) -> ActionDefinition<(), StampInput> {
        stamp(definition)
    }

    async fn authorize(user: &User) -> laravel::Result<Access> {
        Ok(stamps(user))
    }

    async fn handle(_user: &User, _input: StampInput) -> laravel::Result<ActionResult> {
        unreachable!("no test runs the action")
    }
}

impl PanelAction<User> for Stamp {
    type Input = StampInput;

    fn definition(definition: ActionDefinition<(), StampInput>) -> ActionDefinition<(), StampInput> {
        stamp(definition)
    }

    async fn authorize(user: &User) -> laravel::Result<Access> {
        Ok(stamps(user))
    }

    async fn handle(_user: &User, _input: StampInput) -> laravel::Result<ActionResult> {
        unreachable!("no test runs the action")
    }
}

#[derive(Action)]
pub struct StampInstead;

impl Action for StampInstead {
    type Model = Parcel;
    type User = User;
    type Input = StampInput;

    fn definition(definition: ActionDefinition<Parcel, StampInput>) -> ActionDefinition<Parcel, StampInput> {
        stamp(definition)
    }

    async fn authorize(user: &User, _parcel: &Parcel) -> laravel::Result<Access> {
        Ok(stamps(user))
    }

    async fn handle(_parcel: &mut Parcel, _user: &User, _input: StampInput) -> laravel::Result<ActionResult> {
        unreachable!("no test runs the action")
    }
}

impl FooterAction<StampInput> for StampInstead {
    fn fill(_parcel: &Parcel, _user: &User, parent: StampInput) -> StampInput {
        parent
    }
}

pub struct Desk;

impl PanelPage for Desk {
    type User = User;
    const SLUG: &'static str = "desk";

    fn title() -> Label {
        "Desk".into()
    }
}

impl Dashboard for Desk {
    type Filters = ();

    fn widgets(widgets: Widgets<User>) -> Widgets<User> {
        widgets
    }

    fn header_actions(actions: PageActions<Self>) -> PageActions<Self> {
        actions.add::<Stamp>()
    }
}

fn create() -> Application {
    let panel = Panel::new(any_user::<User>)
        .renderer::<Fixture>()
        .resource::<ParcelResource>()
        .dashboard::<Desk>()
        .user_menu_items([MenuItem::action::<Stamp>()]);
    support::configure(panel)
        .with_services(|app| {
            app.instance(Parcels);
        })
        .create()
}

const ACTIONS: [&str; 5] = [
    "/admin/parcels/hanoi/actions/stamp",
    "/admin/parcels/hanoi/actions/stamp.stamp-instead",
    "/admin/parcels/bulk-actions/stamp",
    "/admin/desk/actions/stamp",
    "/admin/user-menu/actions/stamp",
];

const MISSING_ACTIONS: [&str; 6] = [
    "/admin/parcels/hanoi/actions/unknown",
    "/admin/parcels/saigon/actions/stamp",
    "/admin/parcels/actions/stamp",
    "/admin/parcels/bulk-actions/unknown",
    "/admin/desk/actions/unknown",
    "/admin/user-menu/actions/unknown",
];

#[laravel::test(app = create)]
async fn a_live_field_of_every_actions_modal_answers_as_its_run_is_authorized(app: Application) {
    // The page that opens a modal starts the session, whose cookies a first request gets.
    let page = app.get("/admin/desk").acting_as(&EDITOR).await;
    page.assert_ok();
    for url in ACTIONS {
        let change = |field: &str, user: &User| {
            app.post(format!("{url}/form-state"))
                .json(json!({ "field": field, "state": { "carrier": "VNP", "number": "" } }))
                .acting_as(user)
        };
        // The number is empty, which only a run or Precognition validates.
        change("carrier", &EDITOR)
            .with_cookies_from(&page)
            .await
            .assert_ok()
            .assert_header_missing("set-cookie")
            .assert_exact_json(json!({ "state": { "number": "VNP-1" } }));
        change("carrier", &WRITER).await.assert_forbidden();
        change("number", &EDITOR).await.assert_not_found();
    }
    for url in MISSING_ACTIONS {
        app.post(format!("{url}/form-state"))
            .json(json!({ "field": "carrier", "state": { "carrier": "VNP" } }))
            .acting_as(&EDITOR)
            .await
            .assert_not_found();
    }
}

#[laravel::test(app = create)]
async fn a_select_of_every_actions_modal_answers_its_options_as_its_run_is_authorized(app: Application) {
    let page = app.get("/admin/desk").acting_as(&EDITOR).await;
    page.assert_ok();
    for url in ACTIONS {
        let options = |query: &str, user: &User| app.get(format!("{url}/fields/{query}")).acting_as(user);
        options("service/options?parent=VNP", &EDITOR)
            .with_cookies_from(&page)
            .await
            .assert_ok()
            .assert_header_missing("set-cookie")
            .assert_exact_json(json!([
                { "value": "ems", "label": "EMS" },
                { "value": "parcel", "label": "Parcel post" },
            ]));
        options("service/options", &EDITOR).await.assert_exact_json(json!([]));
        options("depot/options?search=hano", &EDITOR)
            .await
            .assert_exact_json(json!([{ "value": "hn", "label": "Hanoi" }]));
        options("depot/options?search=hano", &WRITER).await.assert_forbidden();
        options("number/options", &EDITOR).await.assert_not_found();
        options("unknown/options", &EDITOR).await.assert_not_found();
    }
    for url in MISSING_ACTIONS {
        app.get(format!("{url}/fields/depot/options"))
            .acting_as(&EDITOR)
            .await
            .assert_not_found();
    }
}

#[laravel::test(app = create)]
async fn an_actions_modal_names_the_choices_that_its_selects_start_with(app: Application) {
    let labels = json!({ "depot": "Hanoi" });
    app.get("/admin/parcels")
        .acting_as(&EDITOR)
        .await
        .assert_halogen()
        .equals("resource.table.recordActions.0.optionLabels", &labels)
        .equals(
            "resource.table.recordActions.0.extraFooterActions.0.optionLabels",
            &labels,
        )
        .equals("resource.table.toolbarActions.0.optionLabels", &labels);
    app.get("/admin/desk")
        .acting_as(&EDITOR)
        .await
        .assert_halogen()
        .equals("dashboard.headerActions.0.optionLabels", &labels);
}

#[laravel::test(app = create)]
async fn a_run_checks_the_choices_of_the_modals_selects(app: Application) {
    for url in ACTIONS {
        for (service, depot, refused) in [("ems", "hn", "service"), ("express", "sg", "depot")] {
            let input = json!({ "carrier": "GHN", "number": "1", "service": service, "depot": depot });
            let body = match url {
                "/admin/parcels/bulk-actions/stamp" => json!({ "keys": ["hanoi"], "input": input }),
                _ => input,
            };
            app.post(url)
                .json(body)
                .acting_as(&EDITOR)
                .await
                .assert_unprocessable()
                .assert_invalid(&[refused]);
        }
    }
}

#[laravel::test(app = create)]
async fn the_test_kit_fetches_a_modals_options_by_the_column(app: Application) {
    let depots = || app.halogen::<User>().search("hai");
    for response in [
        depots()
            .action_options::<ParcelResource, Stamp>("hanoi", StampInput::depot)
            .acting_as(&EDITOR)
            .await,
        depots()
            .bulk_action_options::<ParcelResource, Stamp>(StampInput::depot)
            .acting_as(&EDITOR)
            .await,
        depots()
            .page_action_options::<Desk, Stamp>(StampInput::depot)
            .acting_as(&EDITOR)
            .await,
    ] {
        let options = response.assert_options();
        assert_eq!(options.len(), 1);
        assert_eq!(options[0].label, "Haiphong");
    }
}

#[laravel::test(app = create)]
async fn the_test_kit_changes_a_live_field_by_its_column(app: Application) {
    let panel = app.halogen::<User>();
    panel
        .action_form_state::<ParcelResource, Stamp>("hanoi", FormData::new())
        .set(StampInput::carrier, "GHN")
        .acting_as(&EDITOR)
        .await
        .assert_set(StampInput::number, "GHN-1")
        .assert_not_set(StampInput::carrier);
    panel
        .bulk_action_form_state::<ParcelResource, Stamp>(FormData::new())
        .set(StampInput::carrier, "GHN")
        .acting_as(&EDITOR)
        .await
        .assert_set(StampInput::number, "GHN-1");
    panel
        .page_action_form_state::<Desk, Stamp>(FormData::new())
        .set(StampInput::carrier, "GHN")
        .acting_as(&EDITOR)
        .await
        .assert_set(StampInput::number, "GHN-1");
}
