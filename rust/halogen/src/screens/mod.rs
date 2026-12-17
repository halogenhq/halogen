//! The screens that the assistant composes (P56): tables, figures and charts that a query of the
//! panel's resources fills for each viewer, which a user may save, share and pin.
//! [`Panel::screens`](crate::Panel::screens) keeps the saved ones.

mod resolve;
pub(crate) mod show;
mod store;
mod view;

pub(crate) use self::resolve::{Faults, Figure, Resolved, resolve, resolve_part};
pub use self::resolve::{MAX_FIGURES, MAX_PARTS};
pub use self::store::{NewScreen, ScreenChanges, ScreenStore, StoredScreen};
pub(crate) use self::store::{Screens, of};
pub(crate) use self::view::{UNAVAILABLE, view};
use crate::PanelUser;
use crate::panel::AnyPanel;

// The panel's path, and the tenant's key in a panel with tenants, since a screen names a tenant's own records.
pub(crate) fn place<U: PanelUser>(panel: &AnyPanel<U>) -> String {
    match crate::tenancy::current_key().filter(|_| panel.tenancy.is_enabled()) {
        Some(key) => format!("{}/{key}", panel.path),
        None => panel.path.to_string(),
    }
}

// The URL of the request's panel, or of its tenant.
pub(crate) fn base_url<U: PanelUser>(panel: &AnyPanel<U>) -> String {
    crate::tenancy::current_url()
        .or_else(crate::resource_url::current_panel_url)
        .unwrap_or_else(|| panel.path.to_string())
}
