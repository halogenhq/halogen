//! `Panel::resources_with`, which no resource of the reference app uses until P66's Translatable
//! does: a plugin adds a header, a record and a bulk action and a column to every resource of the
//! panel, and each resource's policy decides who sees and runs each action.

use std::collections::BTreeMap;
use std::sync::Mutex;

use halogen::action::{PanelBulkAction, PanelRecordAction, PanelResourceAction};
use halogen::form::{Form, TextInput};
use halogen::store::{Capability, RecordStore};
use halogen::table::{SourcePage, SourceQuery, Table, TableSource, TextColumn};
use halogen::testing::prelude::*;
use halogen::{
    Action, ActionDefinition, ActionResult, Admin, Panel, PanelColumn, Plugin, Renderer, ResourceAbility,
    ResourceIdentity, Row, any_user, schema,
};
use laravel::auth::{Authenticatable, UserProvider};
use laravel::embed::Embedded;
use laravel::hash::PasswordHash;
use laravel::testing::prelude::*;
use serde::Serialize;
use serde_json::{Value, json};

#[path = "support/renderer/mod.rs"]
mod renderer;

use renderer::Fixture;

#[derive(Clone, Serialize)]
pub struct User {
    id: i64,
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

const EDITOR: User = User { id: 1 };

/// A note, whose text is its key.
#[derive(Debug, Clone, PartialEq, Serialize, Row)]
pub struct Note {
    #[row(key)]
    text: String,
}

/// The notes, two of them.
#[derive(Default)]
pub struct Notes;

impl TableSource<User> for Notes {
    type Row = Note;

    const SORTABLE: &'static [&'static str] = &[];

    async fn records(&self, _query: &SourceQuery, _user: &User) -> laravel::Result<SourcePage<Note>> {
        Ok(SourcePage {
            rows: ["first", "second"].map(|text| Note { text: text.to_owned() }).to_vec(),
            total: Some(2),
        })
    }
}

impl RecordStore<User> for Notes {
    const CAPABILITIES: &'static [Capability] = &[Capability::Find];

    async fn find(&self, key: &str, _user: &User) -> laravel::Result<Option<Note>> {
        Ok(["first", "second"]
            .contains(&key)
            .then(|| Note { text: key.to_owned() }))
    }
}

/// Lets everyone list the drafts and write one.
pub struct DraftPolicy;

impl DraftPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn view(_user: &User, _note: &Note) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        true
    }

    pub fn update(_user: &User, _note: &Note) -> bool {
        true
    }

    pub fn delete(_user: &User, _note: &Note) -> bool {
        false
    }
}

/// Lets everyone list the archive, and nobody write in it.
pub struct ArchivePolicy;

impl ArchivePolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn view(_user: &User, _note: &Note) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        false
    }

    pub fn update(_user: &User, _note: &Note) -> bool {
        false
    }

    pub fn delete(_user: &User, _note: &Note) -> bool {
        false
    }
}

#[halogen::resource(store = Notes, policy = DraftPolicy, user = User, slug = "drafts", without_create_page, without_edit_page)]
impl DraftResource {
    fn form(form: Form<Note>) -> Form<Note> {
        form.components((TextInput::new(Note::text),))
    }

    fn table(table: Table<Note>) -> Table<Note> {
        table.columns((TextColumn::new(Note::text),))
    }
}

#[halogen::resource(store = Notes, policy = ArchivePolicy, user = User, slug = "archive", without_create_page, without_edit_page)]
impl ArchiveResource {
    fn form(form: Form<Note>) -> Form<Note> {
        form.components((TextInput::new(Note::text),))
    }

    fn table(table: Table<Note>) -> Table<Note> {
        table.columns((TextColumn::new(Note::text),))
    }
}

/// The resources that `Import` ran on.
static IMPORTED: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// Imports notes into any resource, for a user whom its policy lets create one.
#[derive(Action)]
pub struct Import;

impl PanelResourceAction<User> for Import {
    type Input = ();

    const ABILITY: ResourceAbility = ResourceAbility::Create;

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition.label("Import notes").icon(schema::Icon::Upload)
    }

    async fn handle(_user: &User, resource: &dyn ResourceIdentity<User>, _input: ()) -> laravel::Result<ActionResult> {
        IMPORTED.lock().unwrap().push(resource.slug().to_owned());
        Ok(ActionResult::success("Imported."))
    }
}

/// The records that `Pin` ran on, as `slug/key`.
static PINNED: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// Pins a record of any resource, for a user whom its policy lets update it.
#[derive(Action)]
pub struct Pin;

impl PanelRecordAction<User> for Pin {
    type Input = ();

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition.icon(schema::Icon::Pin)
    }

    async fn handle(
        _user: &User,
        resource: &dyn ResourceIdentity<User>,
        key: &str,
        _input: (),
    ) -> laravel::Result<ActionResult> {
        PINNED.lock().unwrap().push(format!("{}/{key}", resource.slug()));
        Ok(ActionResult::success("Pinned."))
    }
}

/// The records that `Star` ran on, as `slug/key`.
static STARRED: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// Stars the selected records of any resource, those its policy lets the user update.
#[derive(Action)]
pub struct Star;

impl PanelBulkAction<User> for Star {
    type Input = ();

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition.icon(schema::Icon::Star)
    }

    async fn handle(
        _user: &User,
        resource: &dyn ResourceIdentity<User>,
        key: &str,
        _input: &(),
    ) -> laravel::Result<bool> {
        STARRED.lock().unwrap().push(format!("{}/{key}", resource.slug()));
        Ok(true)
    }
}

/// How long each note is, by its key.
async fn lengths(_slug: &str, keys: &[String], _user: Option<&User>) -> laravel::Result<BTreeMap<String, Value>> {
    Ok(keys.iter().map(|key| (key.clone(), json!(key.len()))).collect())
}

/// A plugin that adds the import, the pin, the star and the notes' lengths to every resource of the
/// panel.
#[derive(Default)]
struct NotesPlugin;

impl Plugin<User> for NotesPlugin {
    const ID: &'static str = "notes";
    const SCHEMA: u32 = schema::VERSION;
    type Config = ();

    fn register(&self, panel: Panel<User, Admin>, _config: &()) -> Panel<User, Admin> {
        panel.resources_with(|_resource, additions| {
            additions
                .add_header_action::<Import>()
                .add_record_action::<Pin>()
                .add_bulk_action::<Star>()
                .add_column(PanelColumn::new("length", lengths).label("Length"))
        })
    }
}

fn panel() -> Panel<User> {
    Panel::new(any_user::<User>)
        .renderer::<Fixture>()
        .resource::<DraftResource>()
        .resource::<ArchiveResource>()
        .plugin::<NotesPlugin>()
}

fn create() -> Application {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_services(|app| {
            app.instance(Users);
            app.instance(Notes);
        })
        .with_auth(|auth, _| {
            auth.session::<Users>();
        })
        .with_providers(|providers| {
            providers.add(panel());
        })
        .create()
}

#[test]
fn the_panel_boots_with_the_plugins_additions() {
    assert_panel_boots(&panel());
}

/// The names in `items`, a list of actions' schemas or of names.
fn names(items: Option<&Value>) -> Vec<&str> {
    items
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|item| item.get("name").unwrap_or(item).as_str())
        .collect()
}

/// A plugin that adds a column of the name of one that the resources list.
#[derive(Default)]
struct ClashingPlugin;

impl Plugin<User> for ClashingPlugin {
    const ID: &'static str = "clashing";
    const SCHEMA: u32 = schema::VERSION;
    type Config = ();

    fn register(&self, panel: Panel<User, Admin>, _config: &()) -> Panel<User, Admin> {
        panel.resources_with(|_resource, additions| additions.add_column(PanelColumn::new("text", lengths)))
    }
}

#[test]
#[should_panic(expected = "adds the column `text` to the resource `drafts`, which has a column of that name")]
fn the_boot_refuses_an_addition_whose_name_a_resource_uses() {
    assert_panel_boots(&panel().plugin::<ClashingPlugin>());
}

#[laravel::test(app = create)]
async fn a_plugins_header_action_shows_on_each_resource_whose_policy_allows_it(app: Application) {
    let drafts = app
        .halogen()
        .index::<DraftResource>()
        .acting_as(&EDITOR)
        .await
        .assert_ok()
        .assert_halogen();
    drafts
        .equals("headerActions.0.name", "import")
        .equals("headerActions.0.label", "Import notes")
        .equals("headerActions.0.isResourceAction", true)
        .equals("resource.table.columns.1.name", "length")
        .equals("records.data.0.length", 5);
    assert!(drafts.prop("actionStates.import").is_some());

    let archive = app
        .halogen()
        .index::<ArchiveResource>()
        .acting_as(&EDITOR)
        .await
        .assert_ok()
        .assert_halogen();
    archive
        .missing("headerActions.0")
        .missing("actionStates.import")
        .equals("resource.table.columns.1.name", "length");

    app.post("/admin/drafts/actions/import")
        .json(json!({}))
        .acting_as(&EDITOR)
        .await
        .assert_redirect();
    app.post("/admin/archive/actions/import")
        .json(json!({}))
        .acting_as(&EDITOR)
        .await
        .assert_forbidden();
    assert_eq!(*IMPORTED.lock().unwrap(), ["drafts"]);
}

#[laravel::test(app = create)]
async fn a_plugins_record_action_shows_on_each_record_whose_policy_allows_it(app: Application) {
    let drafts = app
        .halogen()
        .index::<DraftResource>()
        .acting_as(&EDITOR)
        .await
        .assert_ok()
        .assert_halogen();
    assert!(names(drafts.prop("resource.table.recordActions")).contains(&"pin"));
    drafts.has("recordActions.first.pin");
    app.halogen()
        .index::<ArchiveResource>()
        .acting_as(&EDITOR)
        .await
        .assert_ok()
        .assert_halogen()
        .missing("recordActions.first.pin");

    app.post("/admin/drafts/first/actions/pin")
        .json(json!({}))
        .acting_as(&EDITOR)
        .await
        .assert_redirect();
    app.post("/admin/archive/first/actions/pin")
        .json(json!({}))
        .acting_as(&EDITOR)
        .await
        .assert_forbidden();
    assert_eq!(*PINNED.lock().unwrap(), ["drafts/first"]);
}

#[laravel::test(app = create)]
async fn a_plugins_bulk_action_runs_on_the_selected_records_whose_policy_allows_it(app: Application) {
    let drafts = app
        .halogen()
        .index::<DraftResource>()
        .acting_as(&EDITOR)
        .await
        .assert_ok()
        .assert_halogen();
    assert!(names(drafts.prop("resource.table.toolbarActions")).contains(&"star"));
    assert!(names(drafts.prop("bulkActions.first")).contains(&"star"));
    app.halogen()
        .index::<ArchiveResource>()
        .acting_as(&EDITOR)
        .await
        .assert_ok()
        .assert_halogen()
        .missing("bulkActions.first");

    for slug in ["drafts", "archive"] {
        app.post(format!("/admin/{slug}/bulk-actions/star"))
            .json(json!({ "keys": ["first", "second"] }))
            .acting_as(&EDITOR)
            .await
            .assert_redirect();
    }
    assert_eq!(*STARRED.lock().unwrap(), ["drafts/first", "drafts/second"]);
}
