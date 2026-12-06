//! The Staff resource at `/admin/staff`: the list and its role-gated columns, the vertical tabs of
//! the form with the password and its confirmation, the avatar and the beats, the View page, stale
//! saves, the API token that admins regenerate in the form, and the Posts and Reviews managers.

#[path = "../support/mod.rs"]
mod support;

mod actions;
mod conflicts;
mod form;
mod list;
mod live_validation;
mod relation_managers;
