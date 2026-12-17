//! The activity log: who did what to which record of the panel, when, and which fields changed.
//!
//! [`Panel::activity_log`](crate::Panel::activity_log) turns it on over the host's table, whose
//! model `#[derive(halogen::ActivityLogStore)]` implements [`ActivityLogStore`](crate::store::ActivityLogStore) for, as
//! `halogen:install --activity-log` writes it with its migration:
//!
//! ```ignore
//! #[model(table = "activity_log")]
//! #[derive(halogen::ActivityLogStore)]
//! #[activity_log(user = User)]
//! pub struct ActivityEntry {
//!     pub id: Ulid,
//!     pub user_id: Option<i64>,
//!     pub panel: String,
//!     pub resource: Option<String>,
//!     pub record_key: Option<String>,
//!     pub event: String,
//!     pub batch: Option<String>,
//!     pub tenant: Option<String>,
//!     pub origin: Option<Json<halogen::events::Origin>>,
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
//! batch, and each entry keeps its event's [`Origin`], which the column leaves empty for the panel's
//! own pages. A resource that `#[halogen::resource(.., without_activity_log)]` leaves out records none.
//! The save of a schema page's form, [`PageSaved`], is recorded under the page's slug, without a
//! record, unless `#[halogen::page(.., without_activity_log)]` leaves it out.
//! The security events that have an actor are recorded too, without a record, once they are
//! dispatched: [`LoggedIn`], [`LoggedOut`], [`PasswordReset`], [`AuthorizationDenied`],
//! [`ExportDownloaded`], [`ImportStarted`] and [`ImportEnded`].
//!
//! Only the panel's own writes dispatch the write events, so a write of the host's own code, or of a
//! job, isn't recorded. Host code that should leave an entry writes it with the model's
//! [`ActivityLogStore::record`](crate::store::ActivityLogStore::record).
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
//! ability allows. [`NavigationItem::activity`](crate::NavigationItem::activity) places its item in
//! the navigation, and [`ActivityUrl`] links to it with its filters set, such as one actor's. An
//! entry keeps the changes as its event carried them, projected and masked, and each read narrows
//! them to the fields that the viewer may see then. A page's entries show to the users who may open
//! the page, and what another user changed on the panel's profile page stays between them and the
//! panel. An entry of a client names it after its actor, as "Minh Nguyen via Claude".
//!
//! [`RecordCreated`]: crate::events::RecordCreated
//! [`RecordUpdated`]: crate::events::RecordUpdated
//! [`RecordDeleted`]: crate::events::RecordDeleted
//! [`ActionRan`]: crate::events::ActionRan
//! [`BulkActionRan`]: crate::events::BulkActionRan
//! [`LoggedIn`]: crate::events::LoggedIn
//! [`LoggedOut`]: crate::events::LoggedOut
//! [`PageSaved`]: crate::events::PageSaved
//! [`PasswordReset`]: crate::events::PasswordReset
//! [`AuthorizationDenied`]: crate::events::AuthorizationDenied
//! [`ExportDownloaded`]: crate::events::ExportDownloaded
//! [`ImportEnded`]: crate::events::ImportEnded
//! [`ImportStarted`]: crate::events::ImportStarted
//! [`Origin`]: crate::events::Origin

pub(crate) mod listeners;
pub(crate) mod page;
pub(crate) mod store;
pub(crate) mod timeline;

use std::sync::Arc;

use laravel::time::ZonedDateTimeArithmetic;

pub use self::page::ActivityUrl;
pub use self::store::{ActivityQuery, ActivityRecord, ActivityTimelinePage, NewActivity, StoredActivity, key_text};
use crate::resource::BoxAbility;

pub(crate) const BATCH: &str = "halogen.activity.batch";

// The event of a page's save, whose entry holds the page's slug as its resource and no record.
pub(crate) const PAGE_SAVED: &str = "page_saved";

/// What a viewer may reach of the record of an entry of the activity log.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActivityReach {
    /// The policy's `view` lets the viewer see the record.
    Viewable {
        /// The record's route key, which its View page's URL holds, or none when it has no View page.
        route_key: Option<String>,
    },
    /// The record exists, and the viewer may not see it, or it is outside their scope.
    Hidden,
    /// No record has the key any more, so that the entry links nowhere.
    Gone,
}

pub(crate) struct ActivityLog<U> {
    pub(crate) store: Arc<dyn store::UserActivity<U>>,
    pub(crate) page: Option<BoxAbility<U>>,
    pub(crate) retention: Option<ZonedDateTimeArithmetic>,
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
