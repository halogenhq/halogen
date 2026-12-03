//! The events of a panel's writes (D25), which audit logs, notifications and plugins listen to.
//!
//! A resource dispatches [`RecordCreated`], [`RecordUpdated`] and [`RecordDeleted`] after each write
//! of a record, [`ActionRan`] after each run of an action on one, and [`BulkActionRan`] after each
//! record that a bulk action ran on, inside the write's database transaction when the panel has one. A listener marked
//! `#[listener(at_dispatch)]` then runs inside it too, so that its own writes, such as an audit row,
//! commit or roll back with the record. Other listeners run once the transaction commits.
//!
//! ```ignore
//! use halogen::events::RecordUpdated;
//! use laravel::event::{Event, listener};
//!
//! #[listener(at_dispatch)]
//! pub async fn audit(event: Event<RecordUpdated>) -> laravel::Result<()> {
//!     for change in &event.changes {
//!         // Store `event.actor`, `event.resource`, `event.key` and the change...
//!     }
//!     Ok(())
//! }
//! ```
//!
//! The events aren't generic over the model, so that a plugin can listen to the writes of every
//! resource. Only the panel's own writes dispatch them, and those always write one record at a time:
//! a bulk action, such as the bulk delete, writes each record on its own.

use laravel::auth::Authenticatable;
use laravel::event::Event;
use laravel::queue::Queueable;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The hidden [context](laravel::context) value that holds the key of the user a panel request is
/// for, as JSON. `Authenticate` adds it, so the jobs and workflows that a resource's hooks start
/// read it too: `laravel::context::get_hidden::<i64>(halogen::events::ACTOR)`.
pub const ACTOR: &str = "halogen.actor";

/// The hidden context value that holds the path of the panel a request is for, such as `/admin`.
pub const PANEL: &str = "halogen.panel";

/// What a [`FieldChange`] shows instead of a value that the model keeps secret: a
/// `laravel::hash::PasswordHash` or `laravel::crypt::Encrypted` column, or one the model doesn't
/// serialize.
pub const MASKED: &str = "[redacted]";

/// A form field whose column a write changed, with its value before and after. A create's values
/// were `null` before, and a delete's are `null` after. A secret value is [`MASKED`], unless it is
/// `null`. A `#[belongs_to_many]` field's values are the keys of the records it links, as text.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FieldChange {
    /// The field's name.
    pub field: String,
    /// The value before the write.
    pub old: Value,
    /// The value after the write.
    pub new: Value,
}

macro_rules! write_event {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Event, Queueable)]
        pub struct $name {
            /// The path of the panel, such as `/admin`.
            pub panel: String,
            /// The resource's slug, such as `posts`.
            pub resource: String,
            /// The record's key, such as `42`.
            pub key: Value,
            /// The key of the user who wrote the record.
            pub actor: Value,
            /// The columns of the form's fields that the write changed.
            pub changes: Vec<FieldChange>,
        }

        impl $name {
            /// The change of `field`, if the write changed it.
            pub fn change(&self, field: &str) -> Option<&FieldChange> {
                self.changes.iter().find(|change| change.field == field)
            }
        }

        impl WriteEvent for $name {}
    };
}

write_event!(
    /// A panel created a record. Its changes hold the value of each of the form's fields.
    RecordCreated
);

write_event!(
    /// A panel updated a record. Its changes hold the fields whose columns the update changed.
    RecordUpdated
);

write_event!(
    /// A panel deleted a record. Its changes hold the value each of the form's fields had.
    RecordDeleted
);

macro_rules! action_event {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Event, Queueable)]
        pub struct $name {
            /// The path of the panel, such as `/admin`.
            pub panel: String,
            /// The resource's slug, such as `posts`.
            pub resource: String,
            /// The record's key, such as `42`.
            pub key: Value,
            /// The key of the user who ran the action.
            pub actor: Value,
            /// The action's wire name, such as `publish`.
            pub action: String,
            /// The columns of the form's fields that the action changed.
            pub changes: Vec<FieldChange>,
        }

        impl $name {
            /// The change of `field`, if the action changed it.
            pub fn change(&self, field: &str) -> Option<&FieldChange> {
                self.changes.iter().find(|change| change.field == field)
            }
        }

        impl WriteEvent for $name {}
    };
}

action_event!(
    /// A panel ran an action on a record (D26). Its changes hold the form's fields whose columns the
    /// action changed.
    ActionRan
);

action_event!(
    /// A panel ran a bulk action on one of the selected records, inside that record's transaction.
    /// A run on several records dispatches one for each record it ran on, and none for a record that
    /// it skipped or that rolled back. Its changes hold the form's fields whose columns the action
    /// changed.
    BulkActionRan
);

/// One of the write events, which
/// [`assert_write_event`](crate::testing::assert_write_event) asserts.
pub trait WriteEvent: std::fmt::Debug + Send + Sync + 'static {}

/// The panel and the actor of a write by `user`, which the events that `#[halogen::resource]`
/// dispatches carry.
pub fn origin<U: Authenticatable>(user: &U) -> laravel::Result<(String, Value)> {
    let panel = laravel::context::get_hidden(PANEL).unwrap_or_default();
    Ok((panel, serde_json::to_value(user.auth_id())?))
}
