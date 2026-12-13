//! The activity log under tenants and in two panels, which the reference app gains with The Anvil and
//! the contributors' portal (P16 T16.9, T16.10): an entry records the tenant that its write ran
//! under, to which the Activity page keeps the entries of a record that is gone, and the test kit
//! reads the log of the panel that a test's requests go to. The library's archive is the opt-out
//! that no resource of the reference app takes: a resource `without_activity_log` records nothing
//! and shows no timeline.
//!
//! A panel's tenants are models, which this fixture without a database has none of, so a middleware
//! of the fixture's names the tenant from a header, in the hidden context value that the panel's
//! tenant middleware fills.

use std::sync::Mutex;

use halogen::action::DeleteAction;
use halogen::activity_log::{
    ActivityLogStore, ActivityQuery, ActivityRecord, ActivityTimelinePage, NewActivity, StoredActivity,
};
use halogen::form::{Form, TextInput};
use halogen::store::{Capability, RecordStore};
use halogen::table::{SourcePage, SourceQuery, Table, TableSource, TextColumn};
use halogen::testing::prelude::*;
use halogen::{Panel, PanelId, Renderer, Row, any_user, schema};
use laravel::auth::{Authenticatable, UserProvider};
use laravel::embed::Embedded;
use laravel::hash::PasswordHash;
use laravel::http::{Middleware, Next};
use laravel::inertia::ScrollMetadata;
use laravel::prelude::*;
use serde::Serialize;

#[path = "support/renderer/mod.rs"]
mod renderer;

use renderer::Fixture;

#[derive(Debug, Clone, PartialEq, Serialize)]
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

/// An editor of both publications, who deletes images and reads the log.
const EDITOR: User = User { id: 1 };

/// The contributors' panel beside the panel `Admin`.
pub struct Write;

impl PanelId for Write {
    const ID: &'static str = "write";
}

/// The header that names the request's tenant, by its key.
const TENANT_HEADER: &str = "x-tenant";

/// Names the request's tenant from [`TENANT_HEADER`], as the panel's tenant middleware does once it
/// has found the tenant and checked that the user belongs to it.
struct NameTenant;

impl Middleware for NameTenant {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        if let Some(tenant) = request
            .headers()
            .get(TENANT_HEADER)
            .and_then(|value| value.to_str().ok())
        {
            laravel::context::add_hidden("halogen.tenant", tenant);
        }
        Ok(next.run(request).await)
    }
}

/// An image of the library, whose name is its key.
#[derive(Debug, Clone, PartialEq, Serialize, Row)]
pub struct Image {
    #[row(key)]
    name: String,
}

/// The library, which lists, finds and deletes its images, in memory.
#[derive(Default)]
pub struct Library {
    images: Mutex<Vec<Image>>,
}

impl TableSource<User> for Library {
    type Row = Image;

    const SORTABLE: &'static [&'static str] = &["name"];

    async fn records(&self, _query: &SourceQuery, _user: &User) -> laravel::Result<SourcePage<Image>> {
        let images = self.images.lock().unwrap().clone();
        let total = images.len() as u64;
        Ok(SourcePage {
            rows: images,
            total: Some(total),
        })
    }
}

impl RecordStore<User> for Library {
    const CAPABILITIES: &'static [Capability] = &[Capability::Find, Capability::Delete];

    async fn find(&self, key: &str, _user: &User) -> laravel::Result<Option<Image>> {
        Ok(self
            .images
            .lock()
            .unwrap()
            .iter()
            .find(|image| image.name == key)
            .cloned())
    }

    async fn delete(&self, key: &str, _user: &User) -> laravel::Result<()> {
        self.images.lock().unwrap().retain(|image| image.name != key);
        Ok(())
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
        true
    }
}

#[halogen::resource(
    store = Library,
    policy = ImagePolicy,
    user = User,
    slug = "media",
    view = true,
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

/// The library's images again, under a resource whose writes the activity log leaves out.
#[halogen::resource(
    store = Library,
    policy = ImagePolicy,
    user = User,
    slug = "archive",
    view = true,
    without_create_page,
    without_edit_page,
    without_activity_log
)]
impl ArchiveResource {
    fn form(form: Form<Image>) -> Form<Image> {
        form.components((TextInput::new(Image::name),))
    }

    fn table(table: Table<Image>) -> Table<Image> {
        table.columns((TextColumn::new(Image::name),))
    }
}

/// The entries that [`Log`] holds, in the order they were written, shared by every test of the file.
static ENTRIES: Mutex<Vec<(String, NewActivity)>> = Mutex::new(Vec::new());

/// The activity log's table, in memory.
struct Log;

impl Log {
    fn stored(id: &str, entry: &NewActivity) -> StoredActivity<User> {
        StoredActivity {
            id: id.to_owned(),
            actor: None,
            origin: entry.origin.clone(),
            resource: entry.resource.clone(),
            record_key: entry.record_key.clone(),
            event: entry.event.clone(),
            batch: entry.batch.clone(),
            batch_size: None,
            tenant: entry.tenant.clone(),
            changes: entry.changes.clone(),
            created_at: "2026-12-09T09:00:00Z".to_owned(),
        }
    }
}

impl ActivityLogStore<User> for Log {
    async fn record(activity: NewActivity) -> laravel::Result<()> {
        let mut entries = ENTRIES.lock().unwrap();
        let id = format!("{:026}", entries.len() + 1);
        entries.push((id, activity));
        Ok(())
    }

    async fn timeline(
        _record: ActivityRecord<'_>,
        _per_page: u64,
        cursor_name: &str,
    ) -> laravel::Result<ActivityTimelinePage<User>> {
        Ok(ActivityTimelinePage {
            entries: Vec::new(),
            scroll: ScrollMetadata {
                page_name: cursor_name.to_owned(),
                previous_page: None,
                next_page: None,
                current_page: None,
            },
        })
    }

    async fn list(query: &ActivityQuery) -> laravel::Result<Vec<StoredActivity<User>>> {
        let entries = ENTRIES.lock().unwrap();
        Ok(entries
            .iter()
            .rev()
            .filter(|(id, entry)| {
                entry.panel == query.panel
                    && match &entry.resource {
                        Some(resource) => query.resources.contains(resource),
                        None => query.without_record,
                    }
                    && query
                        .record_key
                        .as_ref()
                        .is_none_or(|key| entry.record_key.as_ref() == Some(key))
                    && query.before.as_ref().is_none_or(|before| id < before)
            })
            .take(usize::try_from(query.limit).unwrap())
            .map(|(id, entry)| Self::stored(id, entry))
            .collect())
    }

    async fn actors(_panel: &str) -> laravel::Result<Vec<User>> {
        Ok(Vec::new())
    }

    async fn has_table() -> laravel::Result<bool> {
        Ok(true)
    }

    async fn prune(_panel: &str, _before: &str) -> laravel::Result<u64> {
        Ok(0)
    }
}

fn admin() -> Panel<User> {
    Panel::new(any_user::<User>)
        .renderer::<Fixture>()
        .middleware(NameTenant)
        .resource::<ImageResource>()
        .resource::<ArchiveResource>()
        .activity_log::<Log>()
}

fn write() -> Panel<User, Write> {
    Panel::new(any_user::<User>)
        .id::<Write>()
        .path("/write")
        .renderer::<Fixture>()
        .resource::<ImageResource>()
        .activity_log::<Log>()
}

fn create() -> Application {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_services(|app| {
            app.instance(Users);
            app.instance(Library::default());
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

/// Puts the images `names` in the application's library.
async fn hold(app: &Application, names: &[&str]) {
    *app.resolve::<Library>().await.images.lock().unwrap() = names
        .iter()
        .map(|name| Image {
            name: (*name).to_owned(),
        })
        .collect();
}

#[test]
fn each_panel_boots() {
    assert_panel_boots(&admin());
    assert_panel_boots(&write());
}

#[laravel::test(app = create)]
async fn an_entry_records_the_tenant_that_its_write_ran_under(app: Application) {
    hold(&app, &["forge.jpg", "anvil.jpg", "shared.jpg"]).await;
    for (image, tenant) in [
        ("forge.jpg", Some("forge")),
        ("anvil.jpg", Some("anvil")),
        ("shared.jpg", None),
    ] {
        let mut request = app.halogen().call_action::<ImageResource, DeleteAction>(image, ());
        if let Some(tenant) = tenant {
            request = request.header(TENANT_HEADER, tenant);
        }
        request.acting_as(&EDITOR).await.assert_redirect();
    }

    app.halogen()
        .assert_activity_logged::<ImageResource>("forge.jpg", |entry| entry.tenant.as_deref() == Some("forge"))
        .await;
    app.halogen()
        .assert_activity_logged::<ImageResource>("shared.jpg", |entry| entry.tenant.is_none())
        .await;
}

#[laravel::test(app = create)]
async fn a_test_reads_the_log_of_the_panel_that_its_requests_go_to(app: Application) {
    hold(&app, &["portal.jpg"]).await;
    app.halogen()
        .panel::<Write>()
        .call_action::<ImageResource, DeleteAction>("portal.jpg", ())
        .acting_as(&EDITOR)
        .await
        .assert_redirect();
    app.halogen()
        .panel::<Write>()
        .assert_activity_logged::<ImageResource>("portal.jpg", |entry| entry.actor.is_none())
        .await;
    app.halogen()
        .assert_activity_not_logged::<ImageResource>("portal.jpg")
        .await;
}

#[laravel::test(app = create)]
async fn a_resource_without_activity_log_records_nothing_and_shows_no_timeline(app: Application) {
    hold(&app, &["logged.jpg", "archived.jpg"]).await;
    let logged = app
        .halogen()
        .show::<ImageResource>("logged.jpg")
        .acting_as(&EDITOR)
        .await;
    logged.assert_halogen().equals("hasActivity", true);
    let archived = app
        .halogen()
        .show::<ArchiveResource>("archived.jpg")
        .acting_as(&EDITOR)
        .await;
    archived.assert_halogen().missing("hasActivity").missing("activity");

    app.halogen()
        .call_action::<ArchiveResource, DeleteAction>("archived.jpg", ())
        .acting_as(&EDITOR)
        .await
        .assert_redirect();
    app.halogen()
        .assert_activity_not_logged::<ArchiveResource>("archived.jpg")
        .await;
}
