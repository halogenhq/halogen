//! A publisher whose editors, imprints and collections have UUID keys and no `updated_at`, which nothing of The Forge
//! has, with its cache, its workflows and its batches in the database, whose `string` columns hold 255 characters.
//! Another of its panels names an imprint by its own name in the URL, and bills it.

use halogen::form::{Form, Select, TextInput};
use halogen::import::{DurableImport, ImportAction, ImportColumn};
use halogen::relation_manager::RelationManagers;
use halogen::table::{Table, TextColumn};
use halogen::testing::ImportMapping;
use halogen::testing::prelude::*;
use halogen::{BillingProvider, HasTenants, Notification, Panel, Tenant, any_user};
use halogen_react::React;
use laravel::auth::{Authenticatable, RememberToken, policy};
use laravel::db::{Json, seeder};
use laravel::hash::PasswordHash;
use laravel::http::{Request, Response};
use laravel::model::{BelongsToMany, HasMany, Users, create, model};
use laravel::str::{Ulid, Uuid};
use laravel::testing::prelude::*;
use laravel::time::{Timestamp, ToSpan};
use laravel::workflow::Status;
use laravel::{notification, queue, workflow};
use serde_json::Value;

laravel::db::migrations!(fn migrations = "tests/keys/migrations");

#[model]
#[derive(Authenticatable)]
pub struct Editor {
    pub id: Uuid,
    pub name: String,
    pub email: String,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    pub is_active: bool,
}

#[model]
pub struct Imprint {
    pub id: Uuid,
    pub name: String,
}

#[model]
pub struct Collection {
    pub id: Uuid,
    pub title: String,

    #[has_many]
    pub books: HasMany<Book>,
    #[belongs_to_many]
    pub genres: BelongsToMany<Genre>,
}

#[model]
pub struct Genre {
    pub id: Uuid,
    pub name: String,
}

#[model]
pub struct Book {
    pub id: Uuid,
    pub collection_id: Uuid,
    pub title: String,
}

#[model(table = "notifications")]
#[derive(halogen::DatabaseNotificationStore)]
#[database_notification(user = Editor)]
pub struct EditorNotification {
    pub id: Ulid,
    pub user_id: Uuid,
    pub data: Json<halogen::schema::Notification>,
    pub read_at: Option<Timestamp>,
    pub created_at: Timestamp,
}

impl Tenant for Imprint {
    fn name(&self) -> String {
        self.name.clone()
    }
}

impl HasTenants<Imprint> for Editor {
    async fn tenants(&self) -> laravel::Result<Vec<Imprint>> {
        Imprint::query().get().await
    }

    async fn can_access_tenant(&self, _imprint: &Imprint) -> laravel::Result<bool> {
        Ok(true)
    }
}

pub struct CollectionPolicy;

#[policy]
impl CollectionPolicy {
    pub fn view_any(_user: &Editor) -> bool {
        true
    }

    pub fn create(user: &Editor) -> bool {
        user.is_active
    }

    pub fn update(user: &Editor, _collection: &Collection) -> bool {
        user.is_active
    }

    pub fn delete(user: &Editor, _collection: &Collection) -> bool {
        user.is_active
    }
}

pub struct GenrePolicy;

#[policy]
impl GenrePolicy {
    pub fn view_any(_user: &Editor) -> bool {
        true
    }

    pub fn create(user: &Editor) -> bool {
        user.is_active
    }

    pub fn update(user: &Editor, _genre: &Genre) -> bool {
        user.is_active
    }

    pub fn delete(user: &Editor, _genre: &Genre) -> bool {
        user.is_active
    }
}

pub struct BookPolicy;

#[policy]
impl BookPolicy {
    pub fn view_any(_user: &Editor) -> bool {
        true
    }

    pub fn create(user: &Editor) -> bool {
        user.is_active
    }

    pub fn update(user: &Editor, _book: &Book) -> bool {
        user.is_active
    }

    pub fn delete(user: &Editor, _book: &Book) -> bool {
        user.is_active
    }
}

#[halogen::resource(
    model = Collection,
    policy = CollectionPolicy,
    without_tenant_scope,
    user = Editor,
    record_title_attribute = Collection::title,
    globally_searchable_attributes = [Collection::title]
)]
impl halogen::ResourceHooks for CollectionResource {
    fn form(form: Form<Collection>) -> Form<Collection> {
        form.components((
            TextInput::new(Collection::title).required(),
            Select::belongs_to_many(Collection::genres, Genre::name),
        ))
    }

    fn table(table: Table<Collection>) -> Table<Collection> {
        table.columns((TextColumn::new(Collection::title),))
    }

    fn relation_managers(managers: RelationManagers<Self>) -> RelationManagers<Self> {
        managers.add::<BooksRelationManager>()
    }
}

#[halogen::resource(model = Genre, policy = GenrePolicy, without_tenant_scope, user = Editor)]
impl halogen::ResourceHooks for GenreResource {
    fn form(form: Form<Genre>) -> Form<Genre> {
        form.components((TextInput::new(Genre::name).required(),))
    }

    fn table(table: Table<Genre>) -> Table<Genre> {
        table.columns((TextColumn::new(Genre::name),))
    }
}

#[halogen::resource(model = Book, policy = BookPolicy, without_tenant_scope, user = Editor)]
impl halogen::ResourceHooks for BookResource {
    fn form(form: Form<Book>) -> Form<Book> {
        form.components((TextInput::new(Book::title).required(),))
    }

    fn table(table: Table<Book>) -> Table<Book> {
        table.columns((TextColumn::new(Book::title),))
    }
}

#[halogen::relation_manager(relationship = Collection::books, user = Editor)]
impl halogen::RelationManagerHooks for BooksRelationManager {
    fn form(form: Form<Book>) -> Form<Book> {
        form.components((TextInput::new(Book::title).required(),))
    }

    fn table(table: Table<Book>) -> Table<Book> {
        table.columns((TextColumn::new(Book::title),))
    }

    fn import(action: ImportAction<Book>) -> ImportAction<Book> {
        action.columns([ImportColumn::new(Book::title).required_mapping()])
    }
}

#[seeder]
async fn catalog() -> laravel::Result<()> {
    create!(Editor {
        name: "Lan Pham",
        email: "lan.pham@example.com",
        password: "password",
        is_active: true,
    })
    .await?;
    create!(Imprint { name: "Red River" }).await?;
    create!(Collection { title: "Deltas" }).await?;
    create!(Genre { name: "Rivers" }).await?;
    create!(Genre { name: "Travel" }).await?;
    Ok(())
}

struct Subscriptions;

impl BillingProvider<Imprint> for Subscriptions {
    async fn billing(&self, _imprint: &Imprint, _request: &Request) -> laravel::Result<Response> {
        Err(laravel::abort(404))
    }

    async fn is_subscribed(&self, imprint: &Imprint) -> laravel::Result<bool> {
        Ok(imprint.name == "Red River")
    }
}

fn publisher() -> Application {
    publishing(panel())
}

fn billed_publisher() -> Application {
    publishing(
        panel()
            .tenant_slug_attribute(Imprint::name)
            .tenant_billing_provider(Subscriptions)
            .requires_tenant_subscription(),
    )
}

fn panel() -> Panel<Editor> {
    Panel::new(any_user::<Editor>)
        .renderer::<React>()
        .tenant::<Imprint>()
        .database_notifications::<EditorNotification>()
        .resource::<CollectionResource>()
        .resource::<GenreResource>()
        .resource::<BookResource>()
}

fn publishing(panel: Panel<Editor>) -> Application {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("APP_URL", "http://localhost"),
            ("CACHE_STORE", "database"),
            ("QUEUE_CONNECTION", "sync"),
            ("WORKFLOW_STORE", "database"),
        ])
        .with_migrations(migrations())
        .refresh_database()
        .seed_once(catalog)
        .with_auth(|auth, _| {
            auth.session::<Users<Editor>>();
        })
        .with_providers(|providers| {
            providers.add(panel);
        })
        .create()
}

const SHEET: &str = "Title\r\nThe Mekong in Flood\r\n";

async fn titles() -> laravel::Result<Vec<String>> {
    let books = Book::query().get().await?;
    Ok(books.into_iter().map(|book| book.title).collect())
}

#[laravel::test(app = billed_publisher)]
async fn a_tenant_whose_url_has_its_slug_is_billed_as_the_one_that_the_url_names(
    app: Application,
) -> laravel::Result<()> {
    let editor = Editor::query().first_or_fail().await?;
    let imprint = Imprint::query().first_or_fail().await?;
    let found = app
        .halogen::<Editor>()
        .tenant(&imprint)
        .global_search("Deltas")
        .acting_as(&editor)
        .await;
    found.assert_ok();
    assert!(found.text().contains("Deltas"), "{}", found.text());

    let imprint = create!(Imprint { name: "Lapsed" }).await?;
    let found = app
        .halogen::<Editor>()
        .tenant(&imprint)
        .global_search("Deltas")
        .acting_as(&editor)
        .await;
    found.assert_status(402);
    Ok(())
}

#[laravel::test(app = publisher)]
async fn a_managers_import_runs_under_uuid_keys(app: Application) -> laravel::Result<()> {
    let editor = Editor::query().first_or_fail().await?;
    let imprint = Imprint::query().first_or_fail().await?;
    let collection = Collection::query().first_or_fail().await?;
    let _notifications = notification::fake();

    app.halogen()
        .tenant(&imprint)
        .relation_manager::<CollectionResource, BooksRelationManager>(collection.id)
        .import(SHEET, ImportMapping::new())
        .acting_as(&editor)
        .await
        .assert_redirect();

    let runs = workflow::runs().await?;
    let statuses: Vec<_> = runs.iter().map(|run| run.status).collect();
    assert_eq!(statuses, [Status::Completed]);
    // A plugin that lists the application's runs tells an import's from the others.
    assert!(halogen::import::is_run(&runs[0].attributes));
    assert_eq!(titles().await?, ["The Mekong in Flood"]);
    Ok(())
}

/// The import stops while its editor is away, and goes on from its notification once they are back.
#[laravel::test(app = publisher)]
async fn a_managers_import_is_tried_again_under_uuid_keys(app: Application) -> laravel::Result<()> {
    let mut editor = Editor::query().first_or_fail().await?;
    let imprint = Imprint::query().first_or_fail().await?;
    let collection = Collection::query().first_or_fail().await?;
    let notifications = notification::fake();
    let starts = workflow::fake();
    app.halogen()
        .tenant(&imprint)
        .relation_manager::<CollectionResource, BooksRelationManager>(collection.id)
        .import(SHEET, ImportMapping::new())
        .acting_as(&editor)
        .await
        .assert_redirect();
    let import = starts
        .started::<<BooksRelationManager as DurableImport>::Workflow>()
        .pop()
        .expect("the import starts");
    drop(starts);

    // A batch that the queue doesn't keep, so the run writes the rows itself once its callback is late.
    let run = app
        .workflow(import)
        .with_step("dispatch batch 0", "0198c3a0-7d6e-7c41-9a55-2f1f6f2f7a10")
        .await;
    editor.update().is_active(false).await?;
    for wait in [11.minutes(), 10.seconds(), 60.seconds()] {
        app.travel(wait);
        run.advance().await;
    }
    run.assert_failed();
    editor.update().is_active(true).await?;

    let retry = notifications
        .sent::<Notification>()
        .iter()
        .filter_map(|sent| sent.message::<halogen::Database>())
        .find(|notification| notification.title == "Import stopped")
        .and_then(|notification| notification.actions.first()?.run_url.clone())
        .expect("the notification tries the import again");
    let _queue = queue::fake();
    app.post(retry).acting_as(&editor).await.assert_redirect();
    run.advance().await.assert_completed();
    assert_eq!(titles().await?, ["The Mekong in Flood"]);
    Ok(())
}

/// A collection has no `updated_at`, so its version is a hash of its edit record, whose genres a save that changes
/// them alone moves: a save from the version before it writes nothing.
#[laravel::test(app = publisher)]
async fn a_save_of_the_genres_alone_moves_the_hash_that_versions_a_collection(app: Application) -> laravel::Result<()> {
    let editor = Editor::query().first_or_fail().await?;
    let imprint = Imprint::query().first_or_fail().await?;
    let collection = Collection::query().first_or_fail().await?;
    let genre = |name: &'static str| async move { Genre::query().filter(Genre::name.eq(name)).first_or_fail().await };
    let (rivers, travel) = (genre("Rivers").await?, genre("Travel").await?);
    let edit = app
        .halogen()
        .tenant(&imprint)
        .edit_url::<CollectionResource>(collection.id);
    let opened = app
        .halogen()
        .tenant(&imprint)
        .edit::<CollectionResource>(collection.id)
        .acting_as(&editor)
        .await
        .assert_halogen()
        .prop("record.$version")
        .and_then(Value::as_str)
        .map(str::to_owned)
        .expect("the edit page's record has a version");
    let save = |genre: Uuid| {
        FormData::new()
            .set(Collection::title, "Deltas")
            .set_relationship(Collection::genres, [genre])
            .version(opened.clone())
    };

    app.halogen()
        .tenant(&imprint)
        .update::<CollectionResource>(collection.id, save(rivers.id))
        .acting_as(&editor)
        .from(&edit)
        .await
        .assert_redirect_to(&edit);
    app.halogen()
        .tenant(&imprint)
        .update::<CollectionResource>(collection.id, save(travel.id))
        .acting_as(&editor)
        .from(&edit)
        .follow_redirects()
        .await
        .assert_halogen()
        .flash("conflict.theirs.genres", serde_json::json!([rivers.id.to_string()]));
    let genres = collection.genres().query().get().await?;
    let names: Vec<String> = genres.into_iter().map(|genre| genre.name).collect();
    assert_eq!(names, ["Rivers"]);
    Ok(())
}
