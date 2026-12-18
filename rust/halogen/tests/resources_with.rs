//! `Panel::resources_with`, which no resource of the reference app uses until P66's Translatable
//! and Roles and permissions do: a plugin adds header, record, record page header and bulk actions,
//! a column and a filter to every resource of the panel, and each resource's policy decides who sees
//! and runs each action, through the ability that the action names alone. An added action reports
//! what it changed beyond the record's columns, which the record's event carries.

use std::collections::BTreeMap;
use std::sync::Mutex;

use halogen::action::{self, Fail, PanelBulkAction, PanelRecordAction, PanelResourceAction};
use halogen::events::{ActionChange, ActionRan, BulkActionRan};
use halogen::form::{Form, FormData, TextInput};
use halogen::store::{Capability, RecordStore, Stored};
use halogen::table::{SelectFilter, SourcePage, SourceQuery, Table, TableSource, TextColumn};
use halogen::testing::prelude::*;
use halogen::testing::{assert_panel_boots, assert_write_event};
use halogen::{
    Action, ActionDefinition, ActionResult, Admin, Notification, Panel, PanelColumn, PanelFilter, Plugin,
    RecordAbility, ResourceAbility, ResourceIdentity, Row, Status, any_user, schema,
};
use laravel::db::{self, Builder};
use laravel::event;
use laravel::model::model;
use laravel::testing::prelude::*;
use serde::Serialize;
use serde_json::{Value, json};

pub mod support;

use support::renderer::Fixture;
use support::{EDITOR, User};

/// The editor of the panel whose writes run in transactions.
const DESK_EDITOR: User = User::new(2, "Bao");

/// A note, whose text is its key.
#[derive(Debug, Clone, PartialEq, Serialize, Row)]
pub struct Note {
    #[row(key)]
    text: String,
}

/// The notes, two of them, in the order of their text.
#[derive(Default)]
pub struct Notes;

impl TableSource<User> for Notes {
    type Row = Note;

    const SORTABLE: &'static [&'static str] = &["text"];

    async fn records(&self, _query: &SourceQuery, _user: &User) -> laravel::Result<SourcePage<Note>> {
        Ok(SourcePage {
            rows: ["first", "second"].map(|text| Note { text: text.to_owned() }).to_vec(),
            total: Some(2),
        })
    }
}

impl RecordStore<User> for Notes {
    const CAPABILITIES: &'static [Capability] = &[
        Capability::Find,
        Capability::Create,
        Capability::Update,
        Capability::Delete,
    ];

    async fn find(&self, key: &str, _user: &User) -> laravel::Result<Option<Note>> {
        Ok(["first", "second"]
            .contains(&key)
            .then(|| Note { text: key.to_owned() }))
    }

    async fn create(&self, data: FormData<Note>, _user: &User) -> laravel::Result<Note> {
        Ok(Note {
            text: data.get(Note::text).unwrap_or_default(),
        })
    }

    async fn update(
        &self,
        key: &str,
        _version: Option<&str>,
        _data: FormData<Note>,
        user: &User,
    ) -> laravel::Result<Stored<Note>> {
        let note = self.find(key, user).await?.ok_or_else(|| laravel::abort(404))?;
        Ok(Stored::Saved(note))
    }

    async fn delete(&self, _key: &str, _user: &User) -> laravel::Result<()> {
        Ok(())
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

/// Lets everyone list the shredder's notes and delete them, and nobody view or update one.
pub struct ShredderPolicy;

impl ShredderPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn view(_user: &User, _note: &Note) -> bool {
        false
    }

    pub fn create(_user: &User) -> bool {
        false
    }

    pub fn update(_user: &User, _note: &Note) -> bool {
        false
    }

    pub fn delete(_user: &User, _note: &Note) -> bool {
        true
    }
}

#[halogen::resource(store = Notes, policy = DraftPolicy, user = User, slug = "drafts")]
impl halogen::StoreHooks for DraftResource {
    fn form(form: Form<Note>) -> Form<Note> {
        form.components((TextInput::new(Note::text),))
    }

    fn table(table: Table<Note>) -> Table<Note> {
        table.columns((TextColumn::new(Note::text),))
    }
}

#[halogen::resource(store = Notes, policy = ArchivePolicy, user = User, slug = "archive", without_create_page)]
impl halogen::StoreHooks for ArchiveResource {
    fn form(form: Form<Note>) -> Form<Note> {
        form.components((TextInput::new(Note::text),))
    }

    fn table(table: Table<Note>) -> Table<Note> {
        table.columns((TextColumn::new(Note::text),))
    }
}

#[halogen::resource(store = Notes, policy = ShredderPolicy, user = User, slug = "shredder", without_create_page, without_edit_page)]
impl halogen::StoreHooks for ShredderResource {
    fn form(form: Form<Note>) -> Form<Note> {
        form.components((TextInput::new(Note::text),))
    }

    fn table(table: Table<Note>) -> Table<Note> {
        table.columns((TextColumn::new(Note::text),))
    }
}

/// The resources that `ImportNotes` ran on.
static IMPORTED_NOTES: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// Imports notes into any resource, for a user whom its policy lets create one.
#[derive(Action)]
pub struct ImportNotes;

impl PanelResourceAction<User> for ImportNotes {
    type Input = ();

    const ABILITY: ResourceAbility = ResourceAbility::Create;

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition.label("Import notes").icon(schema::Icon::Upload)
    }

    async fn handle(_user: &User, resource: &dyn ResourceIdentity<User>, _input: ()) -> laravel::Result<ActionResult> {
        IMPORTED_NOTES.lock().unwrap().push(resource.slug().to_owned());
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

/// The records that `Proofread` ran on, as `slug/key`.
static PROOFREAD: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// Proofreads a record of any resource from the header of its edit and View pages, for a user whom
/// its policy lets update it.
#[derive(Action)]
pub struct Proofread;

impl PanelRecordAction<User> for Proofread {
    type Input = ();

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition.icon(schema::Icon::SpellCheck)
    }

    async fn handle(
        _user: &User,
        resource: &dyn ResourceIdentity<User>,
        key: &str,
        _input: (),
    ) -> laravel::Result<ActionResult> {
        PROOFREAD.lock().unwrap().push(format!("{}/{key}", resource.slug()));
        Ok(ActionResult::success("Proofread."))
    }
}

/// The records that `Discard` and `DiscardSelected` ran on, as `user:slug/key`.
static DISCARDED: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// Discards a record of any resource, for a user whom its policy lets delete it and who confirmed
/// their password recently.
#[derive(Action)]
pub struct Discard;

impl PanelRecordAction<User> for Discard {
    type Input = ();

    const ABILITY: RecordAbility = RecordAbility::Delete;

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition.icon(schema::Icon::Trash).requires_password_confirmation()
    }

    async fn handle(
        user: &User,
        resource: &dyn ResourceIdentity<User>,
        key: &str,
        _input: (),
    ) -> laravel::Result<ActionResult> {
        DISCARDED
            .lock()
            .unwrap()
            .push(format!("{}:{}/{key}", user.id, resource.slug()));
        Ok(ActionResult::success("Discarded."))
    }
}

/// Discards the selected records of any resource, for a user whom its policy lets delete them and
/// who confirmed their password recently. The second note is kept for good.
#[derive(Action)]
pub struct DiscardSelected;

impl PanelBulkAction<User> for DiscardSelected {
    type Input = ();

    const ABILITY: RecordAbility = RecordAbility::Delete;

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition.icon(schema::Icon::Trash).requires_password_confirmation()
    }

    async fn handle(
        user: &User,
        resource: &dyn ResourceIdentity<User>,
        key: &str,
        _input: &(),
    ) -> laravel::Result<bool> {
        if key == "second" {
            return Err(Fail("the second note is kept".to_owned()).into());
        }
        DISCARDED
            .lock()
            .unwrap()
            .push(format!("{}:{}/{key}", user.id, resource.slug()));
        Ok(true)
    }
}

/// Shreds the selected records of any resource, every one or none.
#[derive(Action)]
pub struct ShredSelected;

impl PanelBulkAction<User> for ShredSelected {
    type Input = ();

    const ABILITY: RecordAbility = RecordAbility::Delete;

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition.icon(schema::Icon::Trash).atomic()
    }

    async fn handle(
        user: &User,
        resource: &dyn ResourceIdentity<User>,
        key: &str,
        _input: &(),
    ) -> laravel::Result<bool> {
        DISCARDED
            .lock()
            .unwrap()
            .push(format!("{}:{}/{key}", user.id, resource.slug()));
        Ok(true)
    }
}

/// How long each note is, by its key.
async fn lengths(_slug: &str, keys: &[String], _user: Option<&User>) -> laravel::Result<BTreeMap<String, Value>> {
    Ok(keys.iter().map(|key| (key.clone(), json!(key.len()))).collect())
}

/// A plugin that adds the import, the pin, the star, the discards and the notes' lengths to every
/// resource of the panel.
#[derive(Default)]
struct NotesPlugin;

impl Plugin<User> for NotesPlugin {
    const ID: &'static str = "notes";
    const SCHEMA: u32 = schema::VERSION;
    type Config = ();

    fn register(&self, panel: Panel<User, Admin>, _config: &()) -> Panel<User, Admin> {
        panel.resources_with(|_resource, additions| {
            additions
                .add_header_action::<ImportNotes>()
                .add_record_action::<Pin>()
                .add_record_action::<Discard>()
                .add_record_header_action::<Proofread>()
                .add_bulk_action::<Star>()
                .add_bulk_action::<DiscardSelected>()
                .add_bulk_action::<ShredSelected>()
                .add_column(PanelColumn::new("length", lengths).label("Length"))
        })
    }
}

fn panel() -> Panel<User> {
    Panel::new(any_user::<User>)
        .renderer::<Fixture>()
        .resource::<DraftResource>()
        .resource::<ArchiveResource>()
        .resource::<ShredderResource>()
        .plugin::<NotesPlugin>()
}

fn create() -> Application {
    application(panel())
}

/// The application of the panel whose writes run in transactions.
fn create_with_transactions() -> Application {
    application(panel().database_transactions())
}

fn application(panel: Panel<User>) -> Application {
    support::configure(panel)
        .with_services(|app| {
            app.instance(Notes);
        })
        .create()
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
        .equals("headerActions.0.name", "import-notes")
        .equals("headerActions.0.label", "Import notes")
        .equals("headerActions.0.resourceAction", true)
        .equals("resource.table.columns.1.name", "length")
        .equals("records.data.0.length", 5);
    assert!(drafts.prop("actionStates.import-notes").is_some());

    let archive = app
        .halogen()
        .index::<ArchiveResource>()
        .acting_as(&EDITOR)
        .await
        .assert_ok()
        .assert_halogen();
    archive
        .missing("headerActions.0")
        .missing("actionStates.import-notes")
        .equals("resource.table.columns.1.name", "length");

    app.post("/admin/drafts/actions/import-notes")
        .json(json!({}))
        .acting_as(&EDITOR)
        .await
        .assert_redirect();
    app.post("/admin/archive/actions/import-notes")
        .json(json!({}))
        .acting_as(&EDITOR)
        .await
        .assert_forbidden();
    assert_eq!(*IMPORTED_NOTES.lock().unwrap(), ["drafts"]);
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
async fn a_plugins_record_page_header_action_shows_on_each_record_page_whose_policy_allows_it(app: Application) {
    let draft = app
        .halogen()
        .edit::<DraftResource>("first")
        .acting_as(&EDITOR)
        .await
        .assert_ok()
        .assert_halogen();
    assert!(names(draft.prop("headerActions")).contains(&"proofread"));
    draft.has("actionStates.proofread");
    let drafts = app
        .halogen()
        .index::<DraftResource>()
        .acting_as(&EDITOR)
        .await
        .assert_ok()
        .assert_halogen();
    assert!(!names(drafts.prop("resource.table.recordActions")).contains(&"proofread"));
    let archived = app
        .halogen()
        .show::<ArchiveResource>("first")
        .acting_as(&EDITOR)
        .await
        .assert_ok()
        .assert_halogen();
    assert!(!names(archived.prop("headerActions")).contains(&"proofread"));

    app.post("/admin/drafts/first/actions/proofread")
        .json(json!({}))
        .acting_as(&EDITOR)
        .await
        .assert_redirect();
    app.post("/admin/archive/first/actions/proofread")
        .json(json!({}))
        .acting_as(&EDITOR)
        .await
        .assert_forbidden();
    assert_eq!(*PROOFREAD.lock().unwrap(), ["drafts/first"]);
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

/// What `user` discarded, as `slug/key`.
fn discarded_by(user: &User) -> Vec<String> {
    let prefix = format!("{}:", user.id);
    DISCARDED
        .lock()
        .unwrap()
        .iter()
        .filter_map(|entry| entry.strip_prefix(&prefix).map(str::to_owned))
        .collect()
}

/// The shredder's policy lets `user` delete its notes, and neither view nor update one: the
/// discards, which need `delete` alone, show and run once `user` confirmed their password, and the
/// shredder, a store with no transaction, refuses to shred every note or none.
async fn discards_with_the_delete_ability_alone(app: &Application, user: &User) {
    let index = app.halogen().index_url::<ShredderResource>();
    let shredder = app
        .halogen()
        .index::<ShredderResource>()
        .acting_as(user)
        .await
        .assert_ok()
        .assert_halogen();
    shredder
        .has("recordActions.first.discard")
        .missing("recordActions.first.pin");
    assert!(names(shredder.prop("bulkActions.first")).contains(&"discard-selected"));

    app.post("/admin/shredder/first/actions/discard")
        .json(json!({}))
        .acting_as(user)
        .await
        .assert_status(423);
    app.post("/admin/shredder/bulk-actions/discard-selected")
        .json(json!({ "keys": ["first", "second"] }))
        .acting_as(user)
        .await
        .assert_status(423);
    assert_eq!(discarded_by(user), Vec::<String>::new());

    app.post("/admin/shredder/first/actions/discard")
        .json(json!({}))
        .acting_as(user)
        .with_password_confirmed(user)
        .await
        .assert_redirect();
    assert_eq!(discarded_by(user), ["shredder/first"]);

    let ran = app
        .post("/admin/shredder/bulk-actions/discard-selected")
        .json(json!({ "keys": ["first", "second"] }))
        .acting_as(user)
        .with_password_confirmed(user)
        .from(&index)
        .await;
    ran.assert_redirect_to(&index);
    app.halogen()
        .index::<ShredderResource>()
        .acting_as(user)
        .with_cookies_from(&ran)
        .await
        .assert_halogen()
        .assert_notification(
            Notification::new("Discard selected: done for 1, skipped 1.")
                .body("1 failed: the second note is kept.")
                .status(Status::Warning),
        );
    assert_eq!(discarded_by(user), ["shredder/first", "shredder/first"]);

    app.post("/admin/shredder/bulk-actions/shred-selected")
        .json(json!({ "keys": ["first", "second"] }))
        .acting_as(user)
        .await
        .assert_status(500);
    assert_eq!(discarded_by(user), ["shredder/first", "shredder/first"]);
}

#[laravel::test(app = create)]
async fn a_plugins_action_needs_only_the_ability_that_it_names(app: Application) {
    discards_with_the_delete_ability_alone(&app, &EDITOR).await;
}

#[laravel::test(app = create_with_transactions)]
async fn a_plugins_action_needs_only_the_ability_that_it_names_in_a_transaction(app: Application) {
    discards_with_the_delete_ability_alone(&app, &DESK_EDITOR).await;
}

/// The record's tags, which the plugin keeps in a table of its own and no column of the record holds.
fn tagged_urgent() -> ActionChange {
    ActionChange::new("tags", "Tags", json!([]), json!(["urgent"]))
}

/// Tags a record of any resource as urgent.
#[derive(Action)]
pub struct TagUrgent;

impl PanelRecordAction<User> for TagUrgent {
    type Input = ();

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition.icon(schema::Icon::Tag)
    }

    async fn handle(
        _user: &User,
        _resource: &dyn ResourceIdentity<User>,
        _key: &str,
        _input: (),
    ) -> laravel::Result<ActionResult> {
        action::changed(tagged_urgent())?;
        Ok(ActionResult::success("Tagged."))
    }
}

/// Tags the selected records of any resource as urgent, each in a run of its own.
#[derive(Action)]
pub struct TagSelectedUrgent;

impl PanelBulkAction<User> for TagSelectedUrgent {
    type Input = ();

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition.icon(schema::Icon::Tag)
    }

    async fn handle(
        _user: &User,
        _resource: &dyn ResourceIdentity<User>,
        _key: &str,
        _input: &(),
    ) -> laravel::Result<bool> {
        action::changed(tagged_urgent())?;
        Ok(true)
    }
}

/// A plugin that adds the tags' actions to every resource of the panel.
#[derive(Default)]
struct TagsPlugin;

impl Plugin<User> for TagsPlugin {
    const ID: &'static str = "tags";
    const SCHEMA: u32 = schema::VERSION;
    type Config = ();

    fn register(&self, panel: Panel<User, Admin>, _config: &()) -> Panel<User, Admin> {
        panel.resources_with(|_resource, additions| {
            additions
                .add_record_action::<TagUrgent>()
                .add_bulk_action::<TagSelectedUrgent>()
        })
    }
}

fn create_with_tags() -> Application {
    application(
        Panel::new(any_user::<User>)
            .renderer::<Fixture>()
            .resource::<DraftResource>()
            .plugin::<TagsPlugin>(),
    )
}

#[laravel::test(app = create_with_tags)]
async fn a_plugins_action_reports_what_it_changed_beyond_the_record(app: Application) {
    let events = event::fake();
    app.post("/admin/drafts/first/actions/tag-urgent")
        .json(json!({}))
        .acting_as(&EDITOR)
        .await
        .assert_redirect();
    assert_write_event::<ActionRan>(&events, |event| {
        event.key == json!("first") && event.changes.is_empty() && event.action_changes == [tagged_urgent()]
    });

    app.post("/admin/drafts/bulk-actions/tag-selected-urgent")
        .json(json!({ "keys": ["first", "second"] }))
        .acting_as(&EDITOR)
        .await
        .assert_redirect();
    let ran = events.dispatched::<BulkActionRan>();
    let reported: Vec<(&Value, &[ActionChange])> = ran
        .iter()
        .map(|event| (&event.key, event.action_changes.as_slice()))
        .collect();
    assert_eq!(
        reported,
        [
            (&json!("first"), [tagged_urgent()].as_slice()),
            (&json!("second"), [tagged_urgent()].as_slice()),
        ],
        "each record's event carries what its own run reported"
    );
}

/// An article, the records of a model resource.
#[model]
pub struct Article {
    pub id: i64,
    pub title: String,
    pub status: String,
}

pub struct ArticlePolicy;

impl ArticlePolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn view(_user: &User, _article: &Article) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        true
    }

    pub fn update(_user: &User, _article: &Article) -> bool {
        true
    }

    pub fn delete(_user: &User, _article: &Article) -> bool {
        false
    }
}

#[halogen::resource(model = Article, policy = ArticlePolicy, user = User)]
impl halogen::ResourceHooks for ArticleResource {
    fn form(form: Form<Article>) -> Form<Article> {
        form.components((TextInput::new(Article::title).required(),))
    }

    fn table(table: Table<Article>) -> Table<Article> {
        table
            .columns((TextColumn::new(Article::title),))
            .filters((SelectFilter::new(Article::status).options([("draft", "Draft")]),))
    }
}

/// The articles of the chosen tags, from the plugin's own table.
fn tagged(_slug: &str, tags: &[String], _user: Option<&User>) -> Builder {
    db::table("article_tags")
        .select(["article_id"])
        .filter(db::col("tag").is_in(tags))
}

/// A plugin that adds to every resource a filter of the name that `filter` gives, offering
/// `options`.
struct FilterPlugin {
    filter: &'static str,
    options: &'static [(&'static str, &'static str)],
}

impl Plugin<User> for FilterPlugin {
    const ID: &'static str = "filter";
    const SCHEMA: u32 = schema::VERSION;
    type Config = ();

    fn register(&self, panel: Panel<User, Admin>, _config: &()) -> Panel<User, Admin> {
        let (name, options) = (self.filter, self.options);
        panel.resources_with(move |_resource, additions| {
            let filter = PanelFilter::new(name, tagged).label("Tagged").multiple();
            additions.add_filter(match options {
                [] => filter,
                options => filter.options(options.iter().copied()),
            })
        })
    }
}

fn filtered(panel: Panel<User>, filter: &'static str, options: &'static [(&'static str, &'static str)]) -> Panel<User> {
    panel.plugin_with(FilterPlugin { filter, options })
}

fn articles() -> Panel<User> {
    Panel::new(any_user::<User>)
        .renderer::<Fixture>()
        .resource::<ArticleResource>()
}

#[test]
fn a_model_resource_takes_a_plugins_filter() {
    assert_panel_boots(&filtered(articles(), "tagged", &[("urgent", "Urgent")]));
}

#[test]
#[should_panic(expected = "adds the filter `status` to the resource `articles`, which has a filter of that name")]
fn the_boot_refuses_a_filter_whose_name_a_resource_uses() {
    assert_panel_boots(&filtered(articles(), "status", &[("urgent", "Urgent")]));
}

#[test]
#[should_panic(expected = "`Panel::resources_with` on `articles`'s `tagged` filter offers no option")]
fn the_boot_refuses_a_filter_without_options() {
    assert_panel_boots(&filtered(articles(), "tagged", &[]));
}

#[test]
#[should_panic(expected = "adds the filter `tagged` to the resource `drafts`, whose store lists its records itself")]
fn the_boot_refuses_a_filter_on_a_record_store() {
    let drafts = Panel::new(any_user::<User>)
        .renderer::<Fixture>()
        .resource::<DraftResource>();
    assert_panel_boots(&filtered(drafts, "tagged", &[("urgent", "Urgent")]));
}
