//! What a panel opens to AI: nothing until a resource declares it or the host opens the resource with
//! `ResourceAdditions::open_to_ai`, a plugin's resources only by the host.

use halogen::ai::{AiAccess, Mcp, Tool};
use halogen::form::{Form, TextInput};
use halogen::store::{Capability, RecordStore};
use halogen::table::{SourcePage, SourceQuery, Table, TableSource, TextColumn};
use halogen::testing::assert_panel_boots;
use halogen::testing::prelude::*;
use halogen::{Admin, Panel, Plugin, Row, any_user, schema};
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
    text: String,
    author: String,
}

#[derive(Default)]
pub struct Notes;

impl TableSource<User> for Notes {
    type Row = Note;

    const SORTABLE: &'static [&'static str] = &["text"];

    async fn records(&self, _query: &SourceQuery, _user: &User) -> laravel::Result<SourcePage<Note>> {
        Ok(SourcePage {
            rows: vec![Note {
                text: "first".to_owned(),
                author: "Bao".to_owned(),
            }],
            total: Some(1),
        })
    }
}

impl RecordStore<User> for Notes {
    const CAPABILITIES: &'static [Capability] = &[Capability::Find];

    async fn find(&self, key: &str, _user: &User) -> laravel::Result<Option<Note>> {
        Ok(Some(Note {
            text: key.to_owned(),
            author: "Bao".to_owned(),
        }))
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
        false
    }

    pub fn update(_user: &User, _note: &Note) -> bool {
        false
    }

    pub fn delete(_user: &User, _note: &Note) -> bool {
        false
    }
}

/// A resource over the notes, which opens what `$ai` declares to AI, or declares nothing.
macro_rules! notes {
    ($resource:ident, $slug:literal $(, $ai:expr)?) => {
        #[halogen::resource(
            store = Notes,
            policy = NotePolicy,
            user = User,
            slug = $slug,
            without_create_page,
            without_edit_page
        )]
        impl halogen::StoreHooks for $resource {
            fn form(form: Form<Note>) -> Form<Note> {
                form.components((TextInput::new(Note::text),))
            }

            fn table(table: Table<Note>) -> Table<Note> {
                table.columns((TextColumn::new(Note::text), TextColumn::new(Note::author)))
            }

            $(fn ai() -> AiAccess<Self> {
                $ai
            })?
        }
    };
}

notes!(DraftResource, "drafts");
notes!(IssueResource, "issues", AiAccess::read());
notes!(LedgerResource, "ledger", AiAccess::none());
notes!(BackupResource, "backups");
notes!(TagResource, "tags", AiAccess::read().without_fields([Note::author]));

/// A plugin with a resource that declares nothing and one that offers its reads without the author.
#[derive(Default)]
struct Shelves;

impl Plugin<User> for Shelves {
    const ID: &'static str = "shelves";
    const SCHEMA: u32 = schema::VERSION;
    type Config = ();

    fn register(&self, panel: Panel<User, Admin>, _config: &()) -> Panel<User, Admin> {
        panel.resource::<BackupResource>().resource::<TagResource>()
    }
}

/// A plugin that opens the panel's resources to AI itself.
#[derive(Default)]
struct Opening;

impl Plugin<User> for Opening {
    const ID: &'static str = "opening";
    const SCHEMA: u32 = schema::VERSION;
    type Config = ();

    fn register(&self, panel: Panel<User, Admin>, _config: &()) -> Panel<User, Admin> {
        panel.resources_with(|_, additions| additions.open_to_ai())
    }
}

fn panel() -> Panel<User> {
    Panel::new(any_user::<User>)
        .renderer::<Fixture>()
        .resource::<DraftResource>()
        .resource::<IssueResource>()
        .resource::<LedgerResource>()
        .plugin::<Shelves>()
        .access_tokens::<AccessTokens>()
        .mcp(Mcp::new())
}

fn serving(panel: Panel<User>) -> Application {
    support::configure(panel)
        .with_services(|app| {
            app.instance(Notes);
        })
        .create()
}

fn create() -> Application {
    serving(panel())
}

fn create_open() -> Application {
    serving(panel().resources_with(|_, additions| additions.open_to_ai()))
}

fn create_with_tags() -> Application {
    serving(panel().resources_with(|resource, additions| match resource.slug() {
        "tags" => additions.open_to_ai(),
        _ => additions,
    }))
}

fn create_closed() -> Application {
    let panel = Panel::new(any_user::<User>)
        .renderer::<Fixture>()
        .resource::<DraftResource>()
        .access_tokens::<AccessTokens>()
        .mcp(Mcp::new());
    serving(panel)
}

async fn described(app: &Application) -> Vec<String> {
    let mcp = app.halogen().mcp(&EDITOR);
    let answer = mcp.tool(Tool::DescribeResources, json!({})).await.structured();
    let slug = |resource: &Value| resource["resource"].as_str().unwrap().to_owned();
    answer["resources"].as_array().unwrap().iter().map(slug).collect()
}

#[laravel::test(app = create)]
async fn ai_reaches_the_resources_that_open_to_it_alone(app: Application) {
    assert_eq!(described(&app).await, ["issues"]);

    let mcp = app.halogen().mcp(&EDITOR);
    let list = mcp.tools().await.definition(Tool::ListRecords);
    assert_eq!(list["inputSchema"]["properties"]["resource"]["enum"], json!(["issues"]));
    for closed in ["drafts", "ledger", "backups", "tags"] {
        mcp.tool(Tool::GetRecord, json!({ "resource": closed, "key": "first" }))
            .await
            .assert_tool_error("not_found");
    }
}

#[laravel::test(app = create_open)]
async fn the_host_opens_every_resource_but_one_that_closes_itself(app: Application) {
    assert_eq!(described(&app).await, ["drafts", "issues", "backups", "tags"]);
}

#[laravel::test(app = create_with_tags)]
async fn the_host_opens_a_plugins_resource_as_the_plugin_offers_it(app: Application) {
    assert_eq!(described(&app).await, ["issues", "tags"]);

    let mcp = app.halogen().mcp(&EDITOR);
    let tag = mcp
        .tool(Tool::GetRecord, json!({ "resource": "tags", "key": "first" }))
        .await
        .structured();
    assert!(!tag.to_string().contains("Bao"), "{tag}");
}

#[laravel::test(app = create)]
async fn a_list_says_whether_the_assistant_may_read_it(app: Application) {
    let index = app.halogen().index::<IssueResource>().acting_as(&EDITOR).await;
    index.assert_ok().assert_halogen().equals("resource.openToAi", true);
    let index = app.halogen().index::<DraftResource>().acting_as(&EDITOR).await;
    index.assert_ok().assert_halogen().missing("resource.openToAi");
}

#[test]
#[should_panic(expected = "the `opening` plugin: its `resources_with` calls `open_to_ai`, which only the host may")]
fn a_plugin_opens_nothing_to_ai() {
    assert_panel_boots(&panel().plugin::<Opening>());
}

#[laravel::test(app = create_closed)]
async fn the_doctor_reports_a_panel_whose_resources_are_all_closed(app: Application) {
    let closed = "Every resource of the panel is closed to AI";
    app.command("halogen:doctor").await.assert_error_output_contains(closed);

    let doctor = create().command("halogen:doctor").await;
    assert!(!doctor.error_output().contains(closed), "{}", doctor.error_output());
}
