//! A publisher whose editors, imprints and collections have UUID keys, which nothing of The Forge has, with its cache,
//! its workflows and its batches in the database, whose `string` columns hold 255 characters.

use halogen::form::{Form, TextInput};
use halogen::import::{DurableImport, ImportAction, ImportColumn};
use halogen::relation_manager::RelationManagers;
use halogen::table::{Table, TextColumn};
use halogen::testing::ImportMapping;
use halogen::testing::prelude::*;
use halogen::{HasTenants, Notification, Panel, Tenant, any_user};
use halogen_react::React;
use laravel::auth::{Authenticatable, RememberToken, policy};
use laravel::db::{Json, seeder};
use laravel::hash::PasswordHash;
use laravel::model::{HasMany, Users, create, model};
use laravel::str::{Ulid, Uuid};
use laravel::testing::prelude::*;
use laravel::time::{Timestamp, ToSpan};
use laravel::workflow::Status;
use laravel::{notification, queue, workflow};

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

#[halogen::resource(model = Collection, policy = CollectionPolicy, without_tenant_scope, user = Editor)]
impl halogen::ResourceHooks for CollectionResource {
    fn form(form: Form<Collection>) -> Form<Collection> {
        form.components((TextInput::new(Collection::title).required(),))
    }

    fn table(table: Table<Collection>) -> Table<Collection> {
        table.columns((TextColumn::new(Collection::title),))
    }

    fn relation_managers(managers: RelationManagers<Self>) -> RelationManagers<Self> {
        managers.add::<BooksRelationManager>()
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
    Ok(())
}

fn publisher() -> Application {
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
            providers.add(
                Panel::new(any_user::<Editor>)
                    .renderer::<React>()
                    .tenant::<Imprint>()
                    .database_notifications::<EditorNotification>()
                    .resource::<CollectionResource>()
                    .resource::<BookResource>(),
            );
        })
        .create()
}

const SHEET: &str = "Title\r\nThe Mekong in Flood\r\n";

async fn titles() -> laravel::Result<Vec<String>> {
    let books = Book::query().get().await?;
    Ok(books.into_iter().map(|book| book.title).collect())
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
