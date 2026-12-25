use std::future::Future;
use std::marker::PhantomData;
use std::sync::Arc;

use serde_json::Value;

use crate::resource::BoxFuture;

/// The discussions' table, which the host's model implements with
/// `#[derive(halogen::DiscussionStore)]`: typed queries of the messages of one context, a record of a
/// resource or a page, and of the users who write and read them.
#[diagnostic::on_unimplemented(
    message = "`{Self}` doesn't keep the discussions of a `{U}`",
    label = "derive `halogen::DiscussionStore` for this `#[model]`",
    note = "add `#[derive(halogen::DiscussionStore)]` and `#[discussion(user = {U})]` to `{Self}`, or run \
            `halogen:install --discussions`, which writes the model and its migration"
)]
pub trait DiscussionStore<U>: Send + Sync + 'static {
    /// Writes `message` and returns its ID, a ULID.
    fn post(message: NewMessage) -> impl Future<Output = laravel::Result<String>> + Send;

    /// Up to `limit` of the context's messages, newest first, older than the message `before` when
    /// given.
    fn page(
        context: ContextRef<'_>,
        before: Option<&str>,
        limit: u64,
    ) -> impl Future<Output = laravel::Result<Vec<StoredMessage<U>>>> + Send;

    /// The context's message whose ID is `id`, deleted or not.
    fn find(
        context: ContextRef<'_>,
        id: &str,
    ) -> impl Future<Output = laravel::Result<Option<StoredMessage<U>>>> + Send;

    /// Writes the message's new `body` and `mentions`, and when it was edited.
    fn edit(id: &str, body: String, mentions: Vec<Value>) -> impl Future<Output = laravel::Result<()>> + Send;

    /// Marks the message as deleted, which keeps its row, so that its replies keep their thread.
    fn delete(id: &str) -> impl Future<Output = laravel::Result<()>> + Send;

    /// The ID of the context's newest message that isn't deleted.
    fn latest(context: ContextRef<'_>) -> impl Future<Output = laravel::Result<Option<String>>> + Send;

    /// How many of the context's messages that `reader` didn't write, and that aren't deleted, came
    /// after the message `seen`, or all of them without it.
    fn unread(
        context: ContextRef<'_>,
        reader: &U,
        seen: Option<&str>,
    ) -> impl Future<Output = laravel::Result<u64>> + Send;

    /// The authors of the thread of the message `thread`, its own and its replies', whose accounts
    /// still exist.
    fn participants(context: ContextRef<'_>, thread: &str) -> impl Future<Output = laravel::Result<Vec<U>>> + Send;

    /// The users whose keys `keys` hold, as JSON. A key that isn't one of the users' is left out.
    fn users(keys: &[Value]) -> impl Future<Output = laravel::Result<Vec<U>>> + Send;

    /// Up to `limit` users whose searched columns contain `search`, whom the mention picker then
    /// narrows to those who may read the context.
    fn search_users(search: &str, limit: u64) -> impl Future<Output = laravel::Result<Vec<U>>> + Send;

    /// The keys of the contexts of `panel` of the type `context_type` that have messages, each once,
    /// which `halogen:prune` checks.
    fn keys(panel: &str, context_type: &str) -> impl Future<Output = laravel::Result<Vec<String>>> + Send;

    /// Deletes the messages of the contexts of `panel` of the type `context_type` whose keys are
    /// `keys`, and returns how many it deleted.
    fn forget(panel: &str, context_type: &str, keys: &[String]) -> impl Future<Output = laravel::Result<u64>> + Send;

    /// Whether the database has the table, which `halogen:doctor` checks.
    fn has_table() -> impl Future<Output = laravel::Result<bool>> + Send
    where
        Self: laravel::model::Model + Sized,
    {
        async {
            let table = <Self as laravel::model::Model>::META.table;
            crate::model_database::connection::<Self>()?
                .schema()
                .has_table(table)
                .await
        }
    }
}

/// The context of a discussion as the table keys it: its panel, its type, a resource's slug or a
/// page's, and its key, a record's primary key as text, or for a page the key of the tenant that it is
/// discussed under, empty without one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ContextRef<'a> {
    /// The panel's path.
    pub panel: &'a str,
    /// The resource's slug, or the page's.
    pub context_type: &'a str,
    /// The record's primary key, as text, or for a page its tenant's key, empty without one.
    pub key: &'a str,
}

/// A message to write.
#[derive(Debug, Clone, PartialEq)]
pub struct NewMessage {
    /// The author's key, as JSON.
    pub author: Value,
    /// The panel's path.
    pub panel: String,
    /// The resource's slug, or the page's.
    pub context_type: String,
    /// The record's primary key, as text, or for a page its tenant's key, empty without one.
    pub context_key: String,
    /// The message that it replies to, which is never a reply itself.
    pub parent: Option<String>,
    /// The body, as Markdown.
    pub body: String,
    /// The keys of the users whom it mentions and who may read the context.
    pub mentions: Vec<Value>,
}

/// A message as the store reads it, with its author when their account still exists.
#[derive(Debug, Clone, PartialEq)]
pub struct StoredMessage<U> {
    /// The message's ID, a ULID.
    pub id: String,
    /// The message that it replies to.
    pub parent: Option<String>,
    /// Who wrote it, while their account exists.
    pub author: Option<U>,
    /// The body, as Markdown.
    pub body: String,
    /// The keys of the users whom it mentions.
    pub mentions: Vec<Value>,
    /// When it was posted, in RFC 3339.
    pub created_at: String,
    /// When it was last edited, in RFC 3339.
    pub edited_at: Option<String>,
    /// When it was deleted, in RFC 3339.
    pub deleted_at: Option<String>,
}

pub(crate) trait KeepDiscussions: Send + Sync {
    fn keys<'a>(&self, panel: &'a str, context_type: &'a str) -> BoxFuture<'a, Vec<String>>;

    fn forget<'a>(&self, panel: &'a str, context_type: &'a str, keys: &'a [String]) -> BoxFuture<'a, u64>;

    fn has_table(&self) -> BoxFuture<'static, bool>;
}

pub(crate) trait UserDiscussions<U>: KeepDiscussions {
    fn post(&self, message: NewMessage) -> BoxFuture<'static, String>;

    fn page<'a>(
        &self,
        context: ContextRef<'a>,
        before: Option<&'a str>,
        limit: u64,
    ) -> BoxFuture<'a, Vec<StoredMessage<U>>>;

    fn find<'a>(&self, context: ContextRef<'a>, id: &'a str) -> BoxFuture<'a, Option<StoredMessage<U>>>;

    fn edit<'a>(&self, id: &'a str, body: String, mentions: Vec<Value>) -> BoxFuture<'a, ()>;

    fn delete<'a>(&self, id: &'a str) -> BoxFuture<'a, ()>;

    fn latest<'a>(&self, context: ContextRef<'a>) -> BoxFuture<'a, Option<String>>;

    fn unread<'a>(&self, context: ContextRef<'a>, reader: &'a U, seen: Option<&'a str>) -> BoxFuture<'a, u64>;

    fn participants<'a>(&self, context: ContextRef<'a>, thread: &'a str) -> BoxFuture<'a, Vec<U>>;

    fn users<'a>(&self, keys: &'a [Value]) -> BoxFuture<'a, Vec<U>>;

    fn search_users<'a>(&self, search: &'a str, limit: u64) -> BoxFuture<'a, Vec<U>>;
}

struct Store<S, U>(PhantomData<fn() -> (S, U)>);

impl<S: DiscussionStore<U> + laravel::model::Model, U: Send + Sync + 'static> KeepDiscussions for Store<S, U> {
    fn keys<'a>(&self, panel: &'a str, context_type: &'a str) -> BoxFuture<'a, Vec<String>> {
        Box::pin(S::keys(panel, context_type))
    }

    fn forget<'a>(&self, panel: &'a str, context_type: &'a str, keys: &'a [String]) -> BoxFuture<'a, u64> {
        Box::pin(S::forget(panel, context_type, keys))
    }

    fn has_table(&self) -> BoxFuture<'static, bool> {
        Box::pin(S::has_table())
    }
}

impl<S: DiscussionStore<U> + laravel::model::Model, U: Send + Sync + 'static> UserDiscussions<U> for Store<S, U> {
    fn post(&self, message: NewMessage) -> BoxFuture<'static, String> {
        Box::pin(S::post(message))
    }

    fn page<'a>(
        &self,
        context: ContextRef<'a>,
        before: Option<&'a str>,
        limit: u64,
    ) -> BoxFuture<'a, Vec<StoredMessage<U>>> {
        Box::pin(S::page(context, before, limit))
    }

    fn find<'a>(&self, context: ContextRef<'a>, id: &'a str) -> BoxFuture<'a, Option<StoredMessage<U>>> {
        Box::pin(S::find(context, id))
    }

    fn edit<'a>(&self, id: &'a str, body: String, mentions: Vec<Value>) -> BoxFuture<'a, ()> {
        Box::pin(S::edit(id, body, mentions))
    }

    fn delete<'a>(&self, id: &'a str) -> BoxFuture<'a, ()> {
        Box::pin(S::delete(id))
    }

    fn latest<'a>(&self, context: ContextRef<'a>) -> BoxFuture<'a, Option<String>> {
        Box::pin(S::latest(context))
    }

    fn unread<'a>(&self, context: ContextRef<'a>, reader: &'a U, seen: Option<&'a str>) -> BoxFuture<'a, u64> {
        Box::pin(S::unread(context, reader, seen))
    }

    fn participants<'a>(&self, context: ContextRef<'a>, thread: &'a str) -> BoxFuture<'a, Vec<U>> {
        Box::pin(S::participants(context, thread))
    }

    fn users<'a>(&self, keys: &'a [Value]) -> BoxFuture<'a, Vec<U>> {
        Box::pin(S::users(keys))
    }

    fn search_users<'a>(&self, search: &'a str, limit: u64) -> BoxFuture<'a, Vec<U>> {
        Box::pin(S::search_users(search, limit))
    }
}

pub(crate) fn of<S: DiscussionStore<U> + laravel::model::Model, U: Send + Sync + 'static>()
-> Arc<dyn UserDiscussions<U>> {
    Arc::new(Store::<S, U>(PhantomData))
}
