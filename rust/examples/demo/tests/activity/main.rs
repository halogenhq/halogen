//! The newsroom's activity log: a post's timeline on its View page, as each role may see it, the
//! entries that a moderator's bulk approval shares, the Activity page where admins and the board
//! review the day's changes, the restore of a post's earlier values, and the year that `halogen:prune`
//! keeps.

#[path = "../support/mod.rs"]
mod support;

mod bulk;
mod page;
mod prune;
mod restore;
mod timeline;
mod way_in;
