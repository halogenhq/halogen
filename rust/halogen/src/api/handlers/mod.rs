//! The handlers of the panel's API, each behind [`AuthenticateApi`](super::auth::AuthenticateApi),
//! whose caller they read with [`caller`](super::auth::caller).

pub(crate) mod panel_actions;
pub(crate) mod search;
