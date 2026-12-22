//! Guest access, which the reference app has no place for, since its panel is the staff's. A panel
//! that opens its resources' lists and View pages to guests is a security opt-out, tested here on a
//! fixture: a guest reaches no list or record that a policy method taking `&User` guards, nor a
//! store-backed resource, whose store reads for a user, nor any page besides the lists and the View
//! pages, and is sent to log in instead; the sidebar shows a guest only what they may open; and the
//! panel's users keep what they had.

use std::sync::Mutex;

use halogen::accounts::{NewAccount, Registration};
use halogen::form::{Form, TextInput};
use halogen::store::{Capability, RecordStore};
use halogen::table::{SourcePage, SourceQuery, Table, TableSource, TextColumn};
use halogen::testing::prelude::*;
use halogen::{NavigationItem, Panel, Row, any_user};
use laravel::foundation::ApplicationBuilder;
use laravel::http::Request;
use laravel::testing::prelude::*;
use serde::Serialize;
use serde_json::json;

pub mod support;

use support::renderer::Fixture;
use support::{EDITOR, User};

/// An image of the library, whose name is its key.
#[derive(Debug, Clone, PartialEq, Serialize, Row)]
pub struct Image {
    #[row(key)]
    name: String,
}

/// The library, which lists and finds its images in memory.
#[derive(Default)]
pub struct Library {
    images: Mutex<Vec<Image>>,
}

impl TableSource<User> for Library {
    type Row = Image;

    const SORTABLE: &'static [&'static str] = &["name"];

    async fn records(&self, query: &SourceQuery, _user: &User) -> laravel::Result<SourcePage<Image>> {
        let images = self.images.lock().unwrap().clone();
        let total = images.len() as u64;
        Ok(SourcePage {
            rows: images
                .into_iter()
                .skip(usize::try_from(query.offset()).unwrap())
                .take(usize::try_from(query.per_page).unwrap())
                .collect(),
            total: Some(total),
        })
    }
}

impl RecordStore<User> for Library {
    const CAPABILITIES: &'static [Capability] = &[Capability::Find];

    async fn find(&self, key: &str, _user: &User) -> laravel::Result<Option<Image>> {
        Ok(self
            .images
            .lock()
            .unwrap()
            .iter()
            .find(|image| image.name == key)
            .cloned())
    }
}

/// Everyone may browse the images, which a policy that lets guests in would let guests browse too:
/// the store still reads them for a user alone.
pub struct ImagePolicy;

impl ImagePolicy {
    pub fn view_any(_user: Option<&User>) -> bool {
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
impl halogen::StoreHooks for ImageResource {
    fn form(form: Form<Image>) -> Form<Image> {
        form.components((TextInput::new(Image::name),))
    }

    fn table(table: Table<Image>) -> Table<Image> {
        table.columns((TextColumn::new(Image::name).sortable(),))
    }
}

/// Who sees the sidebar's links: the staff alone, or guests too.
pub struct LinkPolicy;

impl LinkPolicy {
    pub fn staff(_user: &User) -> bool {
        true
    }

    pub fn anyone(_user: Option<&User>) -> bool {
        true
    }
}

fn panel() -> Panel<User> {
    Panel::new(any_user::<User>)
        .renderer::<Fixture>()
        .resource::<ImageResource>()
        .navigation_item(NavigationItem::new("Website").url("https://example.com"))
        .navigation_item(
            NavigationItem::new("Newsletter")
                .url("https://example.com/newsletter")
                .visible_for(LinkPolicy::anyone),
        )
        .navigation_item(
            NavigationItem::new("Handbook")
                .url("https://example.com/handbook")
                .visible_for(LinkPolicy::staff),
        )
        .navigation_item(NavigationItem::new("My page").url_with(|user: &User| Ok(format!("/people/{}", user.id))))
}

fn configure(panel: Panel<User>) -> ApplicationBuilder {
    support::configure(panel).with_services(|app| {
        app.instance(Library {
            images: Mutex::new(vec![Image {
                name: "cover".to_owned(),
            }]),
        });
    })
}

fn with_guests() -> Application {
    configure(panel().guest_access()).create()
}

fn without_guests() -> Application {
    configure(panel()).create()
}

struct Register;

impl Registration for Register {
    type User = User;
    type Data = ();

    async fn register(account: NewAccount<()>, _request: &Request) -> laravel::Result<User> {
        Ok(User {
            name: account.name.into(),
            ..support::WRITER
        })
    }
}

fn with_registration() -> Application {
    support::create(
        Panel::new(any_user::<User>)
            .renderer::<Fixture>()
            .registration::<Register>(),
    )
}

#[laravel::test(app = with_registration)]
async fn the_login_page_links_to_the_sign_up_page(app: Application) {
    let page = app.get("/admin/login").await.assert_ok().assert_halogen();
    page.component("Halogen/Auth/Login")
        .equals("registrationUrl", "http://localhost/admin/register");
    let page = app.get("/admin/register").await.assert_ok().assert_halogen();
    page.component("Halogen/Auth/Register")
        .equals("form.components.0.name", "name")
        .equals("loginUrl", "http://localhost/admin/login");
}

#[laravel::test(app = with_guests)]
async fn a_guest_whom_the_store_cant_read_for_is_sent_to_log_in(app: Application) {
    app.halogen()
        .index::<ImageResource>()
        .await
        .assert_redirect_to("/admin/login");
    app.halogen()
        .show::<ImageResource>("cover")
        .await
        .assert_redirect_to("/admin/login");
}

#[laravel::test(app = with_guests)]
async fn a_guest_asking_for_json_is_refused_rather_than_sent_to_log_in(app: Application) {
    app.get("/admin/media")
        .header("accept", "application/json")
        .await
        .assert_forbidden();
}

#[laravel::test(app = with_guests)]
async fn a_lists_poll_that_a_guest_may_not_read_keeps_the_page(app: Application) {
    app.get("/admin/media")
        .header("x-inertia", "true")
        .header("x-inertia-version", app.halogen::<User>().asset_version().await)
        .header("x-inertia-partial-component", "Halogen/Resources/Index")
        .header("x-inertia-partial-data", "records")
        .await
        .assert_unauthorized()
        .assert_exact_json(json!({ "message": "Unauthenticated." }));
}

#[laravel::test(app = with_guests)]
async fn a_guest_reaches_no_other_page_of_the_panel(app: Application) {
    app.get("/admin").await.assert_redirect_to("/admin/login");
    app.get("/admin/media/cover/edit")
        .await
        .assert_redirect_to("/admin/login");
}

#[laravel::test(app = with_guests)]
async fn a_guests_sidebar_shows_what_a_guest_may_open(app: Application) {
    let page = app.get("/admin/login").await.assert_ok().assert_halogen();
    let navigation = page.prop("panel.navigation").cloned().unwrap_or_default();
    let labels: Vec<&str> = navigation
        .as_array()
        .into_iter()
        .flatten()
        .flat_map(|group| group["items"].as_array().into_iter().flatten())
        .filter_map(|item| item["label"].as_str())
        .collect();
    assert_eq!(labels, ["Website", "Newsletter"], "{navigation}");
    page.equals("auth.user", json!(null));
}

#[laravel::test(app = with_guests)]
async fn a_user_keeps_their_list_and_sidebar(app: Application) {
    let page = app
        .halogen()
        .index::<ImageResource>()
        .acting_as(&EDITOR)
        .await
        .assert_ok()
        .assert_halogen();
    page.component("Halogen/Resources/Index")
        .equals("records.data.0.name", "cover")
        .equals("records.total", 1);
    let navigation = page.prop("panel.navigation").cloned().unwrap_or_default().to_string();
    for label in ["Images", "Website", "Newsletter", "Handbook", "My page"] {
        assert!(navigation.contains(&format!("\"{label}\"")), "{label}: {navigation}");
    }
}

#[laravel::test(app = without_guests)]
async fn without_guest_access_a_guest_is_sent_to_log_in(app: Application) {
    app.halogen()
        .index::<ImageResource>()
        .await
        .assert_redirect_to("/admin/login");
    let page = app.get("/admin/login").await.assert_ok().assert_halogen();
    page.equals("panel.navigation", json!([]));
}
