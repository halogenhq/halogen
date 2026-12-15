//! Database notifications: [`Notification`](crate::Notification)s that a user keeps in the panel's
//! notifications until they remove them.
//!
//! laravel-rust has no `database` channel, so Halogen adds [`Database`], a package channel. Its
//! messages queue, wait for the transaction to commit and show in `notification::fake()` as any
//! channel's do. The table lives in the host, with its migration and its model, which
//! `halogen:install --notifications` writes and whose `#[derive(halogen::DatabaseNotificationStore)]`
//! implements [`DatabaseNotificationStore`](crate::store::DatabaseNotificationStore) for it.
//!
//! ```ignore
//! #[model(table = "notifications")]
//! #[derive(halogen::DatabaseNotificationStore)]
//! #[database_notification(user = User)]
//! pub struct DatabaseNotification {
//!     pub id: Ulid,
//!     pub user_id: i64,
//!     pub data: Json<halogen::schema::Notification>,
//!     pub read_at: Option<Timestamp>,
//!     pub created_at: Timestamp,
//! }
//!
//! Notification::new("Export ready").send_to_database(&user).await?;
//! ```

mod channel;
pub(crate) mod store;

pub use self::channel::{Database, NotifiableKey};
pub use self::store::DatabaseNotificationPage;
