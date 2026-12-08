//! Discussions under two panels and under tenants, which the reference app gains with its
//! contributors' portal beside the staff's panel and The Anvil beside The Forge (P16 T16.12): a
//! page's discussion is keyed under its tenant, so that each tenant has a thread of its own, and each
//! panel delivers its own discussions' notifications, under its own access rule, with links into
//! itself.
//!
//! Until the panel identifies its tenant itself, a middleware of the fixture's names the tenant from
//! a header, in the hidden context value that the tenant middleware fills.

use std::sync::Mutex;

use halogen::discussions::{ContextRef, NewMessage, StoredMessage};
use halogen::form::Form;
use halogen::testing::prelude::*;
use halogen::{
    Database, DatabaseNotificationPage, DatabaseNotificationStore, DiscussionChannel, DiscussionStore, NotifiableKey,
    Page, Panel, PanelId, PanelPage, Renderer, any_user, schema,
};
use laravel::auth::{Access, Authenticatable, UserProvider};
use laravel::embed::Embedded;
use laravel::hash::PasswordHash;
use laravel::http::{Middleware, Next};
use laravel::inertia::ScrollMetadata;
use laravel::notification::{self, Receives};
use laravel::prelude::*;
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

/// An editor, who works in both panels.
const EDITOR: User = User { id: 1, name: "Ann" };
/// A writer of the staff, whom the contributors' panel lets in too.
const WRITER: User = User { id: 2, name: "Bao" };
/// A member of the staff alone, whom the contributors' panel keeps out.
const STAFF: User = User { id: 3, name: "Chi" };

const USERS: [User; 3] = [EDITOR, WRITER, STAFF];

/// The contributors' panel beside the panel `Admin`.
pub struct Write;

impl PanelId for Write {
    const ID: &'static str = "write";
}

/// Whether `user` may open the contributors' panel.
fn is_contributor(user: &User) -> bool {
    user.id != STAFF.id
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

/// The newsroom's board, which both panels show, and whose discussion everyone who opens it reads.
struct Board;

impl PanelPage for Board {
    type User = User;
    const SLUG: &'static str = "board";
}

impl Page for Board {
    type Data = ();

    const TITLE: &'static str = "Board";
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
        .middleware(NameTenant)
        .database_notifications::<Inbox>()
        .discussions::<Messages>()
        .page::<Board>()
}

fn write() -> Panel<User, Write> {
    Panel::new(is_contributor)
        .id::<Write>()
        .path("/write")
        .renderer::<Fixture>()
        .middleware(NameTenant)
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
async fn thread(app: &Application, tenant: &str) -> Vec<String> {
    let json = app
        .halogen()
        .page_discussion::<Board>()
        .header(TENANT_HEADER, tenant)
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
        ("forge", "The Forge's cover is late."),
        ("anvil", "The Anvil goes to print."),
    ] {
        app.halogen()
            .post_page_message::<Board>(MessageInput::new(body))
            .header(TENANT_HEADER, tenant)
            .acting_as(&EDITOR)
            .await
            .assert_status(201);
    }

    let forge = thread(&app, "forge").await;
    assert_eq!(forge.len(), 1, "{forge:?}");
    assert!(forge[0].contains("The Forge's cover is late."), "{forge:?}");
    let anvil = thread(&app, "anvil").await;
    assert_eq!(anvil.len(), 1, "{anvil:?}");
    assert!(anvil[0].contains("The Anvil goes to print."), "{anvil:?}");
}

#[laravel::test(app = create)]
async fn each_panel_delivers_its_own_discussions_notifications(app: Application) {
    let notifications = notification::fake();
    app.halogen()
        .post_page_message::<Board>(MessageInput::new("Can you check the layout?").mention(&WRITER))
        .acting_as(&EDITOR)
        .await
        .assert_status(201);
    notifications.deliver_discussion_notification(&WRITER).await.unwrap();

    let notifications = notification::fake();
    app.halogen()
        .panel::<Write>()
        .post_page_message::<Board>(MessageInput::new("Your pitch is in.").mention(&WRITER))
        .acting_as(&EDITOR)
        .await
        .assert_status(201);
    notifications.deliver_discussion_notification(&WRITER).await.unwrap();

    assert_eq!(
        received(&WRITER),
        ["http://localhost/admin/board", "http://localhost/write/board"]
    );
}

#[laravel::test(app = create)]
async fn a_panel_delivers_under_its_own_access_rule(app: Application) {
    let notifications = notification::fake();
    app.halogen()
        .panel::<Write>()
        .post_page_message::<Board>(MessageInput::new("Who has the proofs?").mention(&STAFF))
        .acting_as(&EDITOR)
        .await
        .assert_status(201);
    notifications.assert_not_notified(&STAFF);

    let notifications = notification::fake();
    app.halogen()
        .post_page_message::<Board>(MessageInput::new("Who has the proofs?").mention(&STAFF))
        .acting_as(&EDITOR)
        .await
        .assert_status(201);
    notifications.deliver_discussion_notification(&STAFF).await.unwrap();
    assert_eq!(received(&STAFF), ["http://localhost/admin/board"]);
}
