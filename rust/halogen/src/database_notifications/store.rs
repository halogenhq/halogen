use std::any::TypeId;
use std::future::Future;
use std::marker::PhantomData;
use std::sync::Arc;

use laravel::container::Registrar;
use laravel::inertia::{ProvidesScrollMetadata, ScrollMetadata};
use laravel::queue::BatchId;
use serde::Serialize;
use serde_json::Value;

use super::NotifiableKey;
use crate::action::QueuedRun;
use crate::boot::short_name;
use crate::icon_nodes;
use crate::resource::BoxFuture;
use crate::schema::{self, IconNodes};

/// The table of the users' notifications, which the host's model implements with
/// `#[derive(halogen::DatabaseNotificationStore)]`: typed queries, each filtered by the user's key.
///
/// Each query of one notification, by its `id`, fails with a `404` when the user has no notification
/// with that `id`, as when it is another user's.
#[diagnostic::on_unimplemented(
    message = "`{Self}` doesn't keep the database notifications of a `{U}`",
    label = "derive `halogen::DatabaseNotificationStore` for this `#[model]`",
    note = "add `#[derive(halogen::DatabaseNotificationStore)]` and `#[database_notification(user = {U})]` to \
            `{Self}`, or run `halogen:install --notifications`, which writes the model and its migration"
)]
pub trait DatabaseNotificationStore<U>: Send + Sync + 'static {
    /// Stores `notification`, unread, for the user whose key `user` holds.
    fn store(
        user: NotifiableKey,
        notification: schema::Notification,
    ) -> impl Future<Output = laravel::Result<()>> + Send;

    /// Queues a queued action's `run` as a batch of the store's own jobs, which carry `user` and
    /// tell them how it went (see [`QueuedActions`](crate::action::QueuedActions)), and answers the
    /// batch's ID. The derive writes it; a store of its own queues no run.
    fn queue_run(user: &U, run: QueuedRun) -> impl Future<Output = laravel::Result<BatchId>> + Send {
        let _ = (user, run);
        async {
            Err(laravel::Error::msg(
                "the panel's notification store queues no run: derive `halogen::DatabaseNotificationStore` on it",
            ))
        }
    }

    /// How many of the user's notifications are unread.
    fn unread_count(user: &U) -> impl Future<Output = laravel::Result<u64>> + Send;

    /// A page of `per_page` of the user's notifications, newest first, after the cursor that the
    /// request's `cursor_name` query parameter holds.
    fn page(
        user: &U,
        per_page: u64,
        cursor_name: &str,
    ) -> impl Future<Output = laravel::Result<DatabaseNotificationPage>> + Send;

    /// Marks one of the user's notifications as read.
    fn mark_as_read(user: &U, id: &str) -> impl Future<Output = laravel::Result<()>> + Send;

    /// Marks one of the user's notifications as unread.
    fn mark_as_unread(user: &U, id: &str) -> impl Future<Output = laravel::Result<()>> + Send;

    /// Deletes one of the user's notifications.
    fn remove(user: &U, id: &str) -> impl Future<Output = laravel::Result<()>> + Send;

    /// Marks all the user's notifications as read.
    fn mark_all_as_read(user: &U) -> impl Future<Output = laravel::Result<()>> + Send;

    /// Deletes all the user's notifications.
    fn clear(user: &U) -> impl Future<Output = laravel::Result<()>> + Send;

    /// Erases the user whose key is `user`, as JSON, from the table: it deletes their notifications. It returns how
    /// many rows it deleted, or `None`, as its default does, when the store can't, which `halogen:forget-user` tells.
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

/// A page of a user's notifications, which serializes as `{ data }` for an infinite scroll prop
/// (`inertia::scroll`), whose cursors it carries.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DatabaseNotificationPage {
    data: Vec<schema::DatabaseNotification>,
    #[serde(skip_serializing_if = "IconNodes::is_empty")]
    icon_nodes: IconNodes,
    #[serde(skip)]
    scroll: ScrollMetadata,
}

impl DatabaseNotificationPage {
    /// The notifications of a page, with its cursors, as a cursor paginator's `scroll_metadata` gives
    /// them.
    pub fn new(notifications: Vec<schema::DatabaseNotification>, scroll: ScrollMetadata) -> Self {
        Self {
            icon_nodes: icon_nodes::of(&notifications),
            data: notifications,
            scroll,
        }
    }

    /// The page's notifications, newest first.
    pub fn notifications(&self) -> &[schema::DatabaseNotification] {
        &self.data
    }
}

impl ProvidesScrollMetadata for DatabaseNotificationPage {
    fn scroll_metadata(&self) -> ScrollMetadata {
        self.scroll.clone()
    }
}

// The channel doesn't know the user type.
trait StoreNotification: Send + Sync {
    fn store(&self, user: NotifiableKey, notification: schema::Notification) -> BoxFuture<'static, ()>;
}

struct Store<S, U>(PhantomData<fn() -> (S, U)>);

impl<S: DatabaseNotificationStore<U> + laravel::model::Model, U: 'static> StoreNotification for Store<S, U> {
    fn store(&self, user: NotifiableKey, notification: schema::Notification) -> BoxFuture<'static, ()> {
        Box::pin(S::store(user, notification))
    }
}

pub(crate) trait UserNotifications<U>: Send + Sync {
    fn model(&self) -> (TypeId, &'static str);

    fn register(&self, app: &mut Registrar);

    fn unread_count<'a>(&self, user: &'a U) -> BoxFuture<'a, u64>;

    fn page<'a>(&self, user: &'a U, per_page: u64, cursor_name: &'a str) -> BoxFuture<'a, DatabaseNotificationPage>;

    fn mark_as_read<'a>(&self, user: &'a U, id: &'a str) -> BoxFuture<'a, ()>;

    fn mark_as_unread<'a>(&self, user: &'a U, id: &'a str) -> BoxFuture<'a, ()>;

    fn remove<'a>(&self, user: &'a U, id: &'a str) -> BoxFuture<'a, ()>;

    fn mark_all_as_read<'a>(&self, user: &'a U) -> BoxFuture<'a, ()>;

    fn clear<'a>(&self, user: &'a U) -> BoxFuture<'a, ()>;

    fn forget_user<'a>(&self, user: &'a Value) -> BoxFuture<'a, Option<u64>>;

    fn has_table(&self) -> BoxFuture<'static, bool>;

    fn queue_run<'a>(&self, user: &'a U, run: QueuedRun) -> BoxFuture<'a, BatchId>;
}

impl<S: DatabaseNotificationStore<U> + laravel::model::Model, U: Sync + 'static> UserNotifications<U> for Store<S, U> {
    fn model(&self) -> (TypeId, &'static str) {
        (TypeId::of::<S>(), short_name::<S>())
    }

    fn register(&self, app: &mut Registrar) {
        app.instance_as::<dyn StoreNotification>(Arc::new(Store::<S, U>(PhantomData)));
    }

    fn unread_count<'a>(&self, user: &'a U) -> BoxFuture<'a, u64> {
        Box::pin(S::unread_count(user))
    }

    fn page<'a>(&self, user: &'a U, per_page: u64, cursor_name: &'a str) -> BoxFuture<'a, DatabaseNotificationPage> {
        Box::pin(S::page(user, per_page, cursor_name))
    }

    fn mark_as_read<'a>(&self, user: &'a U, id: &'a str) -> BoxFuture<'a, ()> {
        Box::pin(S::mark_as_read(user, id))
    }

    fn mark_as_unread<'a>(&self, user: &'a U, id: &'a str) -> BoxFuture<'a, ()> {
        Box::pin(S::mark_as_unread(user, id))
    }

    fn remove<'a>(&self, user: &'a U, id: &'a str) -> BoxFuture<'a, ()> {
        Box::pin(S::remove(user, id))
    }

    fn mark_all_as_read<'a>(&self, user: &'a U) -> BoxFuture<'a, ()> {
        Box::pin(S::mark_all_as_read(user))
    }

    fn clear<'a>(&self, user: &'a U) -> BoxFuture<'a, ()> {
        Box::pin(S::clear(user))
    }

    fn forget_user<'a>(&self, user: &'a Value) -> BoxFuture<'a, Option<u64>> {
        Box::pin(S::forget_user(user))
    }

    fn has_table(&self) -> BoxFuture<'static, bool> {
        Box::pin(S::has_table())
    }

    fn queue_run<'a>(&self, user: &'a U, run: QueuedRun) -> BoxFuture<'a, BatchId> {
        Box::pin(S::queue_run(user, run))
    }
}

pub(crate) fn of<S: DatabaseNotificationStore<U> + laravel::model::Model, U: Sync + 'static>()
-> Arc<dyn UserNotifications<U>> {
    Arc::new(Store::<S, U>(PhantomData))
}

pub(crate) async fn store(user: NotifiableKey, notification: schema::Notification) -> laravel::Result<()> {
    let store = laravel::resolve::<dyn StoreNotification>().await.map_err(|_| {
        laravel::Error::msg(
            "the panel has no database notifications: add `.database_notifications::<DatabaseNotification>()` \
             to the panel, and the model that `halogen:install --notifications` writes",
        )
    })?;
    store.store(user, notification).await
}
