//! Each panel delivers its own page discussions under the current publication, and the boot refuses the fields that
//! the assistant would tell a reader of a discussion who can't see them.

use std::sync::Mutex;

use halogen::ai::AiAccess;
use halogen::discussions::{ContextRef, NewAnswer, NewMessage, StoredMessage};
use halogen::form::{Form, Hidden, TextInput, Textarea, field};
use halogen::schema::Operation;
use halogen::store::{DatabaseNotificationStore, DiscussionStore};
use halogen::table::{Table, TextColumn};
use halogen::testing::MessageInput;
use halogen::testing::prelude::*;
use halogen::{
    Database, DatabaseNotificationPage, DiscussionChannel, NotifiableKey, Page, Panel, PanelPage, any_user, schema,
};
use laravel::auth::Access;
use laravel::inertia::ScrollMetadata;
use laravel::model::model;
use laravel::notification::{self, Receives};
use laravel::prelude::*;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

pub mod support;

use support::renderer::Fixture;
use support::tenants::{ANVIL, FORGE, PUBLISHER, Publication};
use support::{User, WRITER, Write};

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

const STAFF: User = User::new(3, "Chi");
const USERS: [User; 3] = [PUBLISHER, WRITER, STAFF];

/// Whether `user` may open the contributors' panel.
fn is_contributor(user: &User) -> bool {
    user.id != STAFF.id
}

/// The newsroom's board, which both panels show, and whose discussion everyone who opens it reads.
struct Board;

impl PanelPage for Board {
    type User = User;
    const SLUG: &'static str = "board";

    fn title() -> halogen::i18n::Label {
        "Board".into()
    }
}

impl Page for Board {
    type Data = ();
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

/// The discussions' table, in memory, a model only to name its table to `halogen:doctor`.
#[laravel::model::model(table = "halogen_discussion_messages")]
struct Messages {
    id: i64,
}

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
            answer: None,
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

    // Nobody asks the assistant in a page's discussion.
    async fn forget_message(_id: &str) -> laravel::Result<()> {
        unreachable!()
    }

    async fn start_answer(_answer: NewAnswer) -> laravel::Result<String> {
        unreachable!()
    }

    async fn complete_answer(_id: &str, _body: String, _read: schema::DiscussionAnswerRead) -> laravel::Result<bool> {
        unreachable!()
    }

    async fn fail_answer(_id: &str) -> laravel::Result<bool> {
        unreachable!()
    }

    async fn is_answering(_context: ContextRef<'_>) -> laravel::Result<bool> {
        Ok(false)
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

/// The users' notifications' table, in memory, a model only to name its table to `halogen:doctor`.
#[laravel::model::model(table = "notifications")]
struct Inbox {
    id: i64,
}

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
    support::configure(admin())
        .with_providers(|providers| {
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
        .acting_as(&PUBLISHER)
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

#[laravel::test(app = create)]
async fn a_pages_discussion_is_one_thread_for_each_tenant(app: Application) {
    for (tenant, body) in [
        (&FORGE, "The Forge's cover is late."),
        (&ANVIL, "The Anvil goes to print."),
    ] {
        app.halogen()
            .tenant(tenant)
            .post_page_message::<Board>(MessageInput::new(body))
            .acting_as(&PUBLISHER)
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
        .acting_as(&PUBLISHER)
        .await
        .assert_status(201);
    notifications.deliver_discussion_notification(&WRITER).await.unwrap();

    let notifications = notification::fake();
    app.halogen()
        .panel::<Write>()
        .tenant(&FORGE)
        .post_page_message::<Board>(MessageInput::new("Your pitch is in.").mention(&WRITER))
        .acting_as(&PUBLISHER)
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
        .acting_as(&PUBLISHER)
        .await
        .assert_status(201);
    notifications.assert_not_notified(&STAFF);

    let notifications = notification::fake();
    app.halogen()
        .tenant(&FORGE)
        .post_page_message::<Board>(MessageInput::new("Who has the proofs?").mention(&STAFF))
        .acting_as(&PUBLISHER)
        .await
        .assert_status(201);
    notifications.deliver_discussion_notification(&STAFF).await.unwrap();
    assert_eq!(received(&STAFF), ["http://localhost/admin/forge/board"]);
}

/// The two panels at one path, each on a host of its own.
fn create_on_two_hosts() -> Application {
    support::configure(admin().path("/desk").domain("staff.example.com"))
        .with_providers(|providers| {
            providers.add(write().path("/desk").domain("write.example.com"));
        })
        .create()
}

#[laravel::test(app = create_on_two_hosts)]
async fn two_panels_at_one_path_keep_a_thread_each(app: Application) {
    let board = |host: &str| format!("http://{host}/desk/forge/board/discussion");
    app.post(board("staff.example.com"))
        .header("accept", "application/json")
        .json(json!({ "body": "The staff's alone." }))
        .acting_as(&PUBLISHER)
        .await
        .assert_status(201);
    for (host, count) in [("staff.example.com", 1), ("write.example.com", 0)] {
        let thread = app
            .get(board(host))
            .header("accept", "application/json")
            .acting_as(&PUBLISHER)
            .await;
        thread.assert_ok();
        assert_eq!(
            thread.json()["messages"].as_array().map(Vec::len),
            Some(count),
            "{host}"
        );
    }
}

#[model]
pub struct Dispatch {
    pub id: i64,
    pub headline: String,
    pub memo: String,
}

pub struct DispatchPolicy;

impl DispatchPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn view(_user: &User, _dispatch: &Dispatch) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        true
    }

    pub fn update(_user: &User, _dispatch: &Dispatch) -> bool {
        true
    }

    pub fn delete(_user: &User, _dispatch: &Dispatch) -> bool {
        true
    }
}

/// A resource whose assistant answers from the memo, with the memo in its form as `$memo` shows it.
macro_rules! dispatches {
    ($resource:ident, $slug:literal, ($($memo:expr)?) $(, $ai:expr)?) => {
        #[halogen::resource(model = Dispatch, policy = DispatchPolicy, user = User, slug = $slug, discussions)]
        impl halogen::ResourceHooks for $resource {
            fn form(form: Form<Dispatch>) -> Form<Dispatch> {
                form.components((TextInput::new(Dispatch::headline).required(), $($memo,)?))
            }

            fn table(table: Table<Dispatch>) -> Table<Dispatch> {
                table.columns((TextColumn::new(Dispatch::headline),))
            }

            fn ai() -> AiAccess<Self> {
                AiAccess::read()$(.without_fields([$ai]))?.discussion_fields((Dispatch::headline, Dispatch::memo))
            }
        }
    };
}

dispatches!(ShownResource, "shown", (Textarea::new(Dispatch::memo).required()));
dispatches!(MissingResource, "missing", ());
dispatches!(HiddenResource, "hidden", (Hidden::new(Dispatch::memo)));
dispatches!(
    NewResource,
    "new",
    (Textarea::new(Dispatch::memo).hidden_on(Operation::Edit))
);
dispatches!(
    RuledResource,
    "ruled",
    (Textarea::new(Dispatch::memo).visible_when(field(Dispatch::headline).eq("Late")))
);
dispatches!(SecretResource, "secret", (TextInput::new(Dispatch::memo).password()));
dispatches!(
    WithheldResource,
    "withheld",
    (Textarea::new(Dispatch::memo).required()),
    Dispatch::memo
);

#[test]
fn the_assistant_answers_from_fields_that_every_reader_sees() {
    let panel = Panel::new(any_user::<User>)
        .renderer::<Fixture>()
        .database_notifications::<Inbox>()
        .discussions::<Messages>()
        .resource::<ShownResource>()
        .resource::<MissingResource>()
        .resource::<HiddenResource>()
        .resource::<NewResource>()
        .resource::<RuledResource>()
        .resource::<SecretResource>()
        .resource::<WithheldResource>();
    let report = support::boot_report(&panel);
    let unseen = "and the View page doesn't show it to those who read the discussion there";
    for (slug, problem) in [
        ("missing", unseen),
        ("hidden", unseen),
        (
            "new",
            "and the edit page doesn't show it to those who read the discussion there",
        ),
        (
            "ruled",
            "and a rule hides it from some of those who read the discussion: drop the rule, or the name",
        ),
        (
            "secret",
            "which takes no file, no password, no list of items and no related record",
        ),
        ("withheld", "and in `without_fields`: keep one of the two"),
    ] {
        let problem = format!("the resource `{slug}` names `memo` in `discussion_fields`, {problem}");
        assert!(report.contains(&problem), "{problem}\n\n{report}");
    }
    assert!(!report.contains("the resource `shown` names"), "{report}");
    assert!(
        report.contains("its `shown` resource lets people ask an assistant that the panel lacks"),
        "{report}"
    );
}
