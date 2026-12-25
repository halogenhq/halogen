//! Where the user of an AI client that takes no form confirms a run: the link to the page of the panel that shows the
//! action, whose address opens its modal. The Forge's agents confirm in a form, but for a publish and a delete.

use halogen::action::{
    Actions, BulkAction, BulkActions, DeleteAction, PageAction, PageActions, PanelAction, ResourceAction,
};
use halogen::ai::{AiAccess, Mcp, Scope, Tool};
use halogen::form::{Form, FormData, TextInput};
use halogen::store::{Capability, RecordStore, Stored};
use halogen::table::{SourcePage, SourceQuery, Table, TableSource, TextColumn};
use halogen::testing::prelude::*;
use halogen::{Action, ActionDefinition, ActionResult, Page, Panel, PanelPage, Row, any_user};
use laravel::auth::Access;
use laravel::testing::prelude::*;
use serde::Serialize;
use serde_json::{Value, json};

pub mod support;

use support::access_tokens::AccessTokens;
use support::renderer::Fixture;
use support::{EDITOR, User};

#[derive(Debug, Clone, PartialEq, Serialize, Row)]
pub struct Note {
    #[row(key)]
    path: String,
}

/// A note under every path, in none of the application's tables.
pub struct Shelf;

impl TableSource<User> for Shelf {
    type Row = Note;

    const SORTABLE: &'static [&'static str] = &["path"];

    async fn records(&self, _query: &SourceQuery, _user: &User) -> laravel::Result<SourcePage<Note>> {
        Ok(SourcePage {
            rows: Vec::new(),
            total: Some(0),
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
        Ok(Some(Note { path: key.to_owned() }))
    }

    async fn create(&self, _data: FormData<Note>, _user: &User) -> laravel::Result<Note> {
        unreachable!("no test creates a note")
    }

    async fn update(
        &self,
        _key: &str,
        _version: Option<&str>,
        _data: FormData<Note>,
        _user: &User,
    ) -> laravel::Result<Stored<Note>> {
        unreachable!("no test saves a note")
    }

    async fn delete(&self, _key: &str, _user: &User) -> laravel::Result<()> {
        unreachable!("no test deletes a note")
    }
}

pub struct NotePolicy;

impl NotePolicy {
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
        true
    }
}

/// An action of a record, shown in one place of the resource each.
macro_rules! record_action {
    ($action:ident) => {
        #[derive(Action)]
        pub struct $action;

        impl Action for $action {
            type Model = Note;
            type User = User;
            type Input = ();

            fn definition(definition: ActionDefinition<Note, ()>) -> ActionDefinition<Note, ()> {
                definition.label(stringify!($action)).destructive()
            }

            async fn authorize(_user: &User, _note: &Note) -> laravel::Result<Access> {
                Ok(Access::allow())
            }

            async fn handle(_note: &mut Note, _user: &User, _input: ()) -> laravel::Result<ActionResult> {
                unreachable!("nothing runs before the user confirms")
            }
        }
    };
}

record_action!(Shred);
record_action!(Sign);
record_action!(Stamp);

/// An action that runs on no record, shown in one place of the resource each.
macro_rules! resource_action {
    ($action:ident) => {
        #[derive(Action)]
        pub struct $action;

        impl ResourceAction<NoteResource> for $action {
            type Input = ();

            fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
                definition.label(stringify!($action)).destructive()
            }

            async fn authorize(_user: &User) -> laravel::Result<Access> {
                Ok(Access::allow())
            }

            async fn handle(_user: &User, _input: ()) -> laravel::Result<ActionResult> {
                unreachable!("nothing runs before the user confirms")
            }
        }
    };
}

resource_action!(Recount);
resource_action!(Reset);

#[derive(Action)]
pub struct ShredSelected;

impl BulkAction for ShredSelected {
    type Model = Note;
    type User = User;
    type Input = ();

    fn definition(definition: ActionDefinition<Note, ()>) -> ActionDefinition<Note, ()> {
        definition.label("Shred").destructive()
    }

    async fn authorize(_user: &User, _note: &Note) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(_note: &mut Note, _user: &User, _input: &()) -> laravel::Result<()> {
        unreachable!("nothing runs before the user confirms")
    }
}

#[halogen::resource(store = Shelf, policy = NotePolicy, user = User, slug = "notes", without_version_check)]
impl halogen::StoreHooks for NoteResource {
    fn form(form: Form<Note>) -> Form<Note> {
        form.components((TextInput::new(Note::path).required(),))
    }

    fn table(table: Table<Note>) -> Table<Note> {
        table.columns((TextColumn::new(Note::path),))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<Shred>()
    }

    fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
        actions.add::<ShredSelected>()
    }

    fn index_header_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add_resource_action::<Recount>()
    }

    fn create_header_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add_resource_action::<Reset>()
    }

    fn edit_header_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<Sign>().add::<DeleteAction>()
    }

    fn view_header_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<Stamp>()
    }

    fn ai() -> AiAccess<Self> {
        AiAccess::read()
            .delete()
            .action::<Shred>()
            .action::<Sign>()
            .action::<Stamp>()
            .action::<Recount>()
            .action::<Reset>()
            .bulk_action::<ShredSelected>()
    }
}

struct DeskPage;

impl PanelPage for DeskPage {
    type User = User;
    const SLUG: &'static str = "desk";

    fn title() -> halogen::i18n::Label {
        "Desk".into()
    }
}

impl Page for DeskPage {
    type Data = ();

    async fn authorize(_user: &User) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    fn components(form: Form<()>) -> Form<()> {
        form
    }

    fn header_actions(actions: PageActions<Self>) -> PageActions<Self> {
        actions.add::<Tidy>()
    }
}

#[derive(Action)]
struct Tidy;

impl PageAction<DeskPage> for Tidy {
    type Input = ();

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition.label("Tidy").destructive()
    }

    async fn authorize(_user: &User) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(_user: &User, _input: ()) -> laravel::Result<ActionResult> {
        unreachable!("nothing runs before the user confirms")
    }
}

/// An action that no page shows.
#[derive(Action)]
struct Rebuild;

impl PanelAction<User> for Rebuild {
    type Input = ();

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition.label("Rebuild").destructive()
    }

    async fn authorize(_user: &User) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(_user: &User, _input: ()) -> laravel::Result<ActionResult> {
        unreachable!("nothing runs before the user confirms")
    }
}

fn serving(panel: Panel<User>) -> Application {
    support::configure(panel)
        .with_services(|app| {
            app.instance(Shelf);
        })
        .create()
}

fn create() -> Application {
    serving(
        Panel::new(any_user::<User>)
            .renderer::<Fixture>()
            .resource::<NoteResource>()
            .page::<DeskPage>()
            .action::<Rebuild>()
            .access_tokens::<AccessTokens>()
            .mcp(Mcp::new().action::<Tidy>().action::<Rebuild>()),
    )
}

fn create_without_ui() -> Application {
    serving(
        Panel::new(any_user::<User>)
            .without_ui()
            .resource::<NoteResource>()
            .access_tokens::<AccessTokens>()
            .mcp(Mcp::new()),
    )
}

fn urls_alone() -> Value {
    json!({ "elicitation": { "url": {} } })
}

fn on_notes(action: &str, keys: &[&str]) -> Value {
    json!({ "resource": "notes", "action": action, "keys": keys })
}

#[laravel::test(app = create)]
async fn each_action_opens_where_the_panel_shows_it(app: Application) {
    let mcp = app
        .halogen()
        .mcp(&EDITOR)
        .scopes([Scope::Read, Scope::Actions, Scope::Delete])
        .capabilities(urls_alone());
    for (arguments, link) in [
        (on_notes("shred", &["a/b"]), "notes?action=shred&record=a%2Fb"),
        (on_notes("sign", &["a/b"]), "notes/a%2Fb/edit?action=sign&record=a%2Fb"),
        (on_notes("stamp", &["a/b"]), "notes/a%2Fb?action=stamp&record=a%2Fb"),
        (
            on_notes("shred-selected", &["a/b", "c"]),
            "notes?action=shred-selected&records%5B%5D=a%2Fb&records%5B%5D=c",
        ),
        (on_notes("recount", &[]), "notes?action=recount"),
        (on_notes("reset", &[]), "notes/create?action=reset"),
        (json!({ "action": "tidy" }), "desk?action=tidy"),
    ] {
        mcp.tool(Tool::RunAction, arguments)
            .await
            .assert_input_required_at(&format!("http://localhost/admin/{link}"));
    }
    mcp.tool(Tool::DeleteRecord, json!({ "resource": "notes", "key": "a/b" }))
        .await
        .assert_input_required_at("http://localhost/admin/notes/a%2Fb/edit?action=delete&record=a%2Fb");
}

#[laravel::test(app = create)]
async fn a_run_that_no_page_can_ask_about_is_refused(app: Application) {
    let mcp = app
        .halogen()
        .mcp(&EDITOR)
        .scopes([Scope::Read, Scope::Actions])
        .capabilities(urls_alone());
    let keys: Vec<String> = (0..=100).map(|key| key.to_string()).collect();
    let keys: Vec<&str> = keys.iter().map(String::as_str).collect();
    mcp.tool(Tool::RunAction, on_notes("shred-selected", &keys[..100]))
        .await
        .assert_input_required_at(&format!(
            "http://localhost/admin/notes?action=shred-selected{}",
            keys[..100]
                .iter()
                .map(|key| format!("&records%5B%5D={key}"))
                .collect::<String>()
        ));
    for arguments in [json!({ "action": "rebuild" }), on_notes("shred-selected", &keys)] {
        mcp.tool(Tool::RunAction, arguments)
            .await
            .assert_tool_error("confirmation_unavailable");
    }
}

#[laravel::test(app = create_without_ui)]
async fn a_panel_without_pages_links_to_none(app: Application) {
    app.halogen()
        .mcp(&EDITOR)
        .scopes([Scope::Read, Scope::Actions])
        .capabilities(urls_alone())
        .tool(Tool::RunAction, on_notes("shred", &["a"]))
        .await
        .assert_tool_error("confirmation_unavailable");
}
