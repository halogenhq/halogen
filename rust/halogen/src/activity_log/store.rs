use std::future::Future;
use std::marker::PhantomData;
use std::sync::Arc;

use laravel::inertia::ScrollMetadata;
use serde_json::Value;

use crate::events::{FieldChange, Origin};
use crate::resource::BoxFuture;

/// The activity log's table, which the host's model implements with
/// `#[derive(halogen::ActivityLogStore)]`: typed queries of the panel's entries, newest first.
#[diagnostic::on_unimplemented(
    message = "`{Self}` doesn't keep the activity log of a `{U}`",
    label = "derive `halogen::ActivityLogStore` for this `#[model]`",
    note = "add `#[derive(halogen::ActivityLogStore)]` and `#[activity_log(user = {U})]` to `{Self}`, or run \
            `halogen:install --activity-log`, which writes the model and its migration"
)]
pub trait ActivityLogStore<U>: Send + Sync + 'static {
    /// Writes `activity`, in the transaction of the write that it records, if any.
    fn record(activity: NewActivity) -> impl Future<Output = laravel::Result<()>> + Send;

    /// A page of `per_page` of the entries of one record of `resource`, newest first, after the
    /// cursor that the request's `cursor_name` query parameter holds.
    fn timeline(
        record: ActivityRecord<'_>,
        per_page: u64,
        cursor_name: &str,
    ) -> impl Future<Output = laravel::Result<ActivityTimelinePage<U>>> + Send;

    /// Up to `query.limit` of the entries that `query` keeps, newest first.
    fn list(query: &ActivityQuery) -> impl Future<Output = laravel::Result<Vec<StoredActivity<U>>>> + Send;

    /// The entries of `panel` whose IDs are `ids`, in any order: those that the log still keeps.
    fn find(panel: &str, ids: &[String]) -> impl Future<Output = laravel::Result<Vec<StoredActivity<U>>>> + Send;

    /// The users who have an entry in `panel`'s log, whom the Activity page filters by.
    fn actors(panel: &str) -> impl Future<Output = laravel::Result<Vec<U>>> + Send;

    /// Erases the user whose key is `user`, as JSON, from the table: it clears their ID from the
    /// entries of what they did, which stay. It returns how many rows it cleared, or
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

    /// Whether the table has its `record_title` column, which a table of Halogen 0.7 lacks and `halogen:doctor` checks.
    fn has_record_title() -> impl Future<Output = laravel::Result<bool>> + Send
    where
        Self: laravel::model::Model + Sized,
    {
        async {
            let table = <Self as laravel::model::Model>::META.table;
            crate::model_database::connection::<Self>()?
                .schema()
                .has_column(table, "record_title")
                .await
        }
    }

    /// Deletes `panel`'s entries written before `before`, in RFC 3339, which `halogen:prune` asks
    /// for past the panel's retention, and returns how many it deleted.
    fn prune(panel: &str, before: &str) -> impl Future<Output = laravel::Result<u64>> + Send;
}

/// An entry to write: who did what to which record of which panel, and through what.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct NewActivity {
    /// The actor's key, as JSON: `null` without one.
    pub user: Value,
    /// Where the write comes from: the panel's pages, or a client or another user that acts as the actor.
    pub origin: Origin,
    /// The panel's path, such as `/admin`.
    pub panel: String,
    /// The resource or the page that it happened on, by slug, a nested resource's under its parent's, as
    /// `meetups/agenda-items`: none for what concerns neither, such as a login or an action of the user menu.
    pub resource: Option<String>,
    /// The record's primary key, as text: none for what concerns no record, such as a page's save or
    /// an action of a list's header.
    pub record_key: Option<String>,
    /// The record's title when the entry is written, which outlives the record. Leave it out for what its readers may
    /// not see: the log keeps it as it is.
    pub record_title: Option<String>,
    /// `created`, `updated` or `deleted`, an action's wire name, `page_saved`, or a security event's
    /// name.
    pub event: String,
    /// The bulk run that the entry belongs to, which its other records' entries share.
    pub batch: Option<String>,
    /// The key of the tenant that the write ran under, as text, in a panel with tenancy: the
    /// Activity page shows the entries of a record that no longer exists only under that tenant.
    pub tenant: Option<String>,
    /// The fields that the write changed, projected and masked.
    pub changes: Vec<FieldChange>,
    /// The ID of the entry whose old values a restore put back, for the restore's entry.
    pub restored_from: Option<String>,
}

impl NewActivity {
    /// An entry of `event`, such as an action's wire name, in the log of the panel at `panel`: the panel's own, without
    /// an actor, a record or a tenant unless they are set.
    pub fn new(panel: impl Into<String>, event: impl Into<String>) -> Self {
        Self {
            user: Value::Null,
            origin: Origin::Panel,
            panel: panel.into(),
            resource: None,
            record_key: None,
            record_title: None,
            event: event.into(),
            batch: None,
            tenant: None,
            changes: Vec::new(),
            restored_from: None,
        }
    }

    /// Sets the [`user`](Self::user), by key.
    pub fn user(mut self, user: impl Into<Value>) -> Self {
        self.user = user.into();
        self
    }

    /// Sets the [`origin`](Self::origin), such as [`Origin::current`].
    pub fn origin(mut self, origin: Origin) -> Self {
        self.origin = origin;
        self
    }

    /// Sets the [`resource`](Self::resource) or the page, by slug.
    pub fn resource(mut self, resource: impl Into<String>) -> Self {
        self.resource = Some(resource.into());
        self
    }

    /// Sets the [`record_key`](Self::record_key), as [`key_text`] writes it.
    pub fn record_key(mut self, key: impl ToString) -> Self {
        self.record_key = Some(key.to_string());
        self
    }

    /// Sets the [`record_title`](Self::record_title).
    pub fn record_title(mut self, title: impl Into<Option<String>>) -> Self {
        self.record_title = title.into();
        self
    }

    /// Sets the [`batch`](Self::batch).
    pub fn batch(mut self, batch: impl Into<String>) -> Self {
        self.batch = Some(batch.into());
        self
    }

    /// Sets the [`tenant`](Self::tenant), by key.
    pub fn tenant(mut self, tenant: impl ToString) -> Self {
        self.tenant = Some(tenant.to_string());
        self
    }

    /// Sets the [`changes`](Self::changes).
    pub fn changes(mut self, changes: impl IntoIterator<Item = FieldChange>) -> Self {
        self.changes = changes.into_iter().collect();
        self
    }

    /// Sets [`restored_from`](Self::restored_from).
    pub fn restored_from(mut self, entry: impl Into<String>) -> Self {
        self.restored_from = Some(entry.into());
        self
    }
}

/// The record whose timeline a View page shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct ActivityRecord<'a> {
    /// The panel's path.
    pub panel: &'a str,
    /// The record's resource, by slug, as [`NewActivity`] names it.
    pub resource: &'a str,
    /// The record's primary key, as text.
    pub key: &'a str,
}

impl<'a> ActivityRecord<'a> {
    /// The record of `resource` whose key is `key`, in the panel at `panel`.
    pub const fn new(panel: &'a str, resource: &'a str, key: &'a str) -> Self {
        Self { panel, resource, key }
    }
}

/// What the Activity page reads: the entries of a panel, filtered, newest first, before an entry.
#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct ActivityQuery {
    /// The panel's path.
    pub panel: String,
    /// The resources and the pages whose entries the query keeps, by slug.
    pub resources: Vec<String>,
    /// Whether the query keeps the entries that concern no resource and no page, such as a login's.
    pub without_record: bool,
    /// The key of the tenant whose entries the query keeps, as text, with those that no tenant wrote and those of
    /// `shared_resources`: any tenant's when `None`.
    pub tenant: Option<String>,
    /// The resources whose records more than one tenant may reach, by name: the query keeps their entries whatever
    /// `tenant` is.
    pub shared_resources: Vec<String>,
    /// The keys of the actors whose entries the query keeps, as the query string has them: any actor's
    /// when empty.
    pub actors: Vec<String>,
    /// The events that the query keeps: any when empty.
    pub events: Vec<String>,
    /// The events that the query leaves out.
    pub without_events: Vec<String>,
    /// The record key that the entries must have.
    pub record_key: Option<String>,
    /// The text that the title of an entry's record contains, or that its key is.
    pub search: Option<String>,
    /// The first moment that the query keeps, in RFC 3339.
    pub from: Option<String>,
    /// The last moment that the query keeps, in RFC 3339.
    pub until: Option<String>,
    /// The entry before which the query starts, by ID: the newest when `None`.
    pub before: Option<String>,
    /// How many entries the query returns at most.
    pub limit: u64,
}

/// An entry as the store reads it, with its actor's user when the account still exists.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct StoredActivity<U> {
    /// The entry's ID, a ULID.
    pub id: String,
    /// The user who did it, when they still exist.
    pub actor: Option<U>,
    /// Where it comes from.
    pub origin: Origin,
    /// The user who acted as the actor in an impersonation, when they still exist.
    pub impersonator: Option<U>,
    /// The resource or the page that it happened on, by slug, as [`NewActivity`] names it.
    pub resource: Option<String>,
    /// The record's primary key, as text.
    pub record_key: Option<String>,
    /// The record's title when the entry was written.
    pub record_title: Option<String>,
    /// What happened.
    pub event: String,
    /// The bulk run of the entry.
    pub batch: Option<String>,
    /// How many entries the bulk run of the entry wrote.
    pub batch_size: Option<u64>,
    /// The key of the tenant that the write ran under, as text.
    pub tenant: Option<String>,
    /// The fields that the write changed, as the event carried them.
    pub changes: Vec<FieldChange>,
    /// The ID of the entry whose old values a restore put back, for the restore's entry.
    pub restored_from: Option<String>,
    /// When it happened, in RFC 3339.
    pub created_at: String,
}

impl<U> StoredActivity<U> {
    /// The entry `id` of `event`, which happened at `created_at`: the panel's own, with nothing else set.
    pub fn new(id: impl Into<String>, event: impl Into<String>, created_at: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            actor: None,
            origin: Origin::Panel,
            impersonator: None,
            resource: None,
            record_key: None,
            record_title: None,
            event: event.into(),
            batch: None,
            batch_size: None,
            tenant: None,
            changes: Vec::new(),
            restored_from: None,
            created_at: created_at.into(),
        }
    }
}

/// A page of a record's timeline, with the cursors of an infinite scroll prop.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ActivityTimelinePage<U> {
    /// The page's entries, newest first.
    pub entries: Vec<StoredActivity<U>>,
    /// The page's cursors, as a cursor paginator's `scroll_metadata` gives them.
    pub scroll: ScrollMetadata,
}

impl<U> ActivityTimelinePage<U> {
    /// The page of `entries`, with its cursors.
    pub const fn new(entries: Vec<StoredActivity<U>>, scroll: ScrollMetadata) -> Self {
        Self { entries, scroll }
    }
}

pub(crate) trait PruneActivity: Send + Sync {
    fn prune<'a>(&self, panel: &'a str, before: &'a str) -> BoxFuture<'a, u64>;
}

pub(crate) trait UserActivity<U>: PruneActivity {
    fn record(&self, activity: NewActivity) -> BoxFuture<'static, ()>;

    fn timeline<'a>(
        &self,
        record: ActivityRecord<'a>,
        per_page: u64,
        cursor_name: &'a str,
    ) -> BoxFuture<'a, ActivityTimelinePage<U>>;

    fn list<'a>(&self, query: &'a ActivityQuery) -> BoxFuture<'a, Vec<StoredActivity<U>>>;

    fn find<'a>(&self, panel: &'a str, ids: &'a [String]) -> BoxFuture<'a, Vec<StoredActivity<U>>>;

    fn actors<'a>(&self, panel: &'a str) -> BoxFuture<'a, Vec<U>>;

    fn forget_user<'a>(&self, user: &'a Value) -> BoxFuture<'a, Option<u64>>;

    fn has_table(&self) -> BoxFuture<'static, bool>;

    fn has_record_title(&self) -> BoxFuture<'static, bool>;
}

struct Store<S, U>(PhantomData<fn() -> (S, U)>);

impl<S: ActivityLogStore<U> + laravel::model::Model, U: Send + 'static> PruneActivity for Store<S, U> {
    fn prune<'a>(&self, panel: &'a str, before: &'a str) -> BoxFuture<'a, u64> {
        Box::pin(S::prune(panel, before))
    }
}

impl<S: ActivityLogStore<U> + laravel::model::Model, U: Send + 'static> UserActivity<U> for Store<S, U> {
    fn record(&self, activity: NewActivity) -> BoxFuture<'static, ()> {
        Box::pin(S::record(activity))
    }

    fn timeline<'a>(
        &self,
        record: ActivityRecord<'a>,
        per_page: u64,
        cursor_name: &'a str,
    ) -> BoxFuture<'a, ActivityTimelinePage<U>> {
        Box::pin(S::timeline(record, per_page, cursor_name))
    }

    fn list<'a>(&self, query: &'a ActivityQuery) -> BoxFuture<'a, Vec<StoredActivity<U>>> {
        Box::pin(S::list(query))
    }

    fn find<'a>(&self, panel: &'a str, ids: &'a [String]) -> BoxFuture<'a, Vec<StoredActivity<U>>> {
        Box::pin(S::find(panel, ids))
    }

    fn actors<'a>(&self, panel: &'a str) -> BoxFuture<'a, Vec<U>> {
        Box::pin(S::actors(panel))
    }

    fn forget_user<'a>(&self, user: &'a Value) -> BoxFuture<'a, Option<u64>> {
        Box::pin(S::forget_user(user))
    }

    fn has_table(&self) -> BoxFuture<'static, bool> {
        Box::pin(S::has_table())
    }

    fn has_record_title(&self) -> BoxFuture<'static, bool> {
        Box::pin(S::has_record_title())
    }
}

pub(crate) fn of<S: ActivityLogStore<U> + laravel::model::Model, U: Send + 'static>() -> Arc<dyn UserActivity<U>> {
    Arc::new(Store::<S, U>(PhantomData))
}

/// A record's primary key as the log keeps it: text as it is, and any other value as its JSON.
pub fn key_text(key: &Value) -> String {
    match key {
        Value::String(text) => text.clone(),
        key => key.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_key_is_kept_as_text() {
        assert_eq!(key_text(&json!(42)), "42");
        assert_eq!(
            key_text(&json!("01K7XRWX0E4CMFRGZ8F5T0XFJN")),
            "01K7XRWX0E4CMFRGZ8F5T0XFJN"
        );
    }
}
