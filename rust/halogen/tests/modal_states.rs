//! A live field of an action's modal asks at the action's own address what its change does, wherever
//! the action stands: a record's row, the modal it opens from, the list's selection, a dashboard and
//! the user menu. Each request is authorized as the run is, runs nothing and writes no session.

use halogen::action::{Actions, BulkActions, FooterAction, PageAction, PageActions, UserMenuAction};
use halogen::form::{Form, FormState, TextInput};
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
        Ok(SourcePage {
            rows: Vec::new(),
            total: Some(0),
        })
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
}

async fn number_it(state: &mut FormState<StampInput>, _user: &User) -> laravel::Result<()> {
    let carrier = state.get(StampInput::carrier).unwrap_or_default();
    state.set(StampInput::number, format!("{carrier}-1"));
    Ok(())
}

fn stamp<M: 'static>(definition: ActionDefinition<M, StampInput>) -> ActionDefinition<M, StampInput> {
    definition.schema((
        TextInput::new(StampInput::carrier)
            .required()
            .after_state_updated(number_it),
        TextInput::new(StampInput::number).required(),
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

impl Action<ParcelResource> for Stamp {
    type Input = StampInput;

    fn definition(definition: ActionDefinition<Parcel, StampInput>) -> ActionDefinition<Parcel, StampInput> {
        stamp(definition)
    }

    async fn authorize(user: &User, _parcel: &Parcel) -> laravel::Result<Access> {
        Ok(stamps(user))
    }

    async fn handle(_parcel: &mut Parcel, _user: &User, _input: StampInput) -> laravel::Result<ActionResult> {
        unreachable!("a live field runs no action")
    }
}

impl BulkAction<ParcelResource> for Stamp {
    type Input = StampInput;

    fn definition(definition: ActionDefinition<Parcel, StampInput>) -> ActionDefinition<Parcel, StampInput> {
        stamp(definition)
    }

    async fn authorize(user: &User, _parcel: &Parcel) -> laravel::Result<Access> {
        Ok(stamps(user))
    }

    async fn handle(_parcel: &mut Parcel, _user: &User, _input: &StampInput) -> laravel::Result<()> {
        unreachable!("a live field runs no action")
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
        unreachable!("a live field runs no action")
    }
}

impl UserMenuAction<User> for Stamp {
    type Input = StampInput;

    fn definition(definition: ActionDefinition<(), StampInput>) -> ActionDefinition<(), StampInput> {
        stamp(definition)
    }

    async fn authorize(user: &User) -> laravel::Result<Access> {
        Ok(stamps(user))
    }

    async fn handle(_user: &User, _input: StampInput) -> laravel::Result<ActionResult> {
        unreachable!("a live field runs no action")
    }
}

#[derive(Action)]
pub struct StampInstead;

impl Action<ParcelResource> for StampInstead {
    type Input = StampInput;

    fn definition(definition: ActionDefinition<Parcel, StampInput>) -> ActionDefinition<Parcel, StampInput> {
        stamp(definition)
    }

    async fn authorize(user: &User, _parcel: &Parcel) -> laravel::Result<Access> {
        Ok(stamps(user))
    }

    async fn handle(_parcel: &mut Parcel, _user: &User, _input: StampInput) -> laravel::Result<ActionResult> {
        unreachable!("a live field runs no action")
    }
}

impl FooterAction<StampInput> for StampInstead {
    type Resource = ParcelResource;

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
    support::create(
        Panel::new(any_user::<User>)
            .renderer::<Fixture>()
            .resource::<ParcelResource>()
            .dashboard::<Desk>()
            .user_menu_items([MenuItem::action::<Stamp>()]),
    )
}

#[laravel::test(app = create)]
async fn a_live_field_of_every_actions_modal_answers_as_its_run_is_authorized(app: Application) {
    for url in [
        "/admin/parcels/hanoi/actions/stamp",
        "/admin/parcels/hanoi/actions/stamp.stamp-instead",
        "/admin/parcels/bulk-actions/stamp",
        "/admin/desk/actions/stamp",
        "/admin/user-menu/actions/stamp",
    ] {
        let change = |field: &str, user: &User| {
            app.post(format!("{url}/form-state"))
                .json(json!({ "field": field, "state": { "carrier": "VNP", "number": "" } }))
                .acting_as(user)
        };
        // The number is empty, which only a run or Precognition validates.
        change("carrier", &EDITOR)
            .await
            .assert_ok()
            .assert_header_missing("set-cookie")
            .assert_exact_json(json!({ "state": { "number": "VNP-1" } }));
        change("carrier", &WRITER).await.assert_forbidden();
        change("number", &EDITOR).await.assert_not_found();
    }
    for url in [
        "/admin/parcels/hanoi/actions/unknown",
        "/admin/parcels/saigon/actions/stamp",
        "/admin/parcels/actions/stamp",
        "/admin/parcels/bulk-actions/unknown",
        "/admin/desk/actions/unknown",
        "/admin/user-menu/actions/unknown",
    ] {
        app.post(format!("{url}/form-state"))
            .json(json!({ "field": "carrier", "state": { "carrier": "VNP" } }))
            .acting_as(&EDITOR)
            .await
            .assert_not_found();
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
