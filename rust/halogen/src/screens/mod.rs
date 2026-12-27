//! The screens that the assistant composes (P56): tables, figures and charts that a query of the
//! panel's resources fills for each viewer, which a user may save, share and pin.
//! [`Panel::screens`](crate::Panel::screens) keeps the saved ones.

mod bounds;
pub(crate) mod card;
mod resolve;
pub(crate) mod show;
mod store;
mod view;

pub(crate) use self::resolve::{Faults, Figure, Resolved, resolve, resolve_part};
pub use self::store::{NewScreen, PinnedScreen, ScreenChanges, ScreenStore, StoredScreen};
pub(crate) use self::store::{Screens, of};
pub(crate) use self::view::{UNAVAILABLE, view};
use crate::PanelUser;
use crate::panel::AnyPanel;

// Where the assistant keeps a user's conversations and screens: the panel's domain and path, since two panels on two
// hosts may share a path, and the tenant's key in a panel with tenants, since a screen names a tenant's own records.
pub(crate) fn place<U: PanelUser>(panel: &AnyPanel<U>) -> String {
    let panel_place = panel.channel_path();
    match crate::tenancy::current_key().filter(|_| panel.tenancy.is_enabled()) {
        Some(key) => format!("{panel_place}/{key}"),
        None => panel_place,
    }
}

// The URL of the request's panel, or of its tenant.
pub(crate) fn base_url<U: PanelUser>(panel: &AnyPanel<U>) -> String {
    crate::tenancy::current_url()
        .or_else(crate::resource_url::current_panel_url)
        .unwrap_or_else(|| panel.path.to_string())
}
