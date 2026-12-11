//! One action type in two panels of one user type, which the reference app gains with its
//! contributors' portal (P16 T16.9): the action is written once, and each panel shows it where and as
//! it chooses, on a resource or a page that both panels register, or on a resource of its own. A run
//! posted to a panel that didn't add the action is a `404`, and one test runs the same action in each
//! panel through the panel-typed test kit.

use std::sync::Mutex;

use halogen::action::{Actions, BulkActions, PageAction, PageActions};
use halogen::form::{Form, TextInput};
use halogen::store::{Capability, RecordStore};
use halogen::table::{SourcePage, SourceQuery, Table, TableSource, TextColumn};
use halogen::testing::prelude::*;
use halogen::{
    Action, ActionDefinition, ActionResult, Admin, BulkCollectionAction, Page, Panel, PanelId, PanelPage, Renderer,
    Row, Status, any_user, is_panel, schema,
};
use laravel::auth::{Access, Authenticatable, UserProvider};
use laravel::embed::Embedded;
use laravel::hash::PasswordHash;
use laravel::testing::prelude::*;
use serde::Serialize;
use serde_json::Value;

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

/// A member of the staff, who may feature any image.
const EDITOR: User = User { id: 1 };
/// A reader, whom `Feature`'s authorization refuses in every panel.
const READER: User = User { id: 2 };

/// The contributors' panel beside the panel `Admin`.
pub struct Write;

impl PanelId for Write {
    const ID: &'static str = "write";
}

/// The panels that `Feature` ran in, by ID, in order, which each test reads after its runs.
static FEATURED: Mutex<Vec<&'static str>> = Mutex::new(Vec::new());

/// An image of the library, whose name is its key.
#[derive(Debug, Clone, PartialEq, Serialize, Row)]
pub struct Image {
    #[row(key)]
    name: String,
}

/// The library, which lists its one image.
#[derive(Default)]
pub struct Library;

impl TableSource<User> for Library {
    type Row = Image;

    const SORTABLE: &'static [&'static str] = &["name"];

    async fn records(&self, _query: &SourceQuery, _user: &User) -> laravel::Result<SourcePage<Image>> {
        Ok(SourcePage {
            rows: vec![Image {
                name: "cover".to_owned(),
            }],
            total: Some(1),
        })
    }
}

impl RecordStore<User> for Library {
    const CAPABILITIES: &'static [Capability] = &[Capability::Find];

    async fn find(&self, key: &str, _user: &User) -> laravel::Result<Option<Image>> {
        Ok((key == "cover").then(|| Image { name: key.to_owned() }))
    }
}

pub struct ImagePolicy;

impl ImagePolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn view(_user: &User, _image: &Image) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        false
    }

    pub fn update(_user: &User, _image: &Image) -> bool {
        false
    }

    pub fn delete(_user: &User, _image: &Image) -> bool {
        false
    }
}

/// Features an image on the website's front page: one definition, written once for every resource of
/// the library's images, with its authorization and its toast the same in each panel.
#[derive(Action)]
pub struct Feature;

impl<R: halogen::ModelResource<Model = Image, User = User>> Action<R> for Feature {
    type Input = ();

    fn definition(definition: ActionDefinition<Image, ()>) -> ActionDefinition<Image, ()> {
        definition.label("Feature").icon(schema::Icon::Star)
    }

    async fn authorize(user: &User, _image: &Image) -> laravel::Result<Access> {
        Ok(match user.id {
            1 => Access::allow(),
            _ => Access::deny("Only the staff features images."),
        })
    }

    async fn handle(_image: &mut Image, _user: &User, _input: ()) -> laravel::Result<ActionResult> {
        let panel = match is_panel::<Write>() {
            true => Write::ID,
            false => Admin::ID,
        };
        FEATURED.lock().unwrap().push(panel);
        Ok(ActionResult::success("Featured."))
    }
}

/// Retires an image from the library, which only the staff's panel offers.
#[derive(Action)]
pub struct Retire;

impl Action<ImageResource> for Retire {
    type Input = ();

    fn definition(definition: ActionDefinition<Image, ()>) -> ActionDefinition<Image, ()> {
        definition.label("Retire")
    }

    async fn authorize(_user: &User, _image: &Image) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(_image: &mut Image, _user: &User, _input: ()) -> laravel::Result<ActionResult> {
        Ok(ActionResult::success("Retired."))
    }
}

/// Shortlists the selected images, which only the staff's panel offers on the selection.
#[derive(Action)]
pub struct Shortlist;

impl BulkCollectionAction<ImageResource> for Shortlist {
    type Input = ();

    fn definition(definition: ActionDefinition<Image, ()>) -> ActionDefinition<Image, ()> {
        definition.label("Shortlist")
    }

    async fn authorize(_user: &User, _image: &Image) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(_images: &mut [Image], _user: &User, _input: &()) -> laravel::Result<ActionResult> {
        Ok(ActionResult::success("Shortlisted."))
    }
}

/// The library's images, which both panels register: the staff feature them from each row's menu,
/// and the contributors from a button labelled for them.
#[halogen::resource(
    store = Library,
    policy = ImagePolicy,
    user = User,
    slug = "media",
    without_create_page,
    without_edit_page
)]
impl ImageResource {
    fn form(form: Form<Image>) -> Form<Image> {
        form.components((TextInput::new(Image::name),))
    }

    fn table(table: Table<Image>) -> Table<Image> {
        table.columns((TextColumn::new(Image::name),))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions
            .in_panel::<Admin>(|actions| actions.add::<Feature>().add::<Retire>())
            .in_panel::<Write>(|actions| {
                actions
                    .add_with::<Feature>(|action| action.label("Suggest for the cover").color(schema::Color::Success))
            })
    }

    fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
        actions.in_panel::<Admin>(|actions| actions.add_collection::<Shortlist>())
    }
}

/// The covers that the contributors' panel lists on their own, over the same library, whose rows run
/// the same `Feature`.
#[halogen::resource(
    store = Library,
    policy = ImagePolicy,
    user = User,
    slug = "covers",
    without_create_page,
    without_edit_page
)]
impl CoverResource {
    fn form(form: Form<Image>) -> Form<Image> {
        form.components((TextInput::new(Image::name),))
    }

    fn table(table: Table<Image>) -> Table<Image> {
        table.columns((TextColumn::new(Image::name),))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<Feature>()
    }
}

/// The events' calendar, which both panels show, and from which only contributors pitch a talk.
struct Calendar;

impl PanelPage for Calendar {
    type User = User;
    const SLUG: &'static str = "calendar";
}

impl Page for Calendar {
    type Data = ();

    fn title() -> halogen::i18n::Label {
        "Calendar".into()
    }

    async fn authorize(_user: &User) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    fn components(form: Form<()>) -> Form<()> {
        form
    }

    fn header_actions(actions: PageActions<Self>) -> PageActions<Self> {
        actions.in_panel::<Write>(|actions| actions.add_with::<PitchTalk>(|action| action.label("Pitch a talk")))
    }
}

/// Pitches a talk for one of the calendar's meetups.
#[derive(Action)]
pub struct PitchTalk;

impl PageAction<Calendar> for PitchTalk {
    type Input = ();

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition.label("Pitch")
    }

    async fn authorize(_user: &User) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(_user: &User, _input: ()) -> laravel::Result<ActionResult> {
        Ok(ActionResult::success("Pitched."))
    }
}

fn admin() -> Panel<User> {
    Panel::new(any_user::<User>)
        .renderer::<Fixture>()
        .resource::<ImageResource>()
        .page::<Calendar>()
}

fn write() -> Panel<User, Write> {
    Panel::new(any_user::<User>)
        .id::<Write>()
        .path("/write")
        .renderer::<Fixture>()
        .resource::<ImageResource>()
        .resource::<CoverResource>()
        .page::<Calendar>()
}

fn create() -> Application {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_services(|app| {
            app.instance(Users);
            app.instance(Library);
        })
        .with_auth(|auth, _| {
            auth.session::<Users>();
        })
        .with_providers(|providers| {
            providers.add(admin());
            providers.add(write());
        })
        .create()
}

/// The labels of the actions that a prop lists, in groups or not.
fn labels(page: &AssertableHalogenPage, prop: &str) -> Vec<String> {
    fn walk(items: &[Value], labels: &mut Vec<String>) {
        for item in items {
            match item["group"].as_array() {
                Some(group) => walk(group, labels),
                None => labels.extend(item["label"].as_str().map(str::to_owned)),
            }
        }
    }
    let mut found = Vec::new();
    walk(
        page.prop(prop).and_then(Value::as_array).map_or(&[][..], Vec::as_slice),
        &mut found,
    );
    found
}

#[test]
fn each_panel_boots() {
    assert_panel_boots(&admin());
    assert_panel_boots(&write());
}

#[test]
#[should_panic(expected = "the action `feature` is added twice")]
fn an_action_shows_once_in_each_panel() {
    let _ = Actions::<ImageResource>::new()
        .add::<Feature>()
        .in_panel::<Write>(|actions| actions.add::<Feature>());
}

#[test]
#[should_panic(expected = "shows in another panel")]
fn a_panels_actions_name_no_other_panel() {
    let _ = Actions::<ImageResource>::new()
        .in_panel::<Write>(|actions| actions.in_panel::<Admin>(|actions| actions.add::<Feature>()));
}

#[laravel::test(app = create)]
async fn each_panel_shows_the_action_as_it_configures_it(app: Application) {
    let staff = app
        .halogen()
        .index::<ImageResource>()
        .acting_as(&EDITOR)
        .await
        .assert_ok()
        .assert_halogen();
    assert_eq!(labels(&staff, "resource.table.recordActions"), ["Feature", "Retire"]);
    assert_eq!(labels(&staff, "resource.table.toolbarActions"), ["Shortlist"]);

    let contributors = app
        .halogen()
        .panel::<Write>()
        .index::<ImageResource>()
        .acting_as(&EDITOR)
        .await
        .assert_ok()
        .assert_halogen();
    assert_eq!(
        labels(&contributors, "resource.table.recordActions"),
        ["Suggest for the cover"]
    );
    assert!(labels(&contributors, "resource.table.toolbarActions").is_empty());
}

#[laravel::test(app = create)]
async fn one_test_runs_the_same_action_in_each_panel(app: Application) {
    FEATURED.lock().unwrap().clear();
    app.halogen()
        .call_action::<ImageResource, Feature>("cover", ())
        .acting_as(&EDITOR)
        .from("/admin/media")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Featured.");
    app.halogen()
        .panel::<Write>()
        .call_action::<ImageResource, Feature>("cover", ())
        .acting_as(&EDITOR)
        .from("/write/media")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Featured.");
    app.halogen()
        .panel::<Write>()
        .call_action::<CoverResource, Feature>("cover", ())
        .acting_as(&EDITOR)
        .await
        .assert_redirect();
    assert_eq!(*FEATURED.lock().unwrap(), ["admin", "write", "write"]);

    app.halogen()
        .call_action::<ImageResource, Feature>("cover", ())
        .acting_as(&READER)
        .await
        .assert_forbidden();
    app.halogen()
        .panel::<Write>()
        .call_action::<ImageResource, Feature>("cover", ())
        .acting_as(&READER)
        .await
        .assert_forbidden();
}

#[laravel::test(app = create)]
async fn a_run_posted_to_a_panel_that_didnt_add_the_action_is_not_found(app: Application) {
    app.halogen()
        .call_action::<ImageResource, Retire>("cover", ())
        .acting_as(&EDITOR)
        .await
        .assert_redirect();
    app.halogen()
        .panel::<Write>()
        .call_action::<ImageResource, Retire>("cover", ())
        .acting_as(&EDITOR)
        .await
        .assert_not_found();
    app.halogen()
        .panel::<Write>()
        .call_bulk_collection_action::<ImageResource, Shortlist>(["cover"], ())
        .acting_as(&EDITOR)
        .await
        .assert_not_found();
    app.halogen()
        .call_action::<CoverResource, Feature>("cover", ())
        .acting_as(&EDITOR)
        .await
        .assert_not_found();
}

#[laravel::test(app = create)]
async fn a_pages_action_runs_in_the_panel_that_adds_it_alone(app: Application) {
    let contributors = app
        .halogen()
        .panel::<Write>()
        .page::<Calendar>()
        .acting_as(&EDITOR)
        .await
        .assert_ok()
        .assert_halogen();
    assert_eq!(labels(&contributors, "page.headerActions"), ["Pitch a talk"]);
    let staff = app
        .halogen()
        .page::<Calendar>()
        .acting_as(&EDITOR)
        .await
        .assert_ok()
        .assert_halogen();
    assert!(labels(&staff, "page.headerActions").is_empty());

    app.halogen()
        .panel::<Write>()
        .call_page_action::<Calendar, PitchTalk>(())
        .acting_as(&EDITOR)
        .await
        .assert_redirect();
    app.halogen()
        .call_page_action::<Calendar, PitchTalk>(())
        .acting_as(&EDITOR)
        .await
        .assert_not_found();
}
