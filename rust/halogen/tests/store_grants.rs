//! `Panel::authorize_with` over a resource on a record store: what a hook answers holds on each of its
//! pages, its writes and its built-in actions, over the HTTP API and the MCP server, as on a model's
//! resource, and `Panel::abilities` lists what its policy decides.

use std::sync::Mutex;

use halogen::action::{Actions, DeleteAction};
use halogen::ai::{Mcp, Scope, Tool};
use halogen::api::{Api, ApiAccess};
use halogen::form::{Form, FormData, TextInput};
use halogen::store::{Capability, RecordStore, Stored};
use halogen::table::{SourcePage, SourceQuery, Table, TableSource, TextColumn};
use halogen::testing::prelude::*;
use halogen::{Panel, PolicyAbility, Row, any_user};
use laravel::auth::Access;
use laravel::testing::prelude::*;
use serde::Serialize;
use serde_json::json;

pub mod support;

use support::User;
use support::access_tokens::AccessTokens;
use support::renderer::Fixture;

/// A user whom the hook denies what the policy lets everyone do.
const DENIED: User = User::new(7, "Ada");
/// A user whom the hook leaves to the policy.
const DECIDED_BY_POLICY: User = User::new(8, "Bob");
/// A user whom the policy refuses.
const REFUSED: User = User::new(9, "Cy");
/// A user whom the policy lets read alone, and tells so.
const READER: User = User::new(10, "Di");
/// A user whom the policy hides the create page from.
const UNAWARE: User = User::new(11, "Ed");

#[derive(Debug, Clone, PartialEq, Serialize, Row)]
pub struct Note {
    #[row(key)]
    name: String,
    text: String,
}

/// Notes in memory, behind none of the application's tables.
pub struct Shelf(Mutex<Vec<Note>>);

impl Shelf {
    fn notes(&self) -> Vec<Note> {
        self.0.lock().unwrap().clone()
    }
}

fn welcome() -> Note {
    Note {
        name: "welcome".into(),
        text: "Read me first.".into(),
    }
}

impl TableSource<User> for Shelf {
    type Row = Note;

    const SORTABLE: &'static [&'static str] = &["name"];

    async fn records(&self, _query: &SourceQuery, _user: &User) -> laravel::Result<SourcePage<Note>> {
        let rows = self.notes();
        Ok(SourcePage {
            total: Some(rows.len() as u64),
            rows,
        })
    }
}

impl RecordStore<User> for Shelf {
    const CAPABILITIES: &'static [Capability] = &[
        Capability::Find,
        Capability::Create,
        Capability::Update,
        Capability::Delete,
    ];

    async fn find(&self, key: &str, _user: &User) -> laravel::Result<Option<Note>> {
        Ok(self.notes().into_iter().find(|note| note.name == key))
    }

    async fn create(&self, data: FormData<Note>, _user: &User) -> laravel::Result<Note> {
        let note = Note {
            name: "another".into(),
            text: data.get(Note::text).unwrap_or_default(),
        };
        self.0.lock().unwrap().push(note.clone());
        Ok(note)
    }

    async fn update(
        &self,
        key: &str,
        _version: Option<&str>,
        data: FormData<Note>,
        _user: &User,
    ) -> laravel::Result<Stored<Note>> {
        let mut notes = self.0.lock().unwrap();
        let note = notes.iter_mut().find(|note| note.name == key);
        let note = note.ok_or_else(|| laravel::abort(404))?;
        note.text = data.get(Note::text).unwrap_or_default();
        Ok(Stored::Saved(note.clone()))
    }

    async fn delete(&self, key: &str, _user: &User) -> laravel::Result<()> {
        self.0.lock().unwrap().retain(|note| note.name != key);
        Ok(())
    }
}

/// It lets everyone but `REFUSED`, `READER` and `UNAWARE` do everything, so any other refusal is the hook's.
pub struct NotePolicy;

impl NotePolicy {
    pub fn view_any(user: &User) -> bool {
        user.id != REFUSED.id
    }

    pub fn view(_user: &User, _note: &Note) -> bool {
        true
    }

    pub fn create(user: &User) -> Access {
        if user.id == READER.id {
            return Access::deny("Only writers add notes.");
        }
        if user.id == UNAWARE.id {
            return Access::deny_as_not_found();
        }
        Access::from(user.id != REFUSED.id)
    }

    pub fn update(user: &User, _note: &Note) -> bool {
        ![REFUSED.id, READER.id].contains(&user.id)
    }

    pub fn delete(_user: &User, _note: &Note) -> bool {
        true
    }
}

#[halogen::resource(store = Shelf, policy = NotePolicy, user = User, slug = "notes", without_version_check)]
impl halogen::StoreHooks for NoteResource {
    fn form(form: Form<Note>) -> Form<Note> {
        form.components((TextInput::new(Note::text).required(),))
    }

    fn table(table: Table<Note>) -> Table<Note> {
        table.columns((TextColumn::new(Note::name), TextColumn::new(Note::text)))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<DeleteAction>()
    }

    fn api() -> ApiAccess<Self> {
        ApiAccess::read()
    }
}

#[halogen::resource(store = Shelf, policy = NotePolicy, user = User, slug = "quick-notes", simple, without_version_check)]
impl halogen::StoreHooks for QuickNoteResource {
    fn form(form: Form<Note>) -> Form<Note> {
        form.components((TextInput::new(Note::text).required(),))
    }

    fn table(table: Table<Note>) -> Table<Note> {
        table.columns((TextColumn::new(Note::name),))
    }
}

/// A roles plugin's hook: the user's roles have none of the policy's abilities.
async fn denies_the_notes(user: &User, ability: PolicyAbility) -> laravel::Result<Option<bool>> {
    Ok((user.id == DENIED.id && ability.owner() == "NotePolicy").then_some(false))
}

fn panel() -> Panel<User> {
    Panel::new(any_user::<User>)
        .renderer::<Fixture>()
        .resource::<NoteResource>()
        .resources_with(|_, additions| additions.open_to_ai())
        .access_tokens::<AccessTokens>()
        .api(Api::new())
        .mcp(Mcp::new())
        .authorize_with(denies_the_notes)
}

fn application(panel: Panel<User>, debug: &str) -> Application {
    support::configure(panel)
        .with_env("APP_DEBUG", debug)
        .with_services(|app| {
            app.instance(Shelf(Mutex::new(vec![welcome()])));
        })
        .create()
}

fn create() -> Application {
    application(panel(), "false")
}

fn create_in_debug() -> Application {
    application(panel().resource::<QuickNoteResource>(), "true")
}

#[laravel::test(app = create_in_debug)]
async fn in_debug_a_refusals_page_names_the_policy_to_check(app: Application) {
    for (path, method) in [
        ("/admin/notes", "NotePolicy::view_any"),
        ("/admin/notes/create", "NotePolicy::create"),
        ("/admin/notes/welcome/edit", "NotePolicy::update"),
    ] {
        let page = app.get(path).acting_as(&REFUSED).await;
        page.assert_forbidden();
        page.assert_halogen().equals("denial.policyMethod", method);
        // The hook refuses before the policy, whose method is still the one to check.
        let page = app.get(path).acting_as(&DENIED).await;
        page.assert_forbidden();
        page.assert_halogen().equals("denial.policyMethod", method);
    }
    let page = app.get("/admin/notes").acting_as(&REFUSED).await;
    page.assert_halogen().equals("denial.label", "Notes");
}

#[laravel::test(app = create_in_debug)]
async fn a_refused_create_keeps_the_policys_answer(app: Application) {
    let page = app.get("/admin/notes/create").acting_as(&READER).await;
    page.assert_forbidden();
    page.assert_halogen()
        .equals("error.message", "Only writers add notes.")
        .equals("denial.policyMethod", "NotePolicy::create");
    let page = app.get("/admin/notes/create").acting_as(&UNAWARE).await;
    page.assert_not_found();
    page.assert_halogen().missing("denial");
}

#[laravel::test(app = create_in_debug)]
async fn a_simple_resources_modals_name_the_policy_as_its_pages_would(app: Application) {
    for (query, method) in [
        ("create=1", "NotePolicy::create"),
        ("edit=welcome", "NotePolicy::update"),
    ] {
        let page = app.get(format!("/admin/quick-notes?{query}")).acting_as(&READER).await;
        page.assert_forbidden();
        page.assert_halogen().equals("denial.policyMethod", method);
    }
}

#[laravel::test(app = create)]
async fn without_debug_a_refusals_page_names_no_policy(app: Application) {
    let page = app.get("/admin/notes").acting_as(&REFUSED).await;
    page.assert_forbidden();
    page.assert_halogen().missing("denial");
}

#[laravel::test(app = create)]
async fn a_denial_closes_every_page_of_a_stores_resource(app: Application) {
    for path in [
        "/admin/notes",
        "/admin/notes/create",
        "/admin/notes/welcome",
        "/admin/notes/welcome/edit",
    ] {
        app.get(path).acting_as(&DECIDED_BY_POLICY).await.assert_ok();
        app.get(path).acting_as(&DENIED).await.assert_status(403);
    }
}

#[laravel::test(app = create)]
async fn a_denial_stops_every_write_of_a_stores_resource(app: Application) {
    let text = || FormData::new().set(Note::text, "Scribbled over.");
    let panel = app.halogen();
    let notes = async || app.resolve::<Shelf>().await.notes();
    let create = || panel.store::<NoteResource>(text());
    let update = || panel.update::<NoteResource>("welcome", text());
    let delete = || panel.call_action::<NoteResource, DeleteAction>("welcome", ());
    // A refused save leads back to its form with a toast, and a refused action's run answers for itself.
    for save in [create(), update()] {
        save.acting_as(&DENIED).await.assert_redirect_to("/");
        assert_eq!(notes().await, [welcome()]);
    }
    delete().acting_as(&DENIED).await.assert_forbidden();
    assert_eq!(notes().await, [welcome()]);

    create().acting_as(&DECIDED_BY_POLICY).await.assert_redirect();
    assert_eq!(notes().await.len(), 2);
    update().acting_as(&DECIDED_BY_POLICY).await.assert_redirect();
    assert_eq!(notes().await[0].text, "Scribbled over.");
    delete().acting_as(&DECIDED_BY_POLICY).await.assert_redirect();
    assert_eq!(notes().await.len(), 1);
}

#[laravel::test(app = create)]
async fn a_denial_keeps_a_stores_records_from_the_users_programs(app: Application) {
    for (user, is_allowed) in [(&DECIDED_BY_POLICY, true), (&DENIED, false)] {
        let script = app.halogen().api(user).scopes([Scope::Read]);
        let listed = script.index::<NoteResource>().await;
        let read = script.get::<NoteResource>("welcome").await;
        let client = app.halogen().mcp(user).scopes([Scope::Read]);
        let records = client.tool(Tool::ListRecords, json!({ "resource": "notes" })).await;
        let record = client
            .tool(Tool::GetRecord, json!({ "resource": "notes", "key": "welcome" }))
            .await;
        if is_allowed {
            listed.assert_ok();
            read.assert_ok();
            records.assert_ok();
            record.assert_ok();
        } else {
            listed.assert_status(403);
            read.assert_status(403);
            records.assert_tool_error("forbidden");
            record.assert_tool_error("forbidden");
        }
    }
}

#[laravel::test(app = create)]
async fn the_panel_lists_what_a_stores_policy_decides(_app: Application) {
    let panel = laravel::resolve::<Panel<User>>().await.unwrap();
    let mut listed = panel.abilities();
    listed.retain(|listed| listed.ability().owner() == "NotePolicy");
    let mut names: Vec<_> = listed.iter().map(|listed| listed.ability().method()).collect();
    names.sort_unstable();
    assert_eq!(names, ["create", "delete", "update", "view", "view_any"]);
    for listed in listed.iter().filter(|listed| !listed.ability().takes_record()) {
        assert_eq!(panel.allows(&DENIED, listed).await.unwrap(), Some(false), "{listed:?}");
        assert_eq!(
            panel.allows(&DECIDED_BY_POLICY, listed).await.unwrap(),
            Some(true),
            "{listed:?}"
        );
    }
}
