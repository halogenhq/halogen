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
//!     pub record_title: Option<String>,
//!     pub event: String,
//!     pub batch: Option<String>,
//!     pub tenant: Option<String>,
//!     pub origin: Option<Json<halogen::events::Origin>>,
//!     pub changes: Json<Vec<halogen::events::FieldChange>>,
//!     pub restored_from: Option<String>,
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
//! write's transaction, and commits or rolls back with it. It keeps the record's title as the write left it, which
//! the page shows and searches once the record is gone. A title column whose value is secret leaves no title, and a
//! resource's `record_title` hook leaves what it returns. [`FilesNotDeleted`] follows a delete that
//! committed. The entries of one bulk run share a batch, and each entry keeps its event's [`Origin`],
//! which the column leaves empty for the panel's own pages.
//! A resource that `#[halogen::resource(.., without_activity_log)]` leaves out records none.
//! The save of a schema page's form, [`PageSaved`], is recorded under the page's slug, without a
//! record, unless `#[halogen::page(.., without_activity_log)]` leaves it out. So is the run of an
//! action on no record, with the action's name as its event and no changes: a resource's under its
//! slug ([`ResourceActionRan`]), a page's header action under the page's ([`PageActionRan`]), and
//! one of the panel's own, such as the user menu's, under none ([`PanelActionRan`]).
//! The security events that have an actor are recorded too, without a record, once they are
//! dispatched: [`LoggedIn`], [`LoggedOut`], [`AuthorizationDenied`], [`ExportDownloaded`],
//! [`ImportStarted`] and [`ImportEnded`], and those that change a user's own way in:
//! [`LoggedOutForInactivity`], [`LoginExpired`], [`PasswordReset`], [`PasswordChanged`],
//! [`OtherDevicesLoggedOut`], [`SecondFactorChanged`],
//! [`RecoveryCodesRegenerated`],
//! [`EmailChangeRequested`], [`EmailChanged`], [`EmailChangeReverted`], [`ImpersonationStarted`],
//! [`ImpersonationStopped`], [`AccessTokenCreated`], [`AccessTokenRevoked`], [`AiClientAuthorized`],
//! [`AiClientRevoked`] and [`AiScopeElevated`]. An entry holds no password, code, token or secret.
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
//! the page, a resource's entries without a record to those who may list it, and what another user
//! changed on the panel's profile page stays between them and the panel. Under tenants, what no
//! policy decides, the entries of a record that is gone and those without a record, shows under the
//! tenant that wrote it alone, and one of no tenant, such as a login, where its user may access the
//! tenant. A record store tells a record that is gone from one that the user may not see with
//! [`Capability::Exists`](crate::store::Capability::Exists). An entry of a client names it after its
//! actor, as "Minh Nguyen via Claude".
//!
//! [`RecordCreated`]: crate::events::RecordCreated
//! [`RecordUpdated`]: crate::events::RecordUpdated
//! [`RecordDeleted`]: crate::events::RecordDeleted
//! [`FilesNotDeleted`]: crate::events::FilesNotDeleted
//! [`ActionRan`]: crate::events::ActionRan
//! [`BulkActionRan`]: crate::events::BulkActionRan
//! [`LoggedIn`]: crate::events::LoggedIn
//! [`LoggedOut`]: crate::events::LoggedOut
//! [`PageSaved`]: crate::events::PageSaved
//! [`ResourceActionRan`]: crate::events::ResourceActionRan
//! [`PageActionRan`]: crate::events::PageActionRan
//! [`PanelActionRan`]: crate::events::PanelActionRan
//! [`LoggedOutForInactivity`]: crate::events::LoggedOutForInactivity
//! [`LoginExpired`]: crate::events::LoginExpired
//! [`PasswordReset`]: crate::events::PasswordReset
//! [`PasswordChanged`]: crate::events::PasswordChanged
//! [`OtherDevicesLoggedOut`]: crate::events::OtherDevicesLoggedOut
//! [`SecondFactorChanged`]: crate::events::SecondFactorChanged
//! [`RecoveryCodesRegenerated`]: crate::events::RecoveryCodesRegenerated
//! [`EmailChangeRequested`]: crate::events::EmailChangeRequested
//! [`EmailChanged`]: crate::events::EmailChanged
//! [`EmailChangeReverted`]: crate::events::EmailChangeReverted
//! [`ImpersonationStarted`]: crate::events::ImpersonationStarted
//! [`ImpersonationStopped`]: crate::events::ImpersonationStopped
//! [`AccessTokenCreated`]: crate::events::AccessTokenCreated
//! [`AccessTokenRevoked`]: crate::events::AccessTokenRevoked
//! [`AiClientAuthorized`]: crate::events::AiClientAuthorized
//! [`AiClientRevoked`]: crate::events::AiClientRevoked
//! [`AiScopeElevated`]: crate::events::AiScopeElevated
//! [`AuthorizationDenied`]: crate::events::AuthorizationDenied
//! [`ExportDownloaded`]: crate::events::ExportDownloaded
//! [`ImportEnded`]: crate::events::ImportEnded
//! [`ImportStarted`]: crate::events::ImportStarted
//! [`Origin`]: crate::events::Origin

pub(crate) mod export;
pub(crate) mod items;
pub(crate) mod links;
pub(crate) mod listeners;
pub(crate) mod names;
pub(crate) mod page;
pub(crate) mod restore;
pub(crate) mod runs;
pub(crate) mod store;
pub(crate) mod timeline;

use std::sync::Arc;

use laravel::time::ZonedDateTimeArithmetic;

pub(crate) use self::page::ActivityReach;
pub use self::page::ActivityUrl;
pub(crate) use self::store::key_text;
pub use self::store::{ActivityQuery, ActivityRecord, ActivityTimelinePage, NewActivity, StoredActivity};
use crate::resource::BoxAbility;

// The event of a page's save, whose entry holds the page's slug as its resource and no record.
pub(crate) const PAGE_SAVED: &str = "page_saved";

pub(crate) struct ActivityLog<U> {
    pub(crate) store: Arc<dyn store::UserActivity<U>>,
    pub(crate) page: Option<BoxAbility<U>>,
    pub(crate) export: Option<BoxAbility<U>>,
    pub(crate) retention: Option<ZonedDateTimeArithmetic>,
}

impl<U> Clone for ActivityLog<U> {
    fn clone(&self) -> Self {
        Self {
            store: Arc::clone(&self.store),
            page: self.page.clone(),
            export: self.export.clone(),
            retention: self.retention,
        }
    }
}
