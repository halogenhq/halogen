//! A resource over a record store, which the reference app's Media library stands on: its list, its
//! pages and its writes under its policy, the columns that a policy shows, the version check against
//! the store's own versions or its opt-out, a collection's run on the records as the list showed them,
//! the write events, the files that a save keeps once the store holds it, and the boot's refusal of a
//! page or an action that its store can't serve, or of an `ImpersonateAction` in a panel without
//! impersonation, which it finds by its type rather than by its name. The stores live in memory
//! here, so that the panel's guarantees are tested apart from a disk or a directory.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Mutex;

use halogen::action::{Actions, BulkActions, DeleteAction, EditAction, ImpersonateAction};
use halogen::auth::HasImpersonation;
use halogen::events::{RecordDeleted, RecordUpdated};
use halogen::form::{FileUpload, Form, TextInput};
use halogen::store::{Capability, RecordStore, Stored};
use halogen::table::{SourcePage, SourceQuery, Table, TableSource, TextColumn};
use halogen::testing::prelude::*;
use halogen::{
    Action, ActionDefinition, ActionResult, BulkCollectionAction, Panel, Renderer, Row, Status, any_user, schema,
};
use laravel::auth::{Access, Authenticatable, UserProvider};
use laravel::embed::Embedded;
use laravel::event::{self, Event};
use laravel::foundation::ApplicationBuilder;
use laravel::hash::PasswordHash;
use laravel::http::client::Attachment;
use laravel::storage;
use laravel::testing::prelude::*;
use serde::Serialize;
use serde_json::json;

#[path = "support/renderer/mod.rs"]
mod renderer;

use renderer::Fixture;

#[derive(Clone, Serialize, Row)]
pub struct User {
    #[row(key)]
    id: i64,
}

impl HasImpersonation for User {
    async fn find_for_impersonation(_id: i64) -> laravel::Result<Option<User>> {
        Ok(None)
    }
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

/// An editor, who renames and deletes the images.
const EDITOR: User = User { id: 1 };
/// A writer, who only browses them.
const WRITER: User = User { id: 2 };

/// An image of the library, whose name is its key.
#[derive(Debug, Clone, PartialEq, Serialize, Row)]
pub struct Image {
    #[row(key)]
    name: String,
    size: i64,
    /// How many times it was saved, which versions it.
    revision: i64,
    /// The path of its print-quality original, on the `local` disk.
    original: Option<String>,
}

/// The library, which lists, finds, renames and deletes its images, in memory, and creates none.
#[derive(Default)]
pub struct Library {
    images: Mutex<Vec<Image>>,
}

/// Puts the images `names` in the application's library, each at its first revision.
async fn hold(app: &Application, names: &[&str]) {
    *app.resolve::<Library>().await.images.lock().unwrap() = names
        .iter()
        .enumerate()
        .map(|(index, name)| Image {
            name: (*name).to_owned(),
            size: 100 * (index as i64 + 1),
            revision: 1,
            original: None,
        })
        .collect();
}

/// The names of the images that the application's library holds.
async fn names(app: &Application) -> Vec<String> {
    let library = app.resolve::<Library>().await;
    let images = library.images.lock().unwrap();
    images.iter().map(|image| image.name.clone()).collect()
}

impl TableSource<User> for Library {
    type Row = Image;

    const SORTABLE: &'static [&'static str] = &["name"];

    async fn records(&self, query: &SourceQuery, _user: &User) -> laravel::Result<SourcePage<Image>> {
        let mut images = self.images.lock().unwrap().clone();
        images.sort_by(|a, b| a.name.cmp(&b.name));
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
    const CAPABILITIES: &'static [Capability] = &[Capability::Find, Capability::Update, Capability::Delete];

    fn version(&self, record: &Image) -> Option<String> {
        Some(record.revision.to_string())
    }

    async fn find(&self, key: &str, _user: &User) -> laravel::Result<Option<Image>> {
        Ok(self
            .images
            .lock()
            .unwrap()
            .iter()
            .find(|image| image.name == key)
            .cloned())
    }

    async fn update(
        &self,
        key: &str,
        version: Option<&str>,
        data: halogen::form::FormData<Image>,
        _user: &User,
    ) -> laravel::Result<Stored<Image>> {
        let mut images = self.images.lock().unwrap();
        let image = images
            .iter_mut()
            .find(|image| image.name == key)
            .ok_or_else(|| laravel::abort(404))?;
        if version.is_some_and(|version| version != image.revision.to_string()) {
            return Ok(Stored::Stale(image.clone()));
        }
        if let Some(name) = data.get(Image::name) {
            image.name = name;
        }
        if let Some(original) = data.get(Image::original) {
            image.original = original;
        }
        image.revision += 1;
        Ok(Stored::Saved(image.clone()))
    }

    async fn delete(&self, key: &str, _user: &User) -> laravel::Result<()> {
        self.images.lock().unwrap().retain(|image| image.name != key);
        Ok(())
    }
}

/// Editors rename and delete the images, which everyone browses.
pub struct ImagePolicy;

impl ImagePolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        false
    }

    pub fn update(user: &User, _image: &Image) -> bool {
        user.id == EDITOR.id
    }

    pub fn delete(user: &User, _image: &Image) -> bool {
        user.id == EDITOR.id
    }

    /// The editors see how large each image is, as they weigh which to keep.
    pub fn view_size(user: &User) -> bool {
        user.id == EDITOR.id
    }
}

#[halogen::resource(store = Library, policy = ImagePolicy, user = User, slug = "media", without_create_page)]
impl ImageResource {
    fn form(form: Form<Image>) -> Form<Image> {
        form.components((
            TextInput::new(Image::name).required(),
            FileUpload::new(Image::original).disk("local").directory("originals"),
        ))
    }

    fn table(table: Table<Image>) -> Table<Image> {
        table
            .columns((
                TextColumn::new(Image::name).sortable(),
                TextColumn::new(Image::size).visible_for(ImagePolicy::view_size),
            ))
            .paginated([2])
    }

    fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
        actions.add_collection::<Shortlist>()
    }
}

/// The images that the last [`Shortlist`] ran on.
static SHORTLISTED: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// Shortlists the selected images together, as the list showed them.
#[derive(Action)]
pub struct Shortlist;

impl BulkCollectionAction<ImageResource> for Shortlist {
    type Input = ();

    fn definition(definition: ActionDefinition<Image, ()>) -> ActionDefinition<Image, ()> {
        definition.label("Shortlist").requires_version()
    }

    async fn authorize(_user: &User, _image: &Image) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(images: &mut [Image], _user: &User, _input: &()) -> laravel::Result<ActionResult> {
        *SHORTLISTED.lock().unwrap() = images.iter().map(|image| image.name.clone()).collect();
        Ok(ActionResult::success("Shortlisted."))
    }
}

/// A release, whose form names its version, which the store keeps as it is told.
#[derive(Debug, Clone, PartialEq, Serialize, Row)]
pub struct Release {
    #[row(key)]
    name: String,
    version: String,
}

/// The releases, in memory, which keep no versions of their own.
pub struct Releases {
    releases: Mutex<Vec<Release>>,
}

impl Default for Releases {
    fn default() -> Self {
        Self {
            releases: Mutex::new(vec![Release {
                name: "halogen".to_owned(),
                version: "0.1.0".to_owned(),
            }]),
        }
    }
}

impl TableSource<User> for Releases {
    type Row = Release;

    const SORTABLE: &'static [&'static str] = &["name"];

    async fn records(&self, _query: &SourceQuery, _user: &User) -> laravel::Result<SourcePage<Release>> {
        let rows = self.releases.lock().unwrap().clone();
        let total = rows.len() as u64;
        Ok(SourcePage {
            rows,
            total: Some(total),
        })
    }
}

impl RecordStore<User> for Releases {
    const CAPABILITIES: &'static [Capability] = &[Capability::Find, Capability::Update];

    async fn find(&self, key: &str, _user: &User) -> laravel::Result<Option<Release>> {
        Ok(self
            .releases
            .lock()
            .unwrap()
            .iter()
            .find(|release| release.name == key)
            .cloned())
    }

    async fn update(
        &self,
        key: &str,
        _version: Option<&str>,
        data: halogen::form::FormData<Release>,
        _user: &User,
    ) -> laravel::Result<Stored<Release>> {
        let mut releases = self.releases.lock().unwrap();
        let release = releases
            .iter_mut()
            .find(|release| release.name == key)
            .ok_or_else(|| laravel::abort(404))?;
        if let Some(version) = data.get(Release::version) {
            release.version = version;
        }
        Ok(Stored::Saved(release.clone()))
    }
}

/// Everyone tags the releases.
pub struct ReleasePolicy;

impl ReleasePolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        false
    }

    pub fn update(_user: &User, _release: &Release) -> bool {
        true
    }

    pub fn delete(_user: &User, _release: &Release) -> bool {
        false
    }
}

#[halogen::resource(
    store = Releases,
    policy = ReleasePolicy,
    user = User,
    without_create_page,
    without_version_check
)]
impl ReleaseResource {
    fn form(form: Form<Release>) -> Form<Release> {
        form.components((TextInput::new(Release::version).required(),))
    }

    fn table(table: Table<Release>) -> Table<Release> {
        table.columns((TextColumn::new(Release::name),))
    }
}

/// The library as a resource that keeps its Edit page, though its store can't update.
pub struct ReadOnlyLibrary;

impl TableSource<User> for ReadOnlyLibrary {
    type Row = Image;

    const SORTABLE: &'static [&'static str] = &["name"];

    async fn records(&self, _query: &SourceQuery, _user: &User) -> laravel::Result<SourcePage<Image>> {
        Ok(SourcePage {
            rows: Vec::new(),
            total: Some(0),
        })
    }
}

impl RecordStore<User> for ReadOnlyLibrary {
    const CAPABILITIES: &'static [Capability] = &[Capability::Find];

    async fn find(&self, _key: &str, _user: &User) -> laravel::Result<Option<Image>> {
        Ok(None)
    }
}

#[halogen::resource(store = ReadOnlyLibrary, policy = ImagePolicy, user = User, without_create_page)]
impl ReadOnlyImageResource {
    fn form(form: Form<Image>) -> Form<Image> {
        form.components((TextInput::new(Image::name),))
    }

    fn table(table: Table<Image>) -> Table<Image> {
        table.columns((TextColumn::new(Image::name),))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<EditAction>().add::<DeleteAction>()
    }
}

/// The staff, as a directory outside the application's database lists them.
pub struct Directory;

impl TableSource<User> for Directory {
    type Row = User;

    const SORTABLE: &'static [&'static str] = &["id"];

    async fn records(&self, _query: &SourceQuery, _user: &User) -> laravel::Result<SourcePage<User>> {
        Ok(SourcePage {
            rows: vec![EDITOR, WRITER],
            total: Some(2),
        })
    }
}

impl RecordStore<User> for Directory {
    const CAPABILITIES: &'static [Capability] = &[Capability::Find];

    async fn find(&self, key: &str, _user: &User) -> laravel::Result<Option<User>> {
        Ok([EDITOR, WRITER].into_iter().find(|user| user.id.to_string() == key))
    }
}

/// Everyone browses the staff, whom no one edits or deletes here.
pub struct StaffPolicy;

impl StaffPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        false
    }

    pub fn update(_user: &User, _member: &User) -> bool {
        true
    }

    pub fn delete(_user: &User, _member: &User) -> bool {
        false
    }
}

#[halogen::resource(store = Directory, policy = StaffPolicy, user = User, without_create_page, without_edit_page)]
impl StaffResource {
    fn form(form: Form<User>) -> Form<User> {
        form
    }

    fn table(table: Table<User>) -> Table<User> {
        table.columns((TextColumn::new(User::id),))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<ImpersonateAction>()
    }

    fn view_header_actions(actions: Actions<Self>) -> Actions<Self> {
        actions
    }
}

/// The host's own action named `impersonate`, which opens no session as another user: it greets the
/// member on the team's behalf.
#[derive(Action)]
pub struct Impersonate;

impl Action<TeamResource> for Impersonate {
    type Input = ();

    fn definition(definition: ActionDefinition<User, ()>) -> ActionDefinition<User, ()> {
        definition.label("Greet as the team")
    }

    async fn authorize(_user: &User, _member: &User) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(_member: &mut User, _user: &User, _input: ()) -> laravel::Result<ActionResult> {
        Ok(ActionResult::success("Greeted."))
    }
}

/// The staff as a team, whose row greets a member with the host's own `Impersonate`.
#[halogen::resource(store = Directory, policy = StaffPolicy, user = User, without_create_page, without_edit_page)]
impl TeamResource {
    fn form(form: Form<User>) -> Form<User> {
        form
    }

    fn table(table: Table<User>) -> Table<User> {
        table.columns((TextColumn::new(User::id),))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<Impersonate>()
    }
}

fn panel() -> Panel<User> {
    Panel::new(any_user::<User>)
        .renderer::<Fixture>()
        .resource::<ImageResource>()
        .resource::<ReleaseResource>()
}

fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_services(|app| {
            app.instance(Users);
            app.instance(Library::default());
            app.instance(Releases::default());
        })
        .with_auth(|auth, _| {
            auth.session::<Users>();
        })
        .with_events(|events, _| {
            // A listener that fails once the store holds the image renamed `broken.jpg`.
            events.listen(async |event: Event<RecordUpdated>| -> laravel::Result<()> {
                match event.key == "broken.jpg" {
                    true => Err(laravel::Error::msg("the listener failed")),
                    false => Ok(()),
                }
            });
        })
        .with_providers(|providers| {
            providers.add(panel());
        })
}

fn create() -> Application {
    configure().create()
}

#[test]
fn a_store_backed_resource_boots() {
    assert_panel_boots(&panel());
}

#[test]
fn an_edit_page_over_a_store_that_doesnt_update_fails_the_boot_naming_both() {
    let panel = Panel::new(any_user::<User>)
        .renderer::<Fixture>()
        .resource::<ReadOnlyImageResource>();
    let panic = catch_unwind(AssertUnwindSafe(|| assert_panel_boots(&panel))).expect_err("the panel boots");
    let report = panic.downcast::<String>().expect("the report");
    assert!(
        report.contains("ReadOnlyImageResource has an Edit page, which its store `")
            && report.contains("ReadOnlyLibrary` can't serve: the store's capabilities don't name `update`"),
        "{report}"
    );
    assert!(
        report.contains("ReadOnlyImageResource has a delete action, which its store `")
            && report.contains("don't name `delete`"),
        "{report}"
    );
}

#[test]
fn an_impersonate_action_in_a_panel_without_impersonation_fails_the_boot_naming_the_resource() {
    let panel = Panel::new(any_user::<User>)
        .renderer::<Fixture>()
        .resource::<StaffResource>();
    let panic = catch_unwind(AssertUnwindSafe(|| assert_panel_boots(&panel))).expect_err("the panel boots");
    let report = panic.downcast::<String>().expect("the report");
    assert!(
        report.contains("the `users` resource's `ImpersonateAction` acts as another user")
            && report.contains("add `impersonation()` to the panel"),
        "{report}"
    );
    assert_panel_boots(&panel.impersonation());
}

#[test]
fn a_hosts_own_action_named_impersonate_boots_without_impersonation() {
    assert_panel_boots(
        &Panel::new(any_user::<User>)
            .renderer::<Fixture>()
            .resource::<TeamResource>(),
    );
}

#[laravel::test(app = create)]
async fn the_list_pages_the_stores_records_with_what_each_user_may_do(app: Application) {
    hold(&app, &["saigon", "cover", "hanoi"]).await;
    app.halogen()
        .index::<ImageResource>()
        .acting_as(&EDITOR)
        .await
        .assert_ok()
        .assert_halogen()
        .component("Halogen/Resources/Index")
        .equals("records.total", 3)
        .equals("records.data.0.name", "cover")
        .equals("records.data.1.name", "hanoi")
        .equals("records.data.1.size", 300)
        .equals("can.cover", json!(["view", "update", "delete"]));
    app.get("/admin/media?page=2")
        .acting_as(&WRITER)
        .await
        .assert_ok()
        .assert_halogen()
        .component("Halogen/Resources/Index")
        .equals("records.data.0.name", "saigon")
        .missing("records.data.0.size")
        .equals("can.saigon", json!([]));
}

#[laravel::test(app = create)]
async fn a_page_that_the_store_cant_serve_isnt_there(app: Application) {
    hold(&app, &["cover.jpg"]).await;
    app.halogen()
        .create::<ImageResource>()
        .acting_as(&EDITOR)
        .await
        .assert_not_found();
}

#[laravel::test(app = create)]
async fn an_editor_renames_an_image_through_the_store(app: Application) {
    hold(&app, &["cover.jpg"]).await;
    let events = event::fake();
    app.halogen()
        .edit::<ImageResource>("cover.jpg")
        .acting_as(&EDITOR)
        .await
        .assert_ok()
        .assert_halogen()
        .component("Halogen/Resources/Edit")
        .equals("record.name", "cover.jpg")
        .equals("record.version", "1");
    app.halogen()
        .update_raw::<ImageResource>("cover.jpg", json!({ "name": "hero.jpg", "version": "1" }))
        .acting_as(&EDITOR)
        .await
        .assert_redirect();
    assert_eq!(names(&app).await, ["hero.jpg"]);
    assert_write_event::<RecordUpdated>(&events, |event| {
        event.resource == "media"
            && event.key == "hero.jpg"
            && event.change("name").is_some_and(|change| change.old == "cover.jpg")
    });
}

#[laravel::test(app = create)]
async fn a_save_over_a_newer_version_writes_nothing(app: Application) {
    hold(&app, &["cover.jpg"]).await;
    app.resolve::<Library>().await.images.lock().unwrap()[0].revision = 2;
    app.halogen()
        .update_raw::<ImageResource>("cover.jpg", json!({ "name": "hero.jpg", "version": "1" }))
        .acting_as(&EDITOR)
        .await;
    assert_eq!(names(&app).await, ["cover.jpg"]);
}

#[laravel::test(app = create)]
async fn a_writer_can_neither_rename_nor_delete(app: Application) {
    hold(&app, &["cover.jpg"]).await;
    app.halogen()
        .edit::<ImageResource>("cover.jpg")
        .acting_as(&WRITER)
        .await
        .assert_forbidden();
    app.halogen()
        .update::<ImageResource>("cover.jpg", FormData::new().set(Image::name, "hero.jpg".to_owned()))
        .acting_as(&WRITER)
        .from("/admin/media")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Danger, "This action is unauthorized.");
    app.halogen()
        .call_action::<ImageResource, DeleteAction>("cover.jpg", ())
        .acting_as(&WRITER)
        .await
        .assert_forbidden();
    assert_eq!(names(&app).await, ["cover.jpg"]);
}

#[laravel::test(app = create)]
async fn an_editor_deletes_an_image_through_the_store(app: Application) {
    hold(&app, &["cover.jpg", "hanoi.png"]).await;
    let events = event::fake();
    app.halogen()
        .call_action::<ImageResource, DeleteAction>("cover.jpg", ())
        .acting_as(&EDITOR)
        .await
        .assert_redirect();
    assert_eq!(names(&app).await, ["hanoi.png"]);
    assert_write_event::<RecordDeleted>(&events, |event| event.resource == "media" && event.key == "cover.jpg");
}

#[laravel::test(app = create)]
async fn a_key_that_the_store_doesnt_find_is_not_found(app: Application) {
    hold(&app, &["cover.jpg"]).await;
    app.halogen()
        .show::<ImageResource>("missing.png")
        .acting_as(&EDITOR)
        .await
        .assert_not_found();
}

#[laravel::test(app = create)]
async fn a_collections_run_leaves_out_the_images_changed_since_the_list_showed_them(app: Application) {
    hold(&app, &["cover.jpg", "hanoi.png"]).await;
    app.resolve::<Library>().await.images.lock().unwrap()[1].revision = 2;
    app.halogen()
        .versions([("cover.jpg", json!("1")), ("hanoi.png", json!("1"))])
        .call_bulk_collection_action::<ImageResource, Shortlist>(["cover.jpg", "hanoi.png"], ())
        .acting_as(&EDITOR)
        .from("/admin/media")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_outcome("hanoi.png", schema::Outcome::Rejected);
    assert_eq!(*SHORTLISTED.lock().unwrap(), ["cover.jpg"]);
}

#[laravel::test(app = create)]
async fn a_form_without_the_version_check_keeps_its_own_version_field(app: Application) {
    app.halogen()
        .update_raw::<ReleaseResource>("halogen", json!({ "version": "0.2.0" }))
        .acting_as(&WRITER)
        .await
        .assert_redirect();
    let releases = app.resolve::<Releases>().await;
    assert_eq!(releases.releases.lock().unwrap()[0].version, "0.2.0");
}

#[laravel::test(app = create)]
async fn a_save_that_the_store_holds_keeps_its_files_when_a_listener_fails_after(app: Application) {
    let local = storage::fake("local").unwrap();
    hold(&app, &["cover.jpg"]).await;
    let uploaded = app
        .post("/admin/uploads")
        .acting_as(&EDITOR)
        .header("accept", "application/json")
        .form([("resource", "media"), ("record", "cover.jpg"), ("field", "original")])
        .attach("file", Attachment::fake("cover-original.pdf", 4))
        .await;
    uploaded.assert_ok();
    let token = uploaded.json()["token"]
        .as_str()
        .expect("the upload's token")
        .to_owned();

    app.halogen()
        .update_raw::<ImageResource>(
            "cover.jpg",
            json!({ "name": "broken.jpg", "original": token, "version": "1" }),
        )
        .acting_as(&EDITOR)
        .with_cookies_from(&uploaded)
        .await
        .assert_redirect();

    let library = app.resolve::<Library>().await;
    let original = library.images.lock().unwrap()[0].original.clone();
    let original = original.expect("the store holds the original");
    assert!(original.starts_with("originals/"), "{original}");
    local.assert_exists(&original).await;
}
