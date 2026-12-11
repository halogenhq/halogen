//! Discussions under two panels and under tenants, which the reference app gains with its
//! contributors' portal beside the staff's panel and The Anvil beside The Forge (P16 T16.12): a
//! page's discussion is keyed under its tenant, so that each tenant has a thread of its own, and each
//! panel delivers its own discussions' notifications, under its own access rule, with links into
//! itself under the tenant. A notification reaches only a user who still belongs to the tenant as the
//! queue delivers it.

use std::sync::Mutex;

use halogen::discussions::{ContextRef, NewMessage, StoredMessage};
use halogen::form::Form;
use halogen::macro_support::HasKey;
use halogen::testing::prelude::*;
use halogen::{
    Database, DatabaseNotificationPage, DatabaseNotificationStore, DiscussionChannel, DiscussionStore, HasTenants,
    NotifiableKey, Page, Panel, PanelId, PanelPage, Renderer, Tenant, any_user, schema,
};
use laravel::auth::{Access, Authenticatable, UserProvider};
use laravel::embed::Embedded;
use laravel::hash::PasswordHash;
use laravel::inertia::ScrollMetadata;
use laravel::notification::{self, Receives};
use laravel::prelude::*;
use laravel::routing::RouteModel;
use laravel::url::RouteParam;
use serde::Serialize;
use serde_json::Value;

#[path = "support/renderer/mod.rs"]
mod renderer;

use renderer::Fixture;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct User {
    id: i64,
    name: &'static str,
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

impl Receives<DiscussionChannel> for User {
    fn route(&self) -> Option<NotifiableKey> {
        Some(NotifiableKey::new(self.id))
    }
}

impl Receives<Database> for User {
    fn route(&self) -> Option<NotifiableKey> {
        Some(NotifiableKey::new(self.id))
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

/// An editor of both publications, who works in both panels.
const EDITOR: User = User { id: 1, name: "Ann" };
/// A writer of The Forge, whom the contributors' panel lets in too.
const WRITER: User = User { id: 2, name: "Bao" };
/// A member of The Forge's staff alone, whom the contributors' panel keeps out.
const STAFF: User = User { id: 3, name: "Chi" };
/// A freelancer of The Forge, whom an editor takes off the publication.
const FREELANCER: User = User { id: 4, name: "Dung" };

const USERS: [User; 4] = [EDITOR, WRITER, STAFF, FREELANCER];

/// A publication, found by its slug, its route key.
#[derive(Debug, Clone, Serialize)]
pub struct Publication {
    id: i64,
    slug: &'static str,
    name: &'static str,
}

const FORGE: Publication = Publication {
    id: 1,
    slug: "forge",
    name: "The Forge",
};
const ANVIL: Publication = Publication {
    id: 2,
    slug: "anvil",
    name: "The Anvil",
};

impl RouteModel for Publication {
    const PARAMETER: &'static str = "tenant";
    type Key = String;

    async fn find(slug: String) -> laravel::Result<Option<Self>> {
        Ok([FORGE, ANVIL].into_iter().find(|publication| publication.slug == slug))
    }
}

impl RouteParam for Publication {
    fn to_route_param(&self) -> String {
        self.slug.to_owned()
    }
}

impl HasKey for Publication {
    type Key = i64;

    const KEY_COLUMN: &'static str = "id";
}

impl Tenant for Publication {
    fn name(&self) -> String {
        self.name.to_owned()
    }
}

/// Who works for which publication, by the keys of the user and of the publication.
const MEMBERSHIPS: [(i64, i64); 5] = [(1, 1), (1, 2), (2, 1), (3, 1), (4, 1)];

/// The memberships that an editor ended since, shared by every test of the file.
static ENDED: Mutex<Vec<(i64, i64)>> = Mutex::new(Vec::new());

impl User {
    fn works_for(&self, publication: &Publication) -> bool {
        let membership = (self.id, publication.id);
        MEMBERSHIPS.contains(&membership) && !ENDED.lock().unwrap().contains(&membership)
    }
}

impl HasTenants<Publication> for User {
    async fn tenants(&self) -> laravel::Result<Vec<Publication>> {
        Ok([FORGE, ANVIL]
            .into_iter()
            .filter(|publication| self.works_for(publication))
            .collect())
    }

    async fn can_access_tenant(&self, publication: &Publication) -> laravel::Result<bool> {
        Ok(self.works_for(publication))
    }
}

/// The contributors' panel beside the panel `Admin`.
pub struct Write;

impl PanelId for Write {
    const ID: &'static str = "write";
}

/// Whether `user` may open the contributors' panel.
fn is_contributor(user: &User) -> bool {
    user.id != STAFF.id
}

/// The newsroom's board, which both panels show, and whose discussion everyone who opens it reads.
struct Board;

impl PanelPage for Board {
    type User = User;
    const SLUG: &'static str = "board";
}

impl Page for Board {
    type Data = ();

    fn title() -> halogen::i18n::Label {
        "Board".into()
    }
    const HAS_DISCUSSIONS: bool = true;

    async fn authorize(_user: &User) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    fn components(form: Form<()>) -> Form<()> {
        form
    }
}

/// The messages that [`Messages`] holds, with their panel, context and author, shared by every test
/// of the file.
static MESSAGES: Mutex<Vec<(NewMessage, String)>> = Mutex::new(Vec::new());

/// The discussions' table, in memory.
struct Messages;

impl Messages {
    fn of(context: ContextRef<'_>) -> Vec<(NewMessage, String)> {
        MESSAGES
            .lock()
            .unwrap()
            .iter()
            .filter(|(message, _)| {
                message.panel == context.panel
                    && message.context_type == context.context_type
                    && message.context_key == context.key
            })
            .cloned()
            .collect()
    }

    fn stored((message, id): (NewMessage, String)) -> StoredMessage<User> {
        StoredMessage {
            id,
            parent: message.parent,
            author: USERS.into_iter().find(|user| message.author == user.id),
            body: message.body,
            mentions: message.mentions,
            created_at: "2026-12-09T09:00:00Z".to_owned(),
            edited_at: None,
            deleted_at: None,
        }
    }
}

impl DiscussionStore<User> for Messages {
    async fn post(message: NewMessage) -> laravel::Result<String> {
        let mut messages = MESSAGES.lock().unwrap();
        let id = format!("{:026}", messages.len() + 1);
        messages.push((message, id.clone()));
        Ok(id)
    }

    async fn page(
        context: ContextRef<'_>,
        _before: Option<&str>,
        limit: u64,
    ) -> laravel::Result<Vec<StoredMessage<User>>> {
        Ok(Self::of(context)
            .into_iter()
            .rev()
            .take(usize::try_from(limit).unwrap())
            .map(Self::stored)
            .collect())
    }

    async fn find(context: ContextRef<'_>, id: &str) -> laravel::Result<Option<StoredMessage<User>>> {
        Ok(Self::of(context)
            .into_iter()
            .find(|(_, stored)| stored == id)
            .map(Self::stored))
    }

    async fn edit(_id: &str, _body: String, _mentions: Vec<Value>) -> laravel::Result<()> {
        Ok(())
    }

    async fn delete(_id: &str) -> laravel::Result<()> {
        Ok(())
    }

    async fn latest(context: ContextRef<'_>) -> laravel::Result<Option<String>> {
        Ok(Self::of(context).pop().map(|(_, id)| id))
    }

    async fn unread(_context: ContextRef<'_>, _reader: &User, _seen: Option<&str>) -> laravel::Result<u64> {
        Ok(0)
    }

    async fn participants(_context: ContextRef<'_>, _thread: &str) -> laravel::Result<Vec<User>> {
        Ok(Vec::new())
    }

    async fn users(keys: &[Value]) -> laravel::Result<Vec<User>> {
        Ok(USERS
            .into_iter()
            .filter(|user| keys.contains(&Value::from(user.id)))
            .collect())
    }

    async fn search_users(_search: &str, _limit: u64) -> laravel::Result<Vec<User>> {
        Ok(USERS.to_vec())
    }

    async fn keys(_panel: &str, _context_type: &str) -> laravel::Result<Vec<String>> {
        Ok(Vec::new())
    }

    async fn forget(_panel: &str, _context_type: &str, _keys: &[String]) -> laravel::Result<u64> {
        Ok(0)
    }

    async fn has_table() -> laravel::Result<bool> {
        Ok(true)
    }
}

/// The notifications that [`Inbox`] stored, by the key of their user, shared by every test of the
/// file.
static INBOX: Mutex<Vec<(i64, schema::Notification)>> = Mutex::new(Vec::new());

/// The users' notifications' table, in memory.
struct Inbox;

impl DatabaseNotificationStore<User> for Inbox {
    async fn store(user: NotifiableKey, notification: schema::Notification) -> laravel::Result<()> {
        INBOX.lock().unwrap().push((user.decode()?, notification));
        Ok(())
    }

    async fn unread_count(_user: &User) -> laravel::Result<u64> {
        Ok(0)
    }

    async fn page(_user: &User, _per_page: u64, cursor_name: &str) -> laravel::Result<DatabaseNotificationPage> {
        Ok(DatabaseNotificationPage::new(
            Vec::new(),
            ScrollMetadata {
                page_name: cursor_name.to_owned(),
                previous_page: None,
                next_page: None,
                current_page: None,
            },
        ))
    }

    async fn mark_as_read(_user: &User, _id: &str) -> laravel::Result<()> {
        Ok(())
    }

    async fn mark_as_unread(_user: &User, _id: &str) -> laravel::Result<()> {
        Ok(())
    }

    async fn remove(_user: &User, _id: &str) -> laravel::Result<()> {
        Ok(())
    }

    async fn mark_all_as_read(_user: &User) -> laravel::Result<()> {
        Ok(())
    }

    async fn clear(_user: &User) -> laravel::Result<()> {
        Ok(())
    }

    async fn has_table() -> laravel::Result<bool> {
        Ok(true)
    }
}

/// The URLs of the actions of the notifications that `user` received, in order.
fn received(user: &User) -> Vec<String> {
    INBOX
        .lock()
        .unwrap()
        .iter()
        .filter(|(key, _)| *key == user.id)
        .flat_map(|(_, notification)| notification.actions.iter().filter_map(|action| action.url.clone()))
        .collect()
}

fn admin() -> Panel<User> {
    Panel::new(any_user::<User>)
        .renderer::<Fixture>()
        .tenant::<Publication>()
        .database_notifications::<Inbox>()
        .discussions::<Messages>()
        .page::<Board>()
}

fn write() -> Panel<User, Write> {
    Panel::new(is_contributor)
        .id::<Write>()
        .path("/write")
        .renderer::<Fixture>()
        .tenant::<Publication>()
        .database_notifications::<Inbox>()
        .discussions::<Messages>()
        .page::<Board>()
}

fn create() -> Application {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_services(|app| {
            app.instance(Users);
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

/// The bodies of the messages of the board's discussion that the editor reads under `tenant`.
async fn thread(app: &Application, tenant: &Publication) -> Vec<String> {
    let json = app
        .halogen()
        .tenant(tenant)
        .page_discussion::<Board>()
        .acting_as(&EDITOR)
        .await
        .assert_ok()
        .json();
    serde_json::from_value::<schema::DiscussionThread>(json)
        .unwrap()
        .messages
        .into_iter()
        .map(|message| message.body_html)
        .collect()
}

#[test]
fn each_panel_boots() {
    assert_panel_boots(&admin());
    assert_panel_boots(&write());
}

#[laravel::test(app = create)]
async fn a_pages_discussion_is_one_thread_for_each_tenant(app: Application) {
    for (tenant, body) in [
        (&FORGE, "The Forge's cover is late."),
        (&ANVIL, "The Anvil goes to print."),
    ] {
        app.halogen()
            .tenant(tenant)
            .post_page_message::<Board>(MessageInput::new(body))
            .acting_as(&EDITOR)
            .await
            .assert_status(201);
    }

    // The other tests of the file post in the same threads.
    let has = |thread: &[String], body: &str| thread.iter().any(|message| message.contains(body));
    let forge = thread(&app, &FORGE).await;
    assert!(has(&forge, "The Forge's cover is late."), "{forge:?}");
    assert!(!has(&forge, "The Anvil goes to print."), "{forge:?}");
    let anvil = thread(&app, &ANVIL).await;
    assert!(has(&anvil, "The Anvil goes to print."), "{anvil:?}");
    assert!(!has(&anvil, "The Forge's cover is late."), "{anvil:?}");
}

#[laravel::test(app = create)]
async fn each_panel_delivers_its_own_discussions_notifications_under_the_tenant(app: Application) {
    let notifications = notification::fake();
    app.halogen()
        .tenant(&FORGE)
        .post_page_message::<Board>(MessageInput::new("Can you check the layout?").mention(&WRITER))
        .acting_as(&EDITOR)
        .await
        .assert_status(201);
    notifications.deliver_discussion_notification(&WRITER).await.unwrap();

    let notifications = notification::fake();
    app.halogen()
        .panel::<Write>()
        .tenant(&FORGE)
        .post_page_message::<Board>(MessageInput::new("Your pitch is in.").mention(&WRITER))
        .acting_as(&EDITOR)
        .await
        .assert_status(201);
    notifications.deliver_discussion_notification(&WRITER).await.unwrap();

    assert_eq!(
        received(&WRITER),
        [
            "http://localhost/admin/forge/board",
            "http://localhost/write/forge/board"
        ]
    );
}

#[laravel::test(app = create)]
async fn a_panel_delivers_under_its_own_access_rule(app: Application) {
    let notifications = notification::fake();
    app.halogen()
        .panel::<Write>()
        .tenant(&FORGE)
        .post_page_message::<Board>(MessageInput::new("Who has the proofs?").mention(&STAFF))
        .acting_as(&EDITOR)
        .await
        .assert_status(201);
    notifications.assert_not_notified(&STAFF);

    let notifications = notification::fake();
    app.halogen()
        .tenant(&FORGE)
        .post_page_message::<Board>(MessageInput::new("Who has the proofs?").mention(&STAFF))
        .acting_as(&EDITOR)
        .await
        .assert_status(201);
    notifications.deliver_discussion_notification(&STAFF).await.unwrap();
    assert_eq!(received(&STAFF), ["http://localhost/admin/forge/board"]);
}

#[laravel::test(app = create)]
async fn a_mention_reaches_the_members_of_the_tenant_alone(app: Application) {
    let notifications = notification::fake();
    app.halogen()
        .tenant(&ANVIL)
        .post_page_message::<Board>(MessageInput::new("Who reviews the firmware story?").mention(&WRITER))
        .acting_as(&EDITOR)
        .await
        .assert_status(201);
    notifications.assert_not_notified(&WRITER);
}

#[laravel::test(app = create)]
async fn a_delivery_to_a_user_taken_off_the_tenant_since_is_dropped(app: Application) {
    let notifications = notification::fake();
    app.halogen()
        .tenant(&FORGE)
        .post_page_message::<Board>(MessageInput::new("The sources for your column?").mention(&FREELANCER))
        .acting_as(&EDITOR)
        .await
        .assert_status(201);
    ENDED.lock().unwrap().push((FREELANCER.id, FORGE.id));

    notifications
        .deliver_discussion_notification(&FREELANCER)
        .await
        .unwrap();
    assert_eq!(received(&FREELANCER), Vec::<String>::new());
}
