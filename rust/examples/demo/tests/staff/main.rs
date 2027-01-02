//! The Staff resource at `/admin/staff`: the list and its role-gated columns, its Top writers lens,
//! the vertical tabs of the form with the password and its confirmation, the avatar and the beats, the
//! invitation that the Create page sends in place of an insert, the View page, stale saves, the API
//! token that admins regenerate in the form, the Contact details page beside the profile, the Posts
//! and Reviews managers, the admins' impersonation of a writer, the role that an admin changes once they
//! confirmed it's them, what the newsroom forgets of a colleague who asks for it, and the staff's AI
//! access: the personal access tokens that each creates on
//! their profile and that an admin revokes from a colleague's Staff page, the AI clients that staff
//! connect to the newsroom's MCP server with OAuth, what those clients read of the staff, and the
//! Access page, which shows what a member's role may do of every ability that the panel checks, and the
//! Permissions plugin's roles, which the editor-in-chief narrows and gives on the Roles page and the Staff list,
//! the header of a record page, the scopes that a token offers a user who creates no record, and the writers' monthly fee statements.

#[path = "../support/mod.rs"]
mod support;

mod access;
mod actions;
mod ai_access;
mod api;
mod conflicts;
mod contact_details;
mod fee_statement;
mod forget_user;
mod form;
mod impersonation;
mod invitations;
mod join_row_repeater;
mod list;
mod mcp;
mod oauth;
mod permissions;
mod record_page_headers;
mod relation_managers;
mod roles;
mod token_scopes;
mod top_writers;
