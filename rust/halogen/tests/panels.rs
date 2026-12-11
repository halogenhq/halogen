//! Two panels of one user type, which the reference app gains with its contributors' portal (P16
//! T16.6): each is a type of its own, so that it boots beside the other, routes its own handlers,
//! links into itself with `url_in`, and registers one page type at a slug, label and place of its
//! own, under the page's one access check, with `halogen::is_panel` telling a shared definition
//! which panel serves it.

use halogen::form::{Form, TextInput};
use halogen::store::{Capability, RecordStore};
use halogen::table::{SourcePage, SourceQuery, Table, TableSource, TextColumn};
use halogen::testing::prelude::*;
use halogen::{Page, Panel, PanelId, PanelPage, Renderer, ResourcePage, Row, any_user, is_panel, schema};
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

/// A member of the staff, whom the calendar lets in.
const EDITOR: User = User { id: 1 };
/// A reader, whom the calendar keeps out in every panel.
const READER: User = User { id: 2 };

/// The contributors' panel beside the panel `Admin`.
pub struct Write;

impl PanelId for Write {
    const ID: &'static str = "write";
}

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
}

/// The events' calendar, which both panels show: the staff's under its own name, the contributors'
/// as the meetups they may pitch for.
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

    async fn authorize(user: &User) -> laravel::Result<Access> {
        Ok(match user.id {
            1 => Access::allow(),
            _ => Access::deny("Only the staff opens the calendar."),
        })
    }

    fn components(form: Form<()>) -> Form<()> {
        form
    }

    fn heading(_user: &User, _data: Option<&()>) -> String {
        match is_panel::<Write>() {
            true => "Meetups to pitch for".to_owned(),
            false => "Calendar".to_owned(),
        }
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
        .page_with::<Calendar>(|page| page.slug("meetups").navigation_label("Meetups").navigation_sort(1))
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

/// The labels of the items of the page's sidebar.
fn navigation(page: &AssertableHalogenPage) -> Vec<String> {
    page.prop("panel.navigation")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .flat_map(|group| group["items"].as_array().into_iter().flatten())
        .filter_map(|item| Some(item["label"].as_str()?.to_owned()))
        .collect()
}

#[test]
fn each_panel_boots() {
    assert_panel_boots(&admin());
    assert_panel_boots(&write());
}

#[laravel::test(app = create)]
async fn two_panels_of_one_user_type_route_their_own_handlers(app: Application) {
    app.halogen()
        .index::<ImageResource>()
        .acting_as(&EDITOR)
        .await
        .assert_ok();
    app.halogen()
        .panel::<Write>()
        .index::<ImageResource>()
        .acting_as(&EDITOR)
        .await
        .assert_ok();
    app.get("/write/media").acting_as(&EDITOR).await.assert_ok();
}

#[laravel::test(app = create)]
async fn a_page_registers_in_each_panel_at_its_own_slug_and_item(app: Application) {
    let staff = app
        .get("/admin/calendar")
        .acting_as(&EDITOR)
        .await
        .assert_ok()
        .assert_halogen();
    staff.schema_page::<Calendar>().equals("page.title", "Calendar");
    assert!(
        navigation(&staff).contains(&"Calendar".to_owned()),
        "{:?}",
        navigation(&staff)
    );

    let contributors = app
        .get("/write/meetups")
        .acting_as(&EDITOR)
        .await
        .assert_ok()
        .assert_halogen();
    contributors
        .schema_page_at::<Calendar>("meetups")
        .equals("page.title", "Meetups to pitch for");
    let items = navigation(&contributors);
    assert!(items.contains(&"Meetups".to_owned()), "{items:?}");
    assert!(!items.contains(&"Calendar".to_owned()), "{items:?}");

    app.get("/write/calendar").acting_as(&EDITOR).await.assert_not_found();
}

#[laravel::test(app = create)]
async fn the_pages_access_check_runs_in_every_panel_that_has_it(app: Application) {
    app.get("/admin/calendar").acting_as(&READER).await.assert_forbidden();
    app.get("/write/meetups").acting_as(&READER).await.assert_forbidden();
}

#[laravel::test(app = create)]
async fn url_in_links_into_the_panel_it_names(app: Application) {
    let _ = &app;
    assert_eq!(Calendar::url().unwrap(), "http://localhost/admin/calendar");
    assert_eq!(Calendar::url_in::<Write>().unwrap(), "http://localhost/write/meetups");
    assert_eq!(
        ImageResource::url(ResourcePage::View("cover")).unwrap(),
        "http://localhost/admin/media/cover"
    );
    assert_eq!(
        ImageResource::url_in::<Write>(ResourcePage::View("cover")).unwrap(),
        "http://localhost/write/media/cover"
    );
}

#[test]
fn a_panel_named_after_its_pages_fails_to_boot() {
    let panel = Panel::new(any_user::<User>)
        .renderer::<Fixture>()
        .page::<Calendar>()
        .id::<Write>();
    let panic = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| assert_panel_boots(&panel)))
        .expect_err("the panel boots");
    let report = panic.downcast::<String>().expect("the report");
    assert!(
        report.contains("`.id::<Write>()` comes right after `Panel::new`"),
        "{report}"
    );
    assert!(report.contains("the page `Calendar`"), "{report}");
}
