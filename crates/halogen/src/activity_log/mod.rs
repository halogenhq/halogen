//! The activity log: who did what to which record of the panel, when, and which fields changed.
//!
//! [`Panel::activity_log`](crate::Panel::activity_log) turns it on over the host's table, whose
//! model `#[halogen::activity_log(user = User)]` implements [`ActivityLogStore`] for, as
//! `halogen:install --activity-log` writes it, so that `halogen` keeps no database driver:
//!
//! ```ignore
//! #[model(table = "activity_log")]
//! #[halogen::activity_log(user = User)]
//! pub struct ActivityEntry {
//!     pub id: Ulid,
//!     pub user_id: Option<i64>,
//!     pub panel: String,
//!     pub resource: Option<String>,
//!     pub record_key: Option<String>,
//!     pub event: String,
//!     pub batch: Option<String>,
//!     pub tenant: Option<String>,
//!     pub changes: Json<Vec<halogen::events::FieldChange>>,
//!     pub created_at: Timestamp,
//! }
//!
//! Panel::new(AdminPolicy::view_panel)
//!     .activity_log::<ActivityEntry>()
//!     .activity_log_page(AdminPolicy::view_activity)
//!     .activity_log_retention(1.year())
//! ```
//!
//! # Recording
//!
//! The panel listens at dispatch to its own write events (D25): [`RecordCreated`], [`RecordUpdated`],
//! [`RecordDeleted`], [`ActionRan`] and [`BulkActionRan`], so that each entry is written inside the
//! write's transaction, and commits or rolls back with it. The entries of one bulk run share a
//! batch. A resource that `#[halogen::resource(.., without_activity_log)]` leaves out records none.
//! The security events that have an actor are recorded too, without a record, once they are
//! dispatched: [`LoggedIn`], [`LoggedOut`], [`PasswordReset`], [`AuthorizationDenied`],
//! [`ExportDownloaded`] and [`ImportStarted`].
//!
//! Only the panel's own writes dispatch the write events, so a write of the host's own code, or of a
//! job, isn't recorded. Host code that should leave an entry writes it with the model's
//! [`ActivityLogStore::record`].
//!
//! # Retention
//!
//! The entries stay until [`activity_log_retention`](crate::Panel::activity_log_retention) sets how
//! long, after which `halogen:prune` deletes them.
//!
//! # Reading
//!
//! A record's View page shows its timeline to the users whom the resource's policy's optional
//! `view_activity`, or else its `view`, allows, and the panel's Activity page, at `{panel}/activity`,
//! lists every entry to the users whom [`activity_log_page`](crate::Panel::activity_log_page)'s
//! ability allows. An entry keeps the changes as its event carried them, projected and masked, and
//! each read narrows them to the fields that the viewer may see then.
//!
//! [`RecordCreated`]: crate::events::RecordCreated
//! [`RecordUpdated`]: crate::events::RecordUpdated
//! [`RecordDeleted`]: crate::events::RecordDeleted
//! [`ActionRan`]: crate::events::ActionRan
//! [`BulkActionRan`]: crate::events::BulkActionRan
//! [`LoggedIn`]: crate::events::LoggedIn
//! [`LoggedOut`]: crate::events::LoggedOut
//! [`PasswordReset`]: crate::events::PasswordReset
//! [`AuthorizationDenied`]: crate::events::AuthorizationDenied
//! [`ExportDownloaded`]: crate::events::ExportDownloaded
//! [`ImportStarted`]: crate::events::ImportStarted

pub(crate) mod listeners;
pub(crate) mod page;
pub(crate) mod store;
pub(crate) mod timeline;

use std::sync::Arc;

use laravel::time::Span;

pub use self::store::{
    ActivityLogStore, ActivityQuery, ActivityRecord, ActivityTimelinePage, NewActivity, StoredActivity, key_text,
};
use crate::resource::BoxAbility;

/// The hidden context value that holds the batch of the bulk run that the request or the job runs,
/// which each of its entries shares.
pub(crate) const BATCH: &str = "halogen.activity.batch";

/// The hidden context value that holds the key of the tenant that a request of a panel with tenancy
/// runs under, which the panel's tenant middleware adds, and the jobs that the request dispatches
/// inherit.
pub(crate) const TENANT: &str = "halogen.tenant";

/// The key of the tenant that the request runs under, or that the request that dispatched the
/// current job ran under, as text, which the activity log and the discussions store without the
/// tenant's type: `None` outside a tenant.
pub(crate) fn tenant_key() -> Option<String> {
    laravel::context::Context::current()
        .and_then(|_| laravel::context::get_hidden::<serde_json::Value>(TENANT))
        .filter(|key| !key.is_null())
        .map(|key| key_text(&key))
}

/// What a viewer may reach of the record of an entry of the activity log.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActivityReach {
    /// The policy's `view` lets the viewer see the record, at its route key.
    Viewable {
        /// The record's route key, which its View page's URL holds.
        route_key: String,
    },
    /// The record exists, and the viewer may not see it, or it is outside their scope.
    Hidden,
    /// No record has the key any more, so that the entry links nowhere.
    Gone,
}

/// The panel's activity log: its store, the ability that opens its Activity page, if any, and how
/// long `halogen:prune` keeps its entries, forever unless set.
pub(crate) struct ActivityLog<U> {
    pub(crate) store: Arc<dyn store::UserActivity<U>>,
    pub(crate) page: Option<BoxAbility<U>>,
    pub(crate) retention: Option<Span>,
}

impl<U> Clone for ActivityLog<U> {
    fn clone(&self) -> Self {
        Self {
            store: Arc::clone(&self.store),
            page: self.page.clone(),
            retention: self.retention,
        }
    }
}
