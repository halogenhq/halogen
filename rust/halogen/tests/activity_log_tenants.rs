//! Two panels share a library. Each chooses its own actions and keeps its own activity log.
//! The archive opts out of logging and has no timeline.

use std::sync::Mutex;

use halogen::action::{Actions, BulkActions, DeleteAction};
use halogen::activity_log::{ActivityQuery, ActivityRecord, ActivityTimelinePage, NewActivity, StoredActivity};
use halogen::form::{Form, TextInput};
use halogen::store::{ActivityLogStore, Capability, RecordStore};
use halogen::table::{SourcePage, SourceQuery, Table, TableSource, TextColumn};
use halogen::testing::AssertableHalogenPage;
use halogen::testing::prelude::*;
use halogen::{
    Action, ActionDefinition, ActionResult, Admin, BulkCollectionAction, Panel, PanelId, ResourcePage, Row, Status,
    any_user, is_panel, schema,
};
use laravel::auth::Access;
use laravel::inertia::ScrollMetadata;
use laravel::testing::prelude::*;
use serde::Serialize;
use serde_json::Value;

pub mod support;

use support::renderer::Fixture;
use support::{EDITOR, User, WRITER, Write};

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

static FEATURED: Mutex<Vec<&'static str>> = Mutex::new(Vec::new());

/// Features an image on the website's front page: one definition, written once for every resource of
/// the library's images, with its authorization and its toast the same in each panel.
#[derive(Action)]
pub struct Feature;

impl Action for Feature {
    type Model = Image;
    type User = User;
    type Input = ();

    fn definition(definition: ActionDefinition<Image, ()>) -> ActionDefinition<Image, ()> {
        definition.label("Feature").icon(schema::Icon::Star)
    }

    async fn authorize(user: &User, _image: &Image) -> laravel::Result<Access> {
        Ok(if user.is_editor {
            Access::allow()
        } else {
            Access::deny("Only the staff features images.")
        })
    }

    async fn handle(_image: &mut Image, _user: &User, _input: ()) -> laravel::Result<ActionResult> {
        let panel = if is_panel::<Write>() { Write::ID } else { Admin::ID };
        FEATURED.lock().unwrap().push(panel);
        Ok(ActionResult::success("Featured."))
    }
}

/// Retires an image from the library, which only the staff's panel offers.
#[derive(Action)]
pub struct Retire;

impl Action for Retire {
    type Model = Image;
    type User = User;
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

impl BulkCollectionAction for Shortlist {
    type Model = Image;
    type User = User;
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

    fn view_header_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<DeleteAction>()
    }
}

/// The library's images again, under a resource whose writes the activity log leaves out.
#[halogen::resource(
    store = Library,
    policy = ImagePolicy,
    user = User,
    slug = "archive",
    without_create_page,
    without_edit_page,
    without_activity_log
)]
impl halogen::StoreHooks for ArchiveResource {
    fn form(form: Form<Image>) -> Form<Image> {
        form.components((TextInput::new(Image::name),))
    }

    fn table(table: Table<Image>) -> Table<Image> {
        table.columns((TextColumn::new(Image::name),))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<Feature>().add::<DeleteAction>()
    }
}

/// The entries that [`Log`] holds, in the order they were written, shared by every test of the file.
static ENTRIES: Mutex<Vec<(String, NewActivity)>> = Mutex::new(Vec::new());

/// The activity log's table, in memory, a model only to name its table to `halogen:doctor`.
#[laravel::model::model(table = "activity_log")]
struct Log {
    id: i64,
}

impl Log {
    fn stored(id: &str, entry: &NewActivity) -> StoredActivity<User> {
        StoredActivity {
            id: id.to_owned(),
            actor: None,
            origin: entry.origin.clone(),
            resource: entry.resource.clone(),
            record_key: entry.record_key.clone(),
            record_title: entry.record_title.clone(),
            event: entry.event.clone(),
            batch: entry.batch.clone(),
            batch_size: None,
            tenant: entry.tenant.clone(),
            changes: entry.changes.clone(),
            restored_from: entry.restored_from.clone(),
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

    async fn find(_panel: &str, ids: &[String]) -> laravel::Result<Vec<StoredActivity<User>>> {
        let entries = ENTRIES.lock().unwrap();
        Ok(entries
            .iter()
            .filter(|(id, _)| ids.contains(id))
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
        .resource::<ImageResource>()
        .activity_log::<Log>()
}

fn write() -> Panel<User, Write> {
    Panel::new(any_user::<User>)
        .id::<Write>()
        .path("/write")
        .renderer::<Fixture>()
        .resource::<ImageResource>()
        .resource::<ArchiveResource>()
        .activity_log::<Log>()
}

fn create() -> Application {
    support::configure(admin())
        .with_services(|app| {
            app.instance(Library::default());
        })
        .with_providers(|providers| {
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

#[laravel::test(app = create)]
async fn a_test_reads_the_log_of_the_panel_that_its_requests_go_to(app: Application) {
    hold(&app, &["shared.jpg", "portal.jpg"]).await;
    app.halogen()
        .call_action::<ImageResource, DeleteAction>("shared.jpg", ())
        .acting_as(&EDITOR)
        .await
        .assert_redirect();
    app.halogen()
        .assert_activity_logged::<ImageResource>("shared.jpg", |entry| entry.tenant.is_none())
        .await;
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
        .panel::<Write>()
        .show::<ImageResource>("logged.jpg")
        .acting_as(&EDITOR)
        .await;
    logged.assert_halogen().equals("hasActivity", true);
    let archived = app
        .halogen()
        .panel::<Write>()
        .show::<ArchiveResource>("archived.jpg")
        .acting_as(&EDITOR)
        .await;
    archived.assert_halogen().missing("hasActivity").missing("activity");

    app.halogen()
        .panel::<Write>()
        .call_action::<ArchiveResource, DeleteAction>("archived.jpg", ())
        .acting_as(&EDITOR)
        .await
        .assert_redirect();
    app.halogen()
        .panel::<Write>()
        .assert_activity_not_logged::<ArchiveResource>("archived.jpg")
        .await;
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

#[laravel::test(app = create)]
async fn each_panel_shows_the_action_as_it_configures_it(app: Application) {
    hold(&app, &["cover"]).await;
    assert_eq!(
        ImageResource::url(ResourcePage::View("cover")).unwrap(),
        "http://localhost/admin/media/cover"
    );
    assert_eq!(
        ImageResource::url_in::<Write>(ResourcePage::View("cover")).unwrap(),
        "http://localhost/write/media/cover"
    );
    app.get("/write/media").acting_as(&EDITOR).await.assert_ok();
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
    hold(&app, &["cover"]).await;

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
        .call_action::<ArchiveResource, Feature>("cover", ())
        .acting_as(&EDITOR)
        .await
        .assert_redirect();
    assert_eq!(*FEATURED.lock().unwrap(), ["admin", "write", "write"]);

    app.halogen()
        .call_action::<ImageResource, Feature>("cover", ())
        .acting_as(&WRITER)
        .await
        .assert_forbidden();
    app.halogen()
        .panel::<Write>()
        .call_action::<ImageResource, Feature>("cover", ())
        .acting_as(&WRITER)
        .await
        .assert_forbidden();
}

#[laravel::test(app = create)]
async fn a_run_posted_to_a_panel_that_didnt_add_the_action_is_not_found(app: Application) {
    hold(&app, &["cover"]).await;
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
        .call_action::<ArchiveResource, Feature>("cover", ())
        .acting_as(&EDITOR)
        .await
        .assert_not_found();
}
