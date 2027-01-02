//! A resource over a record store, which the reference app's Media library stands on: its list and
//! pages under its policy, the columns that a policy shows, a field named `version`, a
//! collection's run on the records as the list showed them, the files that a save keeps once the store
//! holds it, and the boot's refusal of a page or an action that its store can't serve, of an action
//! that its HTTP API opens and it doesn't run, or of an `ImpersonateAction` in a panel without
//! impersonation, which it finds by its type rather than by its
//! name, and a plugin's resource over a store of its own, for whatever user the application has. The
//! stores live in memory here, so that the panel's guarantees are tested apart from a disk
//! or a directory. The Media library's tests in The Forge cover its writes, their version check and
//! their events.

use std::sync::Mutex;
use std::time::Duration;

use halogen::accounts::HasImpersonation;
use halogen::action::{
    Actions, BulkActions, DeleteAction, DeleteBulkAction, EditAction, ImpersonateAction, ViewAction,
};
use halogen::ai::Scope;
use halogen::api::{Api, ApiAccess};
use halogen::entries::{Infolist, TextEntry};
use halogen::events::RecordUpdated;
use halogen::form::{FileUpload, Form, Section, Select, TextInput};
use halogen::records::{ListQuery, RecordList, ResourceError};
use halogen::store::{Capability, RecordStore, Stored};
use halogen::table::{SourcePage, SourceQuery, Table, TableSource, TextColumn};
use halogen::testing::prelude::*;
use halogen::testing::{FixtureUser, assert_panel_boots};
use halogen::widgets::TableWidget;
use halogen::{
    Action, ActionDefinition, ActionResult, BulkAction, BulkCollectionAction, Input, Notification, Page, PageTable,
    Panel, PanelId, PanelPage, PanelUser, Plugin, Row, Status, any_user, schema,
};
use laravel::auth::Access;
use laravel::event::Event;
use laravel::http::Download;
use laravel::http::client::Attachment;
use laravel::storage;
use laravel::stream;
use laravel::testing::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

pub mod support;

use support::access_tokens::AccessTokens;
use support::renderer::Fixture;
use support::{EDITOR, User, WRITER, boot_report, version_tag};

impl HasImpersonation for User {
    async fn find_for_impersonation(_id: i64) -> laravel::Result<Option<User>> {
        Ok(None)
    }
}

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

impl TableSource<User> for Library {
    type Row = Image;

    const SORTABLE: &'static [&'static str] = &["name"];

    async fn records(&self, query: &SourceQuery, _user: &User) -> laravel::Result<SourcePage<Image>> {
        let mut images = self.images.lock().unwrap().clone();
        images.sort_by(|a, b| a.name.cmp(&b.name));
        let total = images.len() as u64;
        Ok(SourcePage::new(
            images
                .into_iter()
                .skip(usize::try_from(query.offset()).unwrap())
                .take(usize::try_from(query.per_page).unwrap())
                .collect(),
        )
        .total(total))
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
impl halogen::StoreHooks for ImageResource {
    fn form(form: Form<Image>) -> Form<Image> {
        form.components((
            TextInput::new(Image::name).required(),
            FileUpload::new(Image::original)
                .disk("local")
                .directory("originals")
                .max_size(20 * 1024),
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
        actions.add_collection::<Shortlist>().add::<Archive>()
    }
}

#[derive(Action)]
struct Archive;

impl BulkAction for Archive {
    type Model = Image;
    type User = User;
    type Input = ();

    fn definition(definition: ActionDefinition<Image, ()>) -> ActionDefinition<Image, ()> {
        definition.label("Archive")
    }

    async fn authorize(_user: &User, _image: &Image) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(image: &mut Image, user: &User, _input: &()) -> laravel::Result<()> {
        tokio::time::advance(Duration::from_millis(10_001)).await;
        laravel::resolve::<Library>().await?.delete(&image.name, user).await
    }
}

/// The library under a page of the host's own, with what each row offers.
struct Wall;

impl PanelPage for Wall {
    type User = User;
    const SLUG: &'static str = "wall";

    fn title() -> halogen::i18n::Label {
        "Wall".into()
    }
}

impl Page for Wall {
    type Data = ();

    async fn authorize(_user: &User) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    fn components(form: Form<()>) -> Form<()> {
        form
    }

    fn table() -> Option<PageTable<User>> {
        Some(PageTable::resource(
            TableWidget::<ImageResource>::new().record_actions(),
        ))
    }
}

/// Everyone renames the images here, and the editors alone see how large each one is.
pub struct DarkroomPolicy;

impl DarkroomPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        false
    }

    pub fn update(_user: &User, _image: &Image) -> bool {
        true
    }

    pub fn delete(_user: &User, _image: &Image) -> bool {
        false
    }
}

#[halogen::resource(store = Library, policy = DarkroomPolicy, user = User, slug = "darkroom", without_create_page)]
impl halogen::StoreHooks for DarkroomResource {
    fn form(form: Form<Image>) -> Form<Image> {
        form.components((
            TextInput::new(Image::name).required(),
            Section::new("Print")
                .visible_for(ImagePolicy::view_size)
                .schema((TextEntry::new(Image::size).url_with(|image: &Image| format!("/prints/{}", image.size)),)),
        ))
    }

    fn table(table: Table<Image>) -> Table<Image> {
        table.columns((TextColumn::new(Image::name).sortable(),)).paginated([2])
    }
}

/// The images that the last [`Shortlist`] ran on.
static SHORTLISTED: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// Shortlists the selected images together, as the list showed them.
#[derive(Action)]
pub struct Shortlist;

impl BulkCollectionAction for Shortlist {
    type Model = Image;
    type User = User;
    type Input = ();

    fn definition(definition: ActionDefinition<Image, ()>) -> ActionDefinition<Image, ()> {
        definition
            .label("Shortlist")
            .visible_with(|image| image.size < 300)
            .requires_version()
    }

    async fn authorize(_user: &User, _image: &Image) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(images: &mut [Image], _user: &User, _input: &()) -> laravel::Result<ActionResult> {
        *SHORTLISTED.lock().unwrap() = images.iter().map(|image| image.name.clone()).collect();
        Ok(ActionResult::success("Shortlisted."))
    }
}

/// A release, whose form has a field named `version`, a value like any other.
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
        Ok(SourcePage::new(rows).total(total))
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
        true
    }
}

#[halogen::resource(
    store = Releases,
    policy = ReleasePolicy,
    user = User,
    without_create_page
)]
impl halogen::StoreHooks for ReleaseResource {
    fn form(form: Form<Release>) -> Form<Release> {
        form.components((TextInput::new(Release::version).required(),))
    }

    fn table(table: Table<Release>) -> Table<Release> {
        table.columns((TextColumn::new(Release::name),))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions
            .add::<EditAction>()
            .add_with::<DeleteAction>(DeleteAction::delete_with(Self::withdraw))
            .add::<SignRelease>()
    }

    fn api() -> ApiAccess<Self> {
        ApiAccess::read()
    }
}

/// The signature that a release's notes go out with.
#[derive(Input, Serialize, Deserialize)]
pub struct SignatureInput {
    signature: String,
}

/// Downloads a release's notes, signed with the file that its modal uploads.
#[derive(Action)]
pub struct SignRelease;

impl Action for SignRelease {
    type Model = Release;
    type User = User;
    type Input = SignatureInput;

    fn definition(definition: ActionDefinition<Release, SignatureInput>) -> ActionDefinition<Release, SignatureInput> {
        definition
            .downloads()
            .schema((FileUpload::new(SignatureInput::signature)
                .disk("local")
                .directory("signatures")
                .required(),))
    }

    async fn authorize(_user: &User, _release: &Release) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(release: &mut Release, _user: &User, input: SignatureInput) -> laravel::Result<ActionResult> {
        Ok(ActionResult::download(Download::stream(
            format!("{}.txt", release.name),
            stream::iter([input.signature]),
        )))
    }
}

/// The releases that a delete withdrew.
static WITHDRAWN: Mutex<Vec<String>> = Mutex::new(Vec::new());

impl ReleaseResource {
    /// Withdraws a release, whose record stays.
    async fn withdraw(release: Release, _user: &User) -> laravel::Result<()> {
        WITHDRAWN.lock().unwrap().push(release.name);
        Ok(())
    }
}

/// The library as a resource that keeps its Edit page, though its store can't update.
pub struct ReadOnlyLibrary;

impl TableSource<User> for ReadOnlyLibrary {
    type Row = Image;

    const SORTABLE: &'static [&'static str] = &["name"];

    async fn records(&self, _query: &SourceQuery, _user: &User) -> laravel::Result<SourcePage<Image>> {
        Ok(SourcePage::new(Vec::new()).total(0))
    }
}

impl RecordStore<User> for ReadOnlyLibrary {
    const CAPABILITIES: &'static [Capability] = &[Capability::Find];

    async fn find(&self, _key: &str, _user: &User) -> laravel::Result<Option<Image>> {
        Ok(None)
    }
}

/// The images with the Edit page that the library serves, and no form to fill it.
#[halogen::resource(store = Library, policy = ImagePolicy, user = User, slug = "formless", without_create_page)]
impl halogen::StoreHooks for FormlessImageResource {
    fn table(table: Table<Image>) -> Table<Image> {
        table.columns((TextColumn::new(Image::name),))
    }
}

#[halogen::resource(store = ReadOnlyLibrary, policy = ImagePolicy, user = User, without_create_page)]
impl halogen::StoreHooks for ReadOnlyImageResource {
    fn form(form: Form<Image>) -> Form<Image> {
        form.components((TextInput::new(Image::name),))
    }

    fn table(table: Table<Image>) -> Table<Image> {
        table.columns((TextColumn::new(Image::name),))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<EditAction>().add::<DeleteAction>()
    }

    fn api() -> ApiAccess<Self> {
        ApiAccess::read().bulk_action::<DeleteBulkAction>()
    }
}

/// The images that a delete put on the shelf.
static SHELVED: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// Shelves an image, whose record stays.
async fn shelve(image: Image, _user: &User) -> laravel::Result<()> {
    SHELVED.lock().unwrap().push(image.name);
    Ok(())
}

/// The images whose Edit page shelves one, where its row deletes it.
#[halogen::resource(store = Library, policy = ImagePolicy, user = User, slug = "shelf", without_create_page)]
impl halogen::StoreHooks for ShelfResource {
    fn form(form: Form<Image>) -> Form<Image> {
        form.components((TextInput::new(Image::name),))
    }

    fn table(table: Table<Image>) -> Table<Image> {
        table.columns((TextColumn::new(Image::name),))
    }

    fn edit_header_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add_with::<DeleteAction>(DeleteAction::delete_with(shelve))
    }
}

/// The images whose row shelves one, beside the default Delete of the Edit page.
#[halogen::resource(store = Library, policy = ImagePolicy, user = User, slug = "half-shelf", without_create_page)]
impl halogen::StoreHooks for HalfShelfResource {
    fn form(form: Form<Image>) -> Form<Image> {
        form.components((TextInput::new(Image::name),))
    }

    fn table(table: Table<Image>) -> Table<Image> {
        table.columns((TextColumn::new(Image::name),))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add_with::<DeleteAction>(DeleteAction::delete_with(shelve))
    }
}

/// The images that the row and the Edit page shelve alike.
#[halogen::resource(store = Library, policy = ImagePolicy, user = User, slug = "whole-shelf", without_create_page)]
impl halogen::StoreHooks for WholeShelfResource {
    fn form(form: Form<Image>) -> Form<Image> {
        form.components((TextInput::new(Image::name),))
    }

    fn table(table: Table<Image>) -> Table<Image> {
        table.columns((TextColumn::new(Image::name),))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add_with::<DeleteAction>(DeleteAction::delete_with(shelve))
    }

    fn edit_header_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add_with::<DeleteAction>(DeleteAction::delete_with(shelve))
    }
}

/// Counts what its closures shelve, each in a list of its own.
fn shelving(on: &'static str) -> impl for<'a> halogen::DeleteWrite<'a, Image, User> + Send + Sync + 'static {
    move |image: Image, _user: &User| async move {
        SHELVED.lock().unwrap().push(format!("{on}: {}", image.name));
        Ok(())
    }
}

/// The images whose two Deletes are one closure over two shelves.
#[halogen::resource(store = Library, policy = ImagePolicy, user = User, slug = "two-shelves", without_create_page)]
impl halogen::StoreHooks for TwoShelvesResource {
    fn form(form: Form<Image>) -> Form<Image> {
        form.components((TextInput::new(Image::name),))
    }

    fn table(table: Table<Image>) -> Table<Image> {
        table.columns((TextColumn::new(Image::name),))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add_with::<DeleteAction>(DeleteAction::delete_with(shelving("left")))
    }

    fn edit_header_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add_with::<DeleteAction>(DeleteAction::delete_with(shelving("right")))
    }
}

/// The images that the row shelves, with no Edit page for another Delete.
#[halogen::resource(
    store = Library,
    policy = ImagePolicy,
    user = User,
    slug = "rows-alone",
    without_create_page,
    without_edit_page
)]
impl halogen::StoreHooks for RowsAloneResource {
    fn form(form: Form<Image>) -> Form<Image> {
        form.components((TextInput::new(Image::name),))
    }

    fn table(table: Table<Image>) -> Table<Image> {
        table.columns((TextColumn::new(Image::name),))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add_with::<DeleteAction>(DeleteAction::delete_with(shelve))
    }
}

struct CaptionsInput;

impl halogen::custom::CustomField for CaptionsInput {
    const COMPONENT: &'static str = "CaptionsInput";
    type Props = ();
    type Value = Vec<String>;
}

/// An image's captions, which a plugin's table would hold.
struct Captions;

impl halogen::form::RelatedValue<Image> for Captions {
    type Value = Vec<String>;

    async fn load(&self, records: &[&Image], _read: &halogen::form::Read) -> laravel::Result<Vec<Vec<String>>> {
        Ok(vec![Vec::new(); records.len()])
    }

    async fn save(
        &self,
        _record: &Image,
        _value: Vec<String>,
        _save: &halogen::form::Save<'_>,
    ) -> laravel::Result<Option<halogen::form::Change>> {
        Ok(None)
    }
}

#[halogen::resource(
    store = ReadOnlyLibrary,
    policy = ImagePolicy,
    user = User,
    slug = "captioned-images",
    without_create_page,
    without_edit_page
)]
impl halogen::StoreHooks for CaptionedImageResource {
    fn form(form: Form<Image>) -> Form<Image> {
        use halogen::custom::CustomField;
        form.components((CaptionsInput::related("captions", (), Captions),))
    }

    fn table(table: Table<Image>) -> Table<Image> {
        table.columns((TextColumn::new(Image::name),))
    }
}

#[halogen::resource(
    store = ReadOnlyLibrary,
    policy = ImagePolicy,
    user = User,
    slug = "described-images",
    without_create_page,
    without_edit_page
)]
impl halogen::StoreHooks for DescribedImageResource {
    fn form(form: Form<Image>) -> Form<Image> {
        form.components((Select::new(Image::name)
            .descriptions([("sunset.jpg", "Over the bay.")])
            .options([("harbour.jpg", "Harbour")]),))
    }

    fn table(table: Table<Image>) -> Table<Image> {
        table.columns((TextColumn::new(Image::name),))
    }
}

/// The staff, as a directory outside the application's database lists them.
pub struct Directory;

impl TableSource<User> for Directory {
    type Row = User;

    const SORTABLE: &'static [&'static str] = &["id"];

    async fn records(&self, _query: &SourceQuery, _user: &User) -> laravel::Result<SourcePage<User>> {
        Ok(SourcePage::new(vec![EDITOR, WRITER]).total(2))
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
impl halogen::StoreHooks for StaffResource {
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

impl Action for Impersonate {
    type Model = User;
    type User = User;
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
impl halogen::StoreHooks for TeamResource {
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

/// What the press kit asks of the application's user.
pub trait PressUser: PanelUser {
    /// Whether the user withdraws a handout.
    fn handles_press(&self) -> bool;
}

impl PressUser for User {
    fn handles_press(&self) -> bool {
        self.is_editor
    }
}

impl PressUser for FixtureUser {
    fn handles_press(&self) -> bool {
        false
    }
}

/// A file that the press may download.
#[derive(Clone, Serialize, Row)]
pub struct Handout {
    #[row(key)]
    name: String,
    title: String,
}

#[derive(Default)]
pub struct Handouts {
    handouts: Mutex<Vec<Handout>>,
}

impl<U: PressUser> TableSource<U> for Handouts {
    type Row = Handout;

    const SORTABLE: &'static [&'static str] = &["name"];

    async fn records(&self, _query: &SourceQuery, _user: &U) -> laravel::Result<SourcePage<Handout>> {
        let rows = self.handouts.lock().unwrap().clone();
        let total = rows.len() as u64;
        Ok(SourcePage::new(rows).total(total))
    }
}

impl<U: PressUser> RecordStore<U> for Handouts {
    const CAPABILITIES: &'static [Capability] = &[Capability::Find, Capability::Delete];

    async fn find(&self, key: &str, _user: &U) -> laravel::Result<Option<Handout>> {
        Ok(self
            .handouts
            .lock()
            .unwrap()
            .iter()
            .find(|handout| handout.name == key)
            .cloned())
    }

    async fn delete(&self, key: &str, _user: &U) -> laravel::Result<()> {
        self.handouts.lock().unwrap().retain(|handout| handout.name != key);
        Ok(())
    }
}

pub struct HandoutPolicy;

impl HandoutPolicy {
    pub fn view_any<U: PressUser>(_user: &U) -> bool {
        true
    }

    pub fn view<U: PressUser>(_user: &U, _handout: &Handout) -> bool {
        true
    }

    pub fn create<U: PressUser>(_user: &U) -> bool {
        false
    }

    pub fn update<U: PressUser>(_user: &U, _handout: &Handout) -> bool {
        false
    }

    pub fn delete<U: PressUser>(user: &U, _handout: &Handout) -> bool {
        user.handles_press()
    }
}

#[halogen::resource(store = Handouts, policy = HandoutPolicy, without_create_page, without_edit_page)]
impl<U: PressUser> halogen::StoreHooks for HandoutResource<U> {
    fn form(form: Form<Handout>) -> Form<Handout> {
        form
    }

    fn table(table: Table<Handout>) -> Table<Handout> {
        table.columns((TextColumn::new(Handout::title),))
    }

    fn infolist(infolist: Infolist<Handout>) -> Infolist<Handout> {
        infolist.components((TextEntry::new(Handout::title),))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<ViewAction>().add::<DeleteAction>()
    }
}

/// A plugin as a crate of its own ships it, which knows the application's user by its trait alone.
#[derive(Default)]
pub struct PressKit;

impl<U: PressUser, P: PanelId> Plugin<U, P> for PressKit {
    const ID: &'static str = "press-kit";
    const SCHEMA: u32 = schema::VERSION;
    type Config = ();

    fn register(&self, panel: Panel<U, P>, _config: &()) -> Panel<U, P> {
        panel.resource::<HandoutResource<U>>()
    }
}

fn panel() -> Panel<User> {
    Panel::new(any_user::<User>)
        .renderer::<Fixture>()
        .resource::<ImageResource>()
        .resource::<DarkroomResource>()
        .resource::<ReleaseResource>()
        .page::<Wall>()
}

fn create() -> Application {
    support::configure(panel())
        .with_services(|app| {
            app.instance(Library::default());
            app.instance(Releases::default());
        })
        .with_events(|events, _| {
            // A listener that fails once the store holds the image renamed `broken.jpg`.
            events.listen(async |event: Event<RecordUpdated>| -> laravel::Result<()> {
                if event.key == "broken.jpg" {
                    Err(laravel::Error::msg("the listener failed"))
                } else {
                    Ok(())
                }
            });
        })
        .create()
}

#[test]
fn a_store_that_writes_its_record_alone_refuses_a_related_field() {
    let panel = Panel::new(any_user::<User>)
        .renderer::<Fixture>()
        .resource::<CaptionedImageResource>();
    let report = boot_report(&panel);
    assert!(
        report.contains(
            "CaptionedImageResource's store writes the record alone, not the related value of its `captions` field"
        ),
        "{report}"
    );
}

#[test]
fn a_resource_without_a_form_boots_without_the_pages_that_fill_one() {
    let panel = Panel::new(any_user::<User>)
        .renderer::<Fixture>()
        .resource::<FormlessImageResource>();
    let report = boot_report(&panel);
    assert!(
        report.contains(
            "FormlessImageResource has an Edit page, whose form has no field: give the resource `fn form`, or leave \
             the page out with `without_edit_page`"
        ),
        "{report}"
    );
    assert!(!report.contains("a Create page, whose form"), "{report}");
}

#[test]
fn deletes_that_share_a_url_write_alike() {
    let shelf = || Panel::new(any_user::<User>).renderer::<Fixture>();
    for (slug, panel) in [
        ("shelf", shelf().resource::<ShelfResource>()),
        ("half-shelf", shelf().resource::<HalfShelfResource>()),
        ("two-shelves", shelf().resource::<TwoShelvesResource>()),
    ] {
        let report = boot_report(&panel);
        assert!(
            report.contains(&format!(
                "the resource `{slug}`'s `DeleteAction`s share one URL, and their `delete_with` differs"
            )),
            "{report}"
        );
    }
    assert_panel_boots(&shelf().resource::<WholeShelfResource>().resource::<RowsAloneResource>());
}

#[test]
fn a_stores_form_takes_the_forms_check() {
    let panel = Panel::new(any_user::<User>)
        .renderer::<Fixture>()
        .resource::<DescribedImageResource>();
    let report = boot_report(&panel);
    assert!(
        report.contains(
            "DescribedImageResource: `name` gives a description to `sunset.jpg`, which none of its options holds"
        ),
        "{report}"
    );
}

#[test]
fn an_edit_page_over_a_store_that_doesnt_update_fails_the_boot_naming_both() {
    let panel = Panel::new(any_user::<User>)
        .renderer::<Fixture>()
        .resource::<ReadOnlyImageResource>();
    let report = boot_report(&panel);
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
    assert!(
        report.contains(
            "ReadOnlyImageResource's `api` opens the bulk action `delete`, which the resource doesn't run: show \
             it in `toolbar_actions`"
        ),
        "{report}"
    );
}

#[test]
fn an_impersonate_action_in_a_panel_without_impersonation_fails_the_boot_naming_the_resource() {
    let panel = Panel::new(any_user::<User>)
        .renderer::<Fixture>()
        .resource::<StaffResource>();
    let report = boot_report(&panel);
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

fn with_the_press_kit() -> Application {
    support::configure(Panel::new(any_user::<User>).renderer::<Fixture>().plugin::<PressKit>())
        .with_services(|app| {
            app.instance(Handouts {
                handouts: Mutex::new(vec![Handout {
                    name: "logo".to_owned(),
                    title: "The logo".to_owned(),
                }]),
            });
        })
        .create()
}

#[laravel::test(app = with_the_press_kit)]
async fn a_plugins_store_resource_serves_the_applications_user_under_the_plugins_policy(app: Application) {
    app.get("/admin/handouts")
        .acting_as(&WRITER)
        .await
        .assert_ok()
        .assert_halogen()
        .component("Halogen/Resources/Index")
        .equals("records.data.0.title", "The logo")
        .equals("can.logo", json!(["view"]));
    app.halogen()
        .show::<HandoutResource<User>>("logo")
        .acting_as(&WRITER)
        .await
        .assert_ok()
        .assert_halogen()
        .component("Halogen/Resources/View")
        .equals("record.title", "The logo");

    let delete = || {
        app.halogen::<User>()
            .call_action::<HandoutResource<User>, DeleteAction>("logo", ())
    };
    delete().acting_as(&WRITER).await.assert_forbidden();
    let handouts = app.resolve::<Handouts>().await;
    assert_eq!(handouts.handouts.lock().unwrap().len(), 1);
    delete().acting_as(&EDITOR).await.assert_redirect();
    assert!(handouts.handouts.lock().unwrap().is_empty());
}

#[test]
fn a_plugins_store_resource_boots_for_each_user_type_of_its_trait() {
    assert_panel_boots(
        &Panel::new(any_user::<FixtureUser>)
            .renderer::<Fixture>()
            .plugin::<PressKit>(),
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
        .equals("can.cover", json!(["view", "update", "delete"]))
        .equals("bulkActions.hanoi", json!(["archive"]))
        .missing("recordVersions.hanoi");
    app.get("/admin/media?page=2")
        .acting_as(&WRITER)
        .await
        .assert_ok()
        .assert_halogen()
        .component("Halogen/Resources/Index")
        .equals("records.data.0.name", "saigon")
        .missing("records.data.0.size")
        .equals("can.saigon", json!([]))
        .equals("bulkActions.saigon", json!(["shortlist", "archive"]))
        .equals("recordVersions", json!({ "saigon": version_tag("saigon", "1") }));
}

#[laravel::test(app = create)]
async fn a_page_shows_the_stores_records_with_their_actions(app: Application) {
    hold(&app, &["cover"]).await;
    app.halogen()
        .page::<Wall>()
        .acting_as(&EDITOR)
        .await
        .assert_ok()
        .assert_halogen()
        .equals("table.records.data.0.name", "cover")
        .equals("table.can.cover", json!(["view", "update", "delete"]))
        .has("table.recordActions.cover.delete");
}

// One context checks, saves and reads through the door as often as it likes, each call with its own values.
#[laravel::test(app = create)]
async fn a_contexts_checks_saves_and_reads_keep_to_their_own_values(app: Application) -> laravel::Result<()> {
    hold(&app, &["saigon", "cover", "hanoi"]).await;
    let names = |list: &RecordList| -> Vec<String> { list.records.iter().map(|record| record.key.clone()).collect() };
    app.halogen::<User>()
        .scope(async || {
            let panel = halogen::panel::<User>().await?;
            let editor = EDITOR;
            let media = panel.records(&editor, "media").await?;
            let named = |name: &str| json!({ "name": name }).as_object().cloned().unwrap();

            let blank = media.check_update("cover", None, named("")).await;
            assert!(matches!(blank, Err(ResourceError::Invalid(_))), "{blank:?}");
            media.check_update("cover", None, named("cover.jpg")).await?;
            assert_eq!(media.read("cover").await?.key, "cover", "a check renames nothing");
            media.update("cover", None, named("cover.jpg")).await?;
            assert!(matches!(media.read("cover").await, Err(ResourceError::NotFound)));

            let first = media.list(ListQuery::default()).await?;
            let next = ListQuery::new().cursor(first.next.clone());
            let second = media.list(next).await?;
            assert_eq!(names(&first), ["cover.jpg", "hanoi"]);
            assert_eq!(names(&second), ["saigon"]);
            Ok(())
        })
        .await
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
async fn a_layouts_ability_hides_its_entries_on_the_pages_of_a_stores_record(app: Application) {
    hold(&app, &["hanoi.png"]).await;
    for (user, size, url) in [
        (EDITOR, Some(json!(100)), Some(json!("/prints/100"))),
        (WRITER, None, None),
    ] {
        let edit = app
            .halogen()
            .edit::<DarkroomResource>("hanoi.png")
            .acting_as(&user)
            .await;
        let view = app
            .halogen()
            .show::<DarkroomResource>("hanoi.png")
            .acting_as(&user)
            .await;
        for page in [edit.assert_halogen(), view.assert_halogen()] {
            assert_eq!(page.prop("record.name"), Some(&json!("hanoi.png")));
            assert_eq!(page.prop("record.size"), size.as_ref(), "{}", user.name);
            assert_eq!(page.prop("entryUrls.size"), url.as_ref(), "{}", user.name);
        }
    }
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
async fn an_in_request_bulk_run_finishes_the_current_image_and_leaves_the_rest_not_attempted(app: Application) {
    let images = ["cover.jpg", "hanoi.png", "loft.jpg", "stage.jpg"];
    hold(&app, &images).await;
    tokio::time::pause();
    let response = app
        .halogen()
        .call_bulk_action::<ImageResource, Archive>(images, ())
        .acting_as(&EDITOR)
        .from("/admin/media")
        .follow_redirects()
        .await;
    tokio::time::resume();

    response.assert_halogen().assert_notification(
        Notification::new("Archive: done for 2, skipped 2")
            .status(Status::Warning)
            .body("2 not attempted: out of time."),
    );
    let library = app.resolve::<Library>().await;
    let left = library.images.lock().unwrap();
    assert_eq!(
        left.iter().map(|image| image.name.as_str()).collect::<Vec<_>>(),
        images[2..]
    );
}

#[laravel::test(app = create)]
async fn a_collections_run_leaves_out_the_images_changed_since_the_list_showed_them(app: Application) {
    hold(&app, &["cover.jpg", "hanoi.png"]).await;
    app.resolve::<Library>().await.images.lock().unwrap()[1].revision = 2;
    app.halogen()
        .versions(["cover.jpg", "hanoi.png"].map(|name| (name, version_tag(name, "1"))))
        .call_bulk_collection_action::<ImageResource, Shortlist>(["cover.jpg", "hanoi.png"], ())
        .acting_as(&EDITOR)
        .from("/admin/media")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Shortlisted.");
    assert_eq!(*SHORTLISTED.lock().unwrap(), ["cover.jpg"]);
}

#[laravel::test(app = create)]
async fn a_field_named_version_saves_beside_the_version_of_its_record(app: Application) {
    let edit = app
        .halogen()
        .edit::<ReleaseResource>("halogen")
        .acting_as(&WRITER)
        .await
        .assert_halogen();
    edit.equals("record.version", "0.1.0");
    let opened = edit
        .prop("record.$version")
        .and_then(Value::as_str)
        .expect("the record's version");
    let save = |version: &str| {
        app.halogen()
            .versions([("halogen", opened)])
            .update_raw::<ReleaseResource>("halogen", json!({ "version": version }))
            .acting_as(&WRITER)
            .from("/admin/releases/halogen/edit")
            .follow_redirects()
    };
    save("0.2.0").await.assert_halogen().missing_flash("conflict");
    save("0.3.0")
        .await
        .assert_halogen()
        .flash("conflict.theirs.version", "0.2.0");
    let releases = app.resolve::<Releases>().await;
    assert_eq!(releases.releases.lock().unwrap()[0].version, "0.2.0");
}

#[laravel::test(app = create)]
async fn a_precognitive_delete_stops_before_the_write_that_replaces_it(app: Application) {
    let delete = || {
        app.halogen::<User>()
            .call_action::<ReleaseResource, DeleteAction>("halogen", ())
            .acting_as(&WRITER)
    };
    delete().precognitive().await.assert_successful_precognition();
    assert!(WITHDRAWN.lock().unwrap().is_empty());
    delete().await.assert_redirect();
    assert_eq!(*WITHDRAWN.lock().unwrap(), ["halogen"]);
}

#[laravel::test(app = create)]
async fn a_download_takes_the_file_that_its_modal_uploaded(app: Application) {
    let local = storage::fake("local").unwrap();
    let uploaded = app
        .post("/admin/uploads?resource=releases&record=halogen&action=sign-release&field=signature")
        .acting_as(&WRITER)
        .header("accept", "application/json")
        .attach("file", Attachment::fake("signature.pdf", 4))
        .await;
    uploaded.assert_ok();
    let signature = uploaded.json()["token"]
        .as_str()
        .expect("the upload's token")
        .to_owned();

    let started = app
        .halogen::<User>()
        .call_action::<ReleaseResource, SignRelease>("halogen", SignatureInput { signature })
        .acting_as(&WRITER)
        .with_cookies_from(&uploaded)
        .header("x-inertia", "true")
        .await;
    started.assert_status(409);
    let link = started.header("x-inertia-location").expect("the link").to_owned();
    let notes = app
        .get(link.as_str())
        .acting_as(&WRITER)
        .with_cookies_from(&uploaded)
        .await;
    notes.assert_ok().assert_download("halogen.txt");
    let stored = notes.text();
    assert!(stored.starts_with("signatures/"), "{stored}");
    local.assert_exists(&stored).await;
}

#[laravel::test(app = create)]
async fn an_image_whose_listener_fails_is_saved_with_its_files(app: Application) {
    let local = storage::fake("local").unwrap();
    hold(&app, &["cover.jpg"]).await;
    let uploaded = app
        .post("/admin/uploads?resource=media&record=cover.jpg&field=original")
        .acting_as(&EDITOR)
        .header("accept", "application/json")
        .attach("file", Attachment::fake("cover-original.pdf", 4))
        .await;
    uploaded.assert_ok();
    let token = uploaded.json()["token"]
        .as_str()
        .expect("the upload's token")
        .to_owned();

    app.halogen()
        .update_raw::<ImageResource>("cover.jpg", json!({ "name": "broken.jpg", "original": token }))
        .acting_as(&EDITOR)
        .with_cookies_from(&uploaded)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Image saved");

    let library = app.resolve::<Library>().await;
    let original = library.images.lock().unwrap()[0].original.clone();
    let original = original.expect("the store holds the original");
    assert!(original.starts_with("originals/"), "{original}");
    local.assert_exists(&original).await;
}

#[laravel::test(app = create)]
async fn an_upload_may_pass_laravels_limit_up_to_its_fields_max_size(app: Application) {
    storage::fake("local").unwrap();
    hold(&app, &["cover.jpg"]).await;
    let upload = |megabytes: usize| {
        app.post("/admin/uploads?resource=media&record=cover.jpg&field=original")
            .acting_as(&EDITOR)
            .header("accept", "application/json")
            .attach("file", Attachment::from_data(vec![0; megabytes << 20], "scan.raw"))
    };
    upload(20).await.assert_ok();
    upload(21).await.assert_status(413);
}

/// The library's images as prints, which a program may ask for, but whose print only the panel's pages download.
#[halogen::resource(store = Library, policy = ImagePolicy, user = User, slug = "prints", without_create_page)]
impl halogen::StoreHooks for PrintResource {
    fn form(form: Form<Image>) -> Form<Image> {
        form.components((TextInput::new(Image::name).required(),))
    }

    fn table(table: Table<Image>) -> Table<Image> {
        table.columns((TextColumn::new(Image::name),))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<EditAction>().add::<PrintImage>()
    }

    fn api() -> ApiAccess<Self> {
        ApiAccess::read().action::<PrintImage>()
    }
}

#[derive(Input, Serialize, Deserialize)]
pub struct PrintInput {
    copies: String,
}

/// Prints an image as a file, and renames it after its print.
#[derive(Action)]
pub struct PrintImage;

impl Action for PrintImage {
    type Model = Image;
    type User = User;
    type Input = PrintInput;

    fn definition(definition: ActionDefinition<Image, PrintInput>) -> ActionDefinition<Image, PrintInput> {
        definition
            .downloads()
            .schema((TextInput::new(PrintInput::copies).required(),))
    }

    async fn authorize(_user: &User, _image: &Image) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(image: &mut Image, _user: &User, input: PrintInput) -> laravel::Result<ActionResult> {
        image.name = format!("printed-{}", image.name);
        Ok(ActionResult::download(Download::stream(
            format!("{}.txt", image.name),
            stream::iter([input.copies]),
        )))
    }
}

fn printing() -> Application {
    let panel = Panel::new(any_user::<User>)
        .renderer::<Fixture>()
        .resource::<PrintResource>()
        .resource::<ReleaseResource>()
        .access_tokens::<AccessTokens>()
        .api(Api::new());
    support::configure(panel)
        .with_services(|app| {
            app.instance(Library::default());
            app.instance(Releases::default());
        })
        .create()
}

#[laravel::test(app = printing)]
async fn the_api_shows_a_field_named_version_beside_the_records_tag(app: Application) {
    let api = app.halogen::<User>().api(&WRITER).scopes([Scope::Read]);
    let read = api.get::<ReleaseResource>("halogen").await;
    read.assert_ok();
    assert_eq!(read.json()["version"], "0.1.0");
    assert!(read.header("etag").is_some());
}

#[laravel::test(app = printing)]
async fn the_api_refuses_an_action_that_answers_with_a_file_before_any_of_its_run(app: Application) {
    hold(&app, &["poster.jpg"]).await;
    let api = app.halogen::<User>().api(&EDITOR).scopes([Scope::Actions]);
    // An input that the modal refuses is refused the same, since nothing of the run starts.
    for input in [json!({ "copies": "2" }), json!({})] {
        api.action::<PrintImage>(json!({ "selection": { "keys": ["poster.jpg"] }, "input": input }))
            .await
            .assert_problem_status(406);
    }
    let images = app.resolve::<Library>().await.images.lock().unwrap().clone();
    assert_eq!(
        images
            .iter()
            .map(|image| (image.name.as_str(), image.revision))
            .collect::<Vec<_>>(),
        [("poster.jpg", 1)]
    );
}
