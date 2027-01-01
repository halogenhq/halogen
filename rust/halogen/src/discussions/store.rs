use std::future::Future;
use std::marker::PhantomData;
use std::sync::Arc;

use laravel::str::Ulid;
use laravel::time::{SignedDuration, Timestamp};
use serde_json::Value;

use crate::PanelUser;
use crate::resource::BoxFuture;
use crate::schema::{DiscussionAnswerRead, DiscussionAnswerStatus};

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

    /// Deletes the message's row, that of an answer that never came.
    fn forget_message(id: &str) -> impl Future<Output = laravel::Result<()>> + Send;

    /// Writes an answer of the assistant's that runs, without a body, and returns its ID, a ULID.
    fn start_answer(answer: NewAnswer) -> impl Future<Output = laravel::Result<String>> + Send;

    /// Writes the Markdown and what the model read of the running answer whose ID is `id`. False when it no
    /// longer runs.
    fn complete_answer(
        id: &str,
        body: String,
        read: DiscussionAnswerRead,
    ) -> impl Future<Output = laravel::Result<bool>> + Send;

    /// Marks the running answer whose ID is `id` failed. False when it no longer runs.
    fn fail_answer(id: &str) -> impl Future<Output = laravel::Result<bool>> + Send;

    /// Whether an answer runs in the context.
    fn is_answering(context: ContextRef<'_>) -> impl Future<Output = laravel::Result<bool>> + Send;

    /// The ID of the context's newest message that isn't deleted. An answer counts once it completed.
    fn latest(context: ContextRef<'_>) -> impl Future<Output = laravel::Result<Option<String>>> + Send;

    /// How many of the context's messages that `reader` didn't write, and that aren't deleted, came
    /// after the message `seen`, or all of them without it. An answer counts once it completed, for the user
    /// who asked too.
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

    /// Whether the table has the columns of the assistant's answers, which `halogen:doctor` checks.
    fn has_answer_columns() -> impl Future<Output = laravel::Result<bool>> + Send
    where
        Self: laravel::model::Model + Sized,
    {
        async {
            let table = <Self as laravel::model::Model>::META.table;
            crate::model_database::connection::<Self>()?
                .schema()
                .has_columns(table, ["answers_id", "answer_status", "answer_read"])
                .await
        }
    }

    /// Erases the user whose key is `user`, as JSON, from the table: it empties the messages that they
    /// wrote and the answers that they asked for, and takes them out of the mentions of the others. It returns how many rows it changed, or
    /// `None`, as its default does, when the store can't, which `halogen:forget-user` tells.
    fn forget_user(user: &Value) -> impl Future<Output = laravel::Result<Option<u64>>> + Send {
        let _ = user;
        async { Ok(None) }
    }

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
#[non_exhaustive]
pub struct ContextRef<'a> {
    /// The panel's path.
    pub panel: &'a str,
    /// The resource's slug, or the page's.
    pub context_type: &'a str,
    /// The record's primary key, as text, or for a page its tenant's key, empty without one.
    pub key: &'a str,
}

impl<'a> ContextRef<'a> {
    /// The record whose key is `key`, of the type `context_type`, in the panel at `panel`.
    pub const fn new(panel: &'a str, context_type: &'a str, key: &'a str) -> Self {
        Self {
            panel,
            context_type,
            key,
        }
    }
}

/// A message to write.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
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

impl NewMessage {
    /// A message of `author`, a user's key, that opens a thread in `context` and mentions nobody.
    pub fn new(author: impl Into<Value>, context: ContextRef<'_>, body: impl Into<String>) -> Self {
        Self {
            author: author.into(),
            panel: context.panel.to_owned(),
            context_type: context.context_type.to_owned(),
            context_key: context.key.to_owned(),
            parent: None,
            body: body.into(),
            mentions: Vec::new(),
        }
    }
}

/// An answer of the assistant's to start.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct NewAnswer {
    /// The key of the user who asked, as JSON.
    pub asker: Value,
    /// The panel's path.
    pub panel: String,
    /// The resource's slug.
    pub context_type: String,
    /// The record's primary key, as text.
    pub context_key: String,
    /// The message that asked.
    pub question: String,
    /// The message that opened the question's thread, or the question itself.
    pub thread: String,
}

impl NewAnswer {
    /// An answer to `question`, a message that `asker`, a user's key, wrote in `context` and that opened its thread.
    pub fn new(asker: impl Into<Value>, context: ContextRef<'_>, question: impl Into<String>) -> Self {
        let question = question.into();
        Self {
            asker: asker.into(),
            panel: context.panel.to_owned(),
            context_type: context.context_type.to_owned(),
            context_key: context.key.to_owned(),
            thread: question.clone(),
            question,
        }
    }
}

/// What makes a message an answer of the assistant's, whose author is the user who asked.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct StoredAnswer {
    /// The ID of the question that it answers.
    pub question: String,
    /// Where it is. One that ran for ten minutes lost its worker, so it reads as failed.
    pub status: DiscussionAnswerStatus,
    /// What the model read, for one that completed.
    pub read: Option<DiscussionAnswerRead>,
}

impl StoredAnswer {
    /// The answer to the message `question`, without what the model read.
    pub fn new(question: impl Into<String>, status: DiscussionAnswerStatus) -> Self {
        Self {
            question: question.into(),
            status,
            read: None,
        }
    }
}

/// A message as the store reads it, with its author when their account still exists.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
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
    /// On an answer of the assistant's alone.
    pub answer: Option<StoredAnswer>,
}

impl<U> StoredMessage<U> {
    /// The message `id`, which opened a thread at `created_at`, without an author.
    pub fn new(id: impl Into<String>, body: impl Into<String>, created_at: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            parent: None,
            author: None,
            body: body.into(),
            mentions: Vec::new(),
            created_at: created_at.into(),
            edited_at: None,
            deleted_at: None,
            answer: None,
        }
    }

    pub(crate) fn is_unfinished(&self) -> bool {
        self.answer
            .as_ref()
            .is_some_and(|answer| answer.status != DiscussionAnswerStatus::Completed)
    }

    /// Whether `user`, a user's key, wrote it, or asked for the answer that it is.
    pub(crate) fn is_by(&self, user: &Value) -> laravel::Result<bool>
    where
        U: PanelUser,
    {
        match &self.author {
            Some(author) => Ok(&super::mentions::key_of(author)? == user),
            None => Ok(false),
        }
    }

    /// Whether the user `reader` has the message: an answer that failed is its asker's alone.
    pub(crate) fn is_seen_by(&self, reader: &Value) -> laravel::Result<bool>
    where
        U: PanelUser,
    {
        Ok(!self.has_failed() || self.is_by(reader)?)
    }

    pub(crate) fn has_failed(&self) -> bool {
        self.answer
            .as_ref()
            .is_some_and(|answer| answer.status == DiscussionAnswerStatus::Failed)
    }
}

// An answer that takes longer has lost its worker.
const LONGEST_ANSWER: SignedDuration = SignedDuration::from_mins(10);

/// When an answer that still runs was started at the latest for its worker to be lost.
pub fn lost_answers_until() -> Timestamp {
    laravel::now().timestamp() - LONGEST_ANSWER
}

/// An ID that sorts after `question`, which two of one millisecond don't by themselves.
pub fn ulid_after(question: &Ulid) -> Ulid {
    loop {
        let id = laravel::str::ulid();
        if id > *question {
            return id;
        }
    }
}

/// The answer that a message's columns hold.
pub fn stored_answer(
    question: Option<String>,
    status: Option<&str>,
    read: Option<Value>,
    created_at: &Timestamp,
) -> Option<StoredAnswer> {
    let status = match status? {
        "completed" => DiscussionAnswerStatus::Completed,
        "running" if *created_at > lost_answers_until() => DiscussionAnswerStatus::Running,
        _ => DiscussionAnswerStatus::Failed,
    };
    Some(StoredAnswer {
        question: question?,
        status,
        read: read.and_then(|read| serde_json::from_value(read).ok()),
    })
}

pub(crate) trait KeepDiscussions: Send + Sync {
    fn keys<'a>(&self, panel: &'a str, context_type: &'a str) -> BoxFuture<'a, Vec<String>>;

    fn forget<'a>(&self, panel: &'a str, context_type: &'a str, keys: &'a [String]) -> BoxFuture<'a, u64>;

    fn has_table(&self) -> BoxFuture<'static, bool>;

    fn has_answer_columns(&self) -> BoxFuture<'static, bool>;

    fn forget_user<'a>(&self, user: &'a Value) -> BoxFuture<'a, Option<u64>>;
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

    fn forget_message<'a>(&self, id: &'a str) -> BoxFuture<'a, ()>;

    fn start_answer(&self, answer: NewAnswer) -> BoxFuture<'static, String>;

    fn complete_answer<'a>(&self, id: &'a str, body: String, read: DiscussionAnswerRead) -> BoxFuture<'a, bool>;

    fn fail_answer<'a>(&self, id: &'a str) -> BoxFuture<'a, bool>;

    fn is_answering<'a>(&self, context: ContextRef<'a>) -> BoxFuture<'a, bool>;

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

    fn forget_user<'a>(&self, user: &'a Value) -> BoxFuture<'a, Option<u64>> {
        Box::pin(S::forget_user(user))
    }

    fn has_answer_columns(&self) -> BoxFuture<'static, bool> {
        Box::pin(S::has_answer_columns())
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

    fn forget_message<'a>(&self, id: &'a str) -> BoxFuture<'a, ()> {
        Box::pin(S::forget_message(id))
    }

    fn start_answer(&self, answer: NewAnswer) -> BoxFuture<'static, String> {
        Box::pin(S::start_answer(answer))
    }

    fn complete_answer<'a>(&self, id: &'a str, body: String, read: DiscussionAnswerRead) -> BoxFuture<'a, bool> {
        Box::pin(S::complete_answer(id, body, read))
    }

    fn fail_answer<'a>(&self, id: &'a str) -> BoxFuture<'a, bool> {
        Box::pin(S::fail_answer(id))
    }

    fn is_answering<'a>(&self, context: ContextRef<'a>) -> BoxFuture<'a, bool> {
        Box::pin(S::is_answering(context))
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

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn status(stored: &str, minutes: i64) -> DiscussionAnswerStatus {
        let created_at = laravel::now().timestamp() - SignedDuration::from_mins(minutes);
        stored_answer(Some("01".to_owned()), Some(stored), None, &created_at)
            .unwrap()
            .status
    }

    #[laravel::test(app = crate::i18n::tests::localized)]
    fn an_answer_that_lost_its_worker_reads_as_failed(_app: laravel::Application) {
        assert_eq!(status("running", 9), DiscussionAnswerStatus::Running);
        assert_eq!(status("running", 10), DiscussionAnswerStatus::Failed);
        assert_eq!(status("completed", 10), DiscussionAnswerStatus::Completed);
    }

    #[laravel::test(app = crate::i18n::tests::localized)]
    fn a_users_message_is_no_answer_and_an_answer_keeps_what_it_read(_app: laravel::Application) {
        let now = laravel::now().timestamp();
        assert_eq!(stored_answer(None, None, None, &now), None);
        let read = json!({ "fields": ["Title"], "messages": 2 });
        let answer = stored_answer(Some("01".to_owned()), Some("completed"), Some(read), &now).unwrap();
        assert_eq!(
            answer.read,
            Some(DiscussionAnswerRead {
                fields: vec!["Title".to_owned()],
                messages: 2
            })
        );
    }

    #[test]
    fn an_answers_id_sorts_after_its_questions() {
        let question = laravel::str::ulid();
        assert!(ulid_after(&question) > question);
    }
}
