//! Database notifications: [`Notification`](crate::Notification)s that a user keeps in the panel's
//! notifications until they remove them.
//!
//! laravel-rust has no `database` channel, so Halogen adds [`Database`], a package channel. Its
//! messages queue, wait for the transaction to commit and show in `notification::fake()` as any
//! channel's do. The table and its queries live in the host, so that `halogen` builds without a
//! database driver: `halogen:install --notifications` writes the model, whose
//! `#[halogen::database_notification(user = User)]` implements [`DatabaseNotificationStore`] for it.
//!
//! ```ignore
//! #[model(table = "notifications")]
//! #[halogen::database_notification(user = User)]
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
pub use self::store::{DatabaseNotificationPage, DatabaseNotificationStore};
