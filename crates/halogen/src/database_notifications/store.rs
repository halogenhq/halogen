use std::future::Future;
use std::marker::PhantomData;
use std::sync::Arc;

use laravel::container::Registrar;
use laravel::inertia::{ProvidesScrollMetadata, ScrollMetadata};
use serde::Serialize;

use super::NotifiableKey;
use crate::resource::BoxFuture;
use crate::schema;

/// The table of the users' notifications, which the host's model implements with
/// `#[halogen::database_notification(user = User)]`: typed queries, each filtered by the user's key.
///
/// Each query of one notification, by its `id`, fails with a `404` when the user has no notification
/// with that `id`, as when it is another user's.
pub trait DatabaseNotificationStore<U>: Send + Sync + 'static {
    /// Stores `notification`, unread, for the user whose key `user` holds.
    fn store(
        user: NotifiableKey,
        notification: schema::Notification,
    ) -> impl Future<Output = laravel::Result<()>> + Send;

    /// How many of the user's notifications are unread.
    fn unread_count(user: &U) -> impl Future<Output = laravel::Result<u64>> + Send;

    /// A page of `per_page` of the user's notifications, newest first, after the cursor that the
    /// request's `cursor_name` query parameter holds.
    fn page(
        user: &U,
        per_page: u64,
        cursor_name: &str,
    ) -> impl Future<Output = laravel::Result<DatabaseNotificationPage>> + Send;

    fn mark_as_read(user: &U, id: &str) -> impl Future<Output = laravel::Result<()>> + Send;

    fn mark_as_unread(user: &U, id: &str) -> impl Future<Output = laravel::Result<()>> + Send;

    /// Deletes one of the user's notifications.
    fn remove(user: &U, id: &str) -> impl Future<Output = laravel::Result<()>> + Send;

    fn mark_all_as_read(user: &U) -> impl Future<Output = laravel::Result<()>> + Send;

    /// Deletes all the user's notifications.
    fn clear(user: &U) -> impl Future<Output = laravel::Result<()>> + Send;
}

/// A page of a user's notifications, which serializes as `{ data }` for an infinite scroll prop
/// (`inertia::scroll`), whose cursors it carries.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DatabaseNotificationPage {
    data: Vec<schema::DatabaseNotification>,
    #[serde(skip)]
    scroll: ScrollMetadata,
}

impl DatabaseNotificationPage {
    /// The notifications of a page, with its cursors, as a cursor paginator's `scroll_metadata` gives
    /// them.
    pub fn new(notifications: Vec<schema::DatabaseNotification>, scroll: ScrollMetadata) -> Self {
        Self {
            data: notifications,
            scroll,
        }
    }

    pub fn notifications(&self) -> &[schema::DatabaseNotification] {
        &self.data
    }
}

impl ProvidesScrollMetadata for DatabaseNotificationPage {
    fn scroll_metadata(&self) -> ScrollMetadata {
        self.scroll.clone()
    }
}

/// The store that [`Database`](super::Database) sends to, whose user type the channel doesn't know.
trait StoreNotification: Send + Sync {
    fn store(&self, user: NotifiableKey, notification: schema::Notification) -> BoxFuture<'static, ()>;
}

struct Store<S, U>(PhantomData<fn() -> (S, U)>);

impl<S: DatabaseNotificationStore<U>, U: 'static> StoreNotification for Store<S, U> {
    fn store(&self, user: NotifiableKey, notification: schema::Notification) -> BoxFuture<'static, ()> {
        Box::pin(S::store(user, notification))
    }
}

/// Makes `S` the store that [`Database`](super::Database) sends to.
#[expect(
    dead_code,
    reason = "`Panel::database_notifications` (P13 T13.3) registers its store"
)]
pub(crate) fn register<S: DatabaseNotificationStore<U>, U: 'static>(app: &mut Registrar) {
    app.instance_as::<dyn StoreNotification>(Arc::new(Store::<S, U>(PhantomData)));
}

/// Stores `notification` through the registered store.
pub(super) async fn store(user: NotifiableKey, notification: schema::Notification) -> laravel::Result<()> {
    let store = laravel::resolve::<dyn StoreNotification>().await.map_err(|_| {
        laravel::Error::msg(
            "the panel has no database notifications: add `.database_notifications::<DatabaseNotification>()` \
             to the panel, and the model that `halogen:install --notifications` writes",
        )
    })?;
    store.store(user, notification).await
}
