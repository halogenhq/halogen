//! The Staff resource at `/admin/staff`: the list and its role-gated columns, the vertical tabs of
//! the form with the password and its confirmation, the avatar and the beats, the invitation that
//! the Create page sends in place of an insert, the View page, stale saves, the API token that admins
//! regenerate in the form, the Contact details page beside the profile, and the Posts and Reviews
//! managers.

#[path = "../support/mod.rs"]
mod support;

mod actions;
mod conflicts;
mod contact_details;
mod form;
mod invitations;
mod list;
mod live_validation;
mod relation_managers;
