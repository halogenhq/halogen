use std::future::Future;
use std::marker::PhantomData;
use std::sync::Arc;

use serde_json::Value;

use crate::model_database::{connection, transaction_on};
use crate::resource::BoxFuture;

/// The tables of the users' conversations with the assistant, `halogen_conversations` and
/// `halogen_conversation_messages`, which the host's conversation model implements with
/// `#[derive(halogen::ConversationStore)]` and `halogen:install --assistant` writes. The derive
/// reads the messages' model from `#[conversation(messages = ..)]`, `crate::models::ConversationMessage`
/// unless set.
///
/// `panel` is the panel's path, after its domain when it has one, as `admin.example.com/admin`,
/// with the tenant's key after it under a tenant. A user reaches only their own conversations in
/// one place: another's is `None`, which the routes answer with a `404`.
/// A message is read and written by its conversation's ID once its conversation was found that way.
/// Times are RFC 3339.
#[diagnostic::on_unimplemented(
    message = "`{Self}` doesn't keep the assistant's conversations of a `{U}`",
    label = "derive `halogen::ConversationStore` for this `#[model]`",
    note = "add `#[derive(halogen::ConversationStore)]` and `#[conversation(user = {U})]` to `{Self}`, or run \
            `halogen:install --assistant`, which writes the model and its migration"
)]
pub trait ConversationStore<U>: Send + Sync + 'static {
    /// A page of the user's conversations in `panel`, the last one used first, after `after` when it
    /// is given.
    fn conversations(
        user: &U,
        panel: &str,
        after: Option<&ConversationCursor>,
        limit: u64,
    ) -> impl Future<Output = laravel::Result<Vec<ConversationRow>>> + Send;

    /// One of the user's conversations in `panel`.
    fn conversation(
        user: &U,
        panel: &str,
        id: &str,
    ) -> impl Future<Output = laravel::Result<Option<ConversationRow>>> + Send;

    /// Stores a conversation of the user in `panel`, whose run `running_message_id` starts.
    fn create(user: &U, panel: &str, conversation: NewConversation)
    -> impl Future<Output = laravel::Result<()>> + Send;

    /// Renames one of the user's conversations in `panel`, and says whether it found it.
    fn rename(user: &U, panel: &str, id: &str, title: &str) -> impl Future<Output = laravel::Result<bool>> + Send;

    /// Deletes one of the user's conversations in `panel` with its messages, and says whether it found
    /// it.
    fn delete(user: &U, panel: &str, id: &str) -> impl Future<Output = laravel::Result<bool>> + Send;

    /// Starts the run of `message` in the conversation `id`, on the condition that the run that it
    /// holds is still `running`, and says whether it did. Its last message's time becomes now.
    fn claim(id: &str, running: Option<&str>, message: &str) -> impl Future<Output = laravel::Result<bool>> + Send;

    /// Ends the conversation's run, on the condition that `message`'s is the one that it holds.
    fn release(id: &str, message: &str) -> impl Future<Output = laravel::Result<()>> + Send;

    /// The conversation's last `limit` messages, in their order.
    fn messages(conversation: &str, limit: u64) -> impl Future<Output = laravel::Result<Vec<MessageRow>>> + Send;

    /// One message of the conversation.
    fn message(conversation: &str, id: &str) -> impl Future<Output = laravel::Result<Option<MessageRow>>> + Send;

    /// Stores a message of the conversation.
    fn add_message(conversation: &str, message: NewMessage) -> impl Future<Output = laravel::Result<()>> + Send;

    /// Writes the message as `message` holds it, on the condition that its status is still `status`,
    /// and says whether it did. Its update time, the run's heartbeat, becomes now.
    fn save_message(
        conversation: &str,
        status: &str,
        message: &MessageRow,
    ) -> impl Future<Output = laravel::Result<bool>> + Send;

    /// Counts `tokens` that a step of the user's spent, in a table of their own beside the
    /// conversations', which deleting a conversation leaves.
    fn spend(user: &U, tokens: u64) -> impl Future<Output = laravel::Result<()>> + Send;

    /// The tokens that the user's steps spent since `since`, in every panel.
    fn spent_tokens(user: &U, since: &str) -> impl Future<Output = laravel::Result<u64>> + Send;

    /// Deletes the conversations of `panel` whose last message is older than `before`, with their
    /// messages, and says how many went. With `tenants`, `panel` is a panel's place without a
    /// tenant, and the conversations of each of its tenants go too. `nested` are the places of the
    /// panels at a path under it, as `/admin/desk` is under `/admin`, whose conversations and their
    /// tenants' stay.
    fn prune(
        panel: &str,
        tenants: bool,
        nested: &[String],
        before: &str,
    ) -> impl Future<Output = laravel::Result<u64>> + Send;

    /// Erases the user whose key is `user`, as JSON, from the table: it deletes their conversations, with
    /// the count of the tokens they spent. It returns how many rows it deleted, or
    /// `None`, as its default does, when the store can't, which `halogen:forget-user` tells.
    fn forget_user(user: &Value) -> impl Future<Output = laravel::Result<Option<u64>>> + Send {
        let _ = user;
        async { Ok(None) }
    }

    /// Whether the database has the three tables, which `halogen:doctor` checks.
    fn has_table() -> impl Future<Output = laravel::Result<bool>> + Send;
}

/// A conversation as its row holds it.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct ConversationRow {
    /// Its ID, a ULID.
    pub id: String,
    /// Its title, decrypted.
    pub title: String,
    /// The message whose run goes on or went last without its end being written.
    pub running_message_id: Option<String>,
    /// When its last message was written.
    pub last_message_at: String,
}

impl ConversationRow {
    /// The conversation `id`, whose last run ended.
    pub fn new(id: impl Into<String>, title: impl Into<String>, last_message_at: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            running_message_id: None,
            last_message_at: last_message_at.into(),
        }
    }
}

/// Where a page of conversations starts: after the last one of the page before.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct ConversationCursor {
    /// The last one's time.
    pub last_message_at: String,
    /// The last one's ID, which orders those of one time.
    pub id: String,
}

impl ConversationCursor {
    /// The cursor after the conversation `id`.
    pub fn new(last_message_at: impl Into<String>, id: impl Into<String>) -> Self {
        Self {
            last_message_at: last_message_at.into(),
            id: id.into(),
        }
    }
}

/// A conversation that a first message opens.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct NewConversation {
    /// Its ID, a ULID.
    pub id: String,
    /// Its title, to encrypt.
    pub title: String,
    /// The answer whose run it starts with.
    pub running_message_id: String,
}

impl NewConversation {
    /// The conversation `id`, which starts with the run of the answer `running_message_id`.
    pub fn new(id: impl Into<String>, title: impl Into<String>, running_message_id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            running_message_id: running_message_id.into(),
        }
    }
}

/// A message as its row holds it.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct MessageRow {
    /// Its ID, a ULID.
    pub id: String,
    /// Its place in the conversation.
    pub position: i32,
    /// `user` or `assistant`.
    pub role: String,
    /// `running`, `awaiting_approval`, `completed`, `stopped`, `failed` or `interrupted`.
    pub status: String,
    /// What the browser draws, decrypted.
    pub parts: Value,
    /// What the provider needs again, with the frozen proposals, decrypted.
    pub steps: Value,
    /// The tokens that the provider read for it.
    pub input_tokens: i32,
    /// The tokens that the provider wrote for it.
    pub output_tokens: i32,
    /// When it was written.
    pub created_at: String,
    /// When it was written last: while it runs, the run's heartbeat.
    pub updated_at: String,
}

impl MessageRow {
    /// The message `id` at `position`, written once at `created_at`, without parts, steps or tokens.
    pub fn new(
        id: impl Into<String>,
        position: i32,
        role: impl Into<String>,
        status: impl Into<String>,
        created_at: impl Into<String>,
    ) -> Self {
        let created_at = created_at.into();
        Self {
            id: id.into(),
            position,
            role: role.into(),
            status: status.into(),
            parts: Value::Array(Vec::new()),
            steps: Value::Array(Vec::new()),
            input_tokens: 0,
            output_tokens: 0,
            updated_at: created_at.clone(),
            created_at,
        }
    }
}

/// A message to store.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct NewMessage {
    /// Its ID, a ULID.
    pub id: String,
    /// Its place in the conversation.
    pub position: i32,
    /// `user` or `assistant`.
    pub role: &'static str,
    /// Its status, as [`MessageRow::status`].
    pub status: &'static str,
    /// What the browser draws.
    pub parts: Value,
    /// What the provider needs again.
    pub steps: Value,
}

impl NewMessage {
    /// The message `id` at `position`, without parts or steps.
    pub fn new(id: impl Into<String>, position: i32, role: &'static str, status: &'static str) -> Self {
        Self {
            id: id.into(),
            position,
            role,
            status,
            parts: Value::Array(Vec::new()),
            steps: Value::Array(Vec::new()),
        }
    }
}

pub(crate) trait UserConversations<U>: Send + Sync {
    fn conversations<'a>(
        &'a self,
        user: &'a U,
        panel: &'a str,
        after: Option<&'a ConversationCursor>,
        limit: u64,
    ) -> BoxFuture<'a, Vec<ConversationRow>>;

    fn conversation<'a>(&'a self, user: &'a U, panel: &'a str, id: &'a str) -> BoxFuture<'a, Option<ConversationRow>>;

    /// Stores the conversation with its first messages, in one transaction.
    fn open<'a>(
        &'a self,
        user: &'a U,
        panel: &'a str,
        conversation: NewConversation,
        messages: Vec<NewMessage>,
    ) -> BoxFuture<'a, ()>;

    /// Starts the run of the last of `messages`, which it stores, in one transaction: nothing when
    /// the conversation's run changed since it held `running`, or its answer since the request read it
    /// as `read`. That answer becomes `settled`, as a message that declines its proposals makes it.
    fn admit<'a>(
        &'a self,
        id: &'a str,
        running: Option<&'a str>,
        read: Option<&'a MessageRow>,
        settled: Option<MessageRow>,
        messages: Vec<NewMessage>,
    ) -> BoxFuture<'a, bool>;

    /// Starts the run of `message` again, from `awaiting_approval`, in one transaction: nothing when
    /// another run took the conversation, or the message was answered or changed since the request read
    /// it, as when its run went on to other proposals. A waiting answer keeps the conversation, so the
    /// claim is from the message to itself.
    fn resume<'a>(&'a self, id: &'a str, message: &'a MessageRow) -> BoxFuture<'a, bool>;

    fn rename<'a>(&'a self, user: &'a U, panel: &'a str, id: &'a str, title: &'a str) -> BoxFuture<'a, bool>;

    fn delete<'a>(&'a self, user: &'a U, panel: &'a str, id: &'a str) -> BoxFuture<'a, bool>;

    fn release<'a>(&'a self, id: &'a str, message: &'a str) -> BoxFuture<'a, ()>;

    fn messages<'a>(&'a self, conversation: &'a str, limit: u64) -> BoxFuture<'a, Vec<MessageRow>>;

    fn message<'a>(&'a self, conversation: &'a str, id: &'a str) -> BoxFuture<'a, Option<MessageRow>>;

    fn save_message<'a>(
        &'a self,
        conversation: &'a str,
        status: &'a str,
        message: &'a MessageRow,
    ) -> BoxFuture<'a, bool>;

    fn spend<'a>(&'a self, user: &'a U, tokens: u64) -> BoxFuture<'a, ()>;

    fn spent_tokens<'a>(&'a self, user: &'a U, since: &'a str) -> BoxFuture<'a, u64>;

    fn prune<'a>(&'a self, panel: &'a str, tenants: bool, nested: &'a [String], before: &'a str) -> BoxFuture<'a, u64>;

    fn forget_user<'a>(&self, user: &'a Value) -> BoxFuture<'a, Option<u64>>;

    fn has_table(&self) -> BoxFuture<'static, bool>;
}

struct Store<S, U>(PhantomData<fn() -> (S, U)>);

impl<S, U> UserConversations<U> for Store<S, U>
where
    S: ConversationStore<U> + laravel::model::Model,
    U: Sync + 'static,
{
    fn conversations<'a>(
        &'a self,
        user: &'a U,
        panel: &'a str,
        after: Option<&'a ConversationCursor>,
        limit: u64,
    ) -> BoxFuture<'a, Vec<ConversationRow>> {
        Box::pin(S::conversations(user, panel, after, limit))
    }

    fn conversation<'a>(&'a self, user: &'a U, panel: &'a str, id: &'a str) -> BoxFuture<'a, Option<ConversationRow>> {
        Box::pin(S::conversation(user, panel, id))
    }

    fn open<'a>(
        &'a self,
        user: &'a U,
        panel: &'a str,
        conversation: NewConversation,
        messages: Vec<NewMessage>,
    ) -> BoxFuture<'a, ()> {
        Box::pin(async move {
            let id = conversation.id.clone();
            transaction_on(&connection::<S>()?, async {
                S::create(user, panel, conversation).await?;
                for message in messages {
                    S::add_message(&id, message).await?;
                }
                Ok(())
            })
            .await
        })
    }

    fn admit<'a>(
        &'a self,
        id: &'a str,
        running: Option<&'a str>,
        read: Option<&'a MessageRow>,
        settled: Option<MessageRow>,
        messages: Vec<NewMessage>,
    ) -> BoxFuture<'a, bool> {
        Box::pin(async move {
            let Some(last) = messages.last().map(|message| message.id.clone()) else {
                return Ok(false);
            };
            claimed(
                transaction_on(&connection::<S>()?, async {
                    if !S::claim(id, running, &last).await? {
                        return Err(laravel::abort(409));
                    }
                    if let Some(read) = read {
                        unchanged::<S, U>(id, read).await?;
                        if let Some(settled) = &settled
                            && !S::save_message(id, &read.status, settled).await?
                        {
                            return Err(laravel::abort(409));
                        }
                    }
                    for message in messages {
                        S::add_message(id, message).await?;
                    }
                    Ok(())
                })
                .await,
            )
        })
    }

    fn resume<'a>(&'a self, id: &'a str, message: &'a MessageRow) -> BoxFuture<'a, bool> {
        Box::pin(async move {
            claimed(
                transaction_on(&connection::<S>()?, async {
                    let running = MessageRow {
                        status: "running".to_owned(),
                        ..message.clone()
                    };
                    if !S::claim(id, Some(&message.id), &message.id).await? {
                        return Err(laravel::abort(409));
                    }
                    unchanged::<S, U>(id, message).await?;
                    if !S::save_message(id, "awaiting_approval", &running).await? {
                        return Err(laravel::abort(409));
                    }
                    Ok(())
                })
                .await,
            )
        })
    }

    fn rename<'a>(&'a self, user: &'a U, panel: &'a str, id: &'a str, title: &'a str) -> BoxFuture<'a, bool> {
        Box::pin(S::rename(user, panel, id, title))
    }

    fn delete<'a>(&'a self, user: &'a U, panel: &'a str, id: &'a str) -> BoxFuture<'a, bool> {
        Box::pin(async move { transaction_on(&connection::<S>()?, S::delete(user, panel, id)).await })
    }

    fn release<'a>(&'a self, id: &'a str, message: &'a str) -> BoxFuture<'a, ()> {
        Box::pin(S::release(id, message))
    }

    fn messages<'a>(&'a self, conversation: &'a str, limit: u64) -> BoxFuture<'a, Vec<MessageRow>> {
        Box::pin(S::messages(conversation, limit))
    }

    fn message<'a>(&'a self, conversation: &'a str, id: &'a str) -> BoxFuture<'a, Option<MessageRow>> {
        Box::pin(S::message(conversation, id))
    }

    fn save_message<'a>(
        &'a self,
        conversation: &'a str,
        status: &'a str,
        message: &'a MessageRow,
    ) -> BoxFuture<'a, bool> {
        Box::pin(S::save_message(conversation, status, message))
    }

    fn spend<'a>(&'a self, user: &'a U, tokens: u64) -> BoxFuture<'a, ()> {
        Box::pin(S::spend(user, tokens))
    }

    fn spent_tokens<'a>(&'a self, user: &'a U, since: &'a str) -> BoxFuture<'a, u64> {
        Box::pin(S::spent_tokens(user, since))
    }

    fn prune<'a>(&'a self, panel: &'a str, tenants: bool, nested: &'a [String], before: &'a str) -> BoxFuture<'a, u64> {
        Box::pin(async move { transaction_on(&connection::<S>()?, S::prune(panel, tenants, nested, before)).await })
    }

    fn forget_user<'a>(&self, user: &'a Value) -> BoxFuture<'a, Option<u64>> {
        Box::pin(async move { transaction_on(&connection::<S>()?, S::forget_user(user)).await })
    }

    fn has_table(&self) -> BoxFuture<'static, bool> {
        Box::pin(S::has_table())
    }
}

// Whether a claim's transaction committed: a `409` within it rolled it back.
fn claimed(ended: laravel::Result<()>) -> laravel::Result<bool> {
    match ended {
        Ok(()) => Ok(true),
        Err(error) if error.status().as_u16() == 409 => Ok(false),
        Err(error) => Err(error),
    }
}

// A `409` unless the answer is still as the request read it. The claim before it holds the conversation's row until the
// transaction ends, so no other request's claim changes the answer meanwhile.
async fn unchanged<S: ConversationStore<U>, U>(conversation: &str, read: &MessageRow) -> laravel::Result<()> {
    match S::message(conversation, &read.id).await? {
        Some(now) if super::conversation::is_unchanged(read, &now) => Ok(()),
        _ => Err(laravel::abort(409)),
    }
}

/// The panel's conversations, kept in the host's tables.
pub(crate) type Conversations<U> = Arc<dyn UserConversations<U>>;

pub(crate) fn of<S, U>() -> Conversations<U>
where
    S: ConversationStore<U> + laravel::model::Model,
    U: Sync + 'static,
{
    Arc::new(Store::<S, U>(PhantomData))
}
