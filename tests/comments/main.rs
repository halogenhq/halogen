//! The Comments moderation queue at `/admin/comments`: its tabs, search, filters and sidebar badge,
//! the status that a row changes, `Approve`, `MarkAsSpam` and their bulk group, the undo of an
//! approval, the trash of deleted comments, and the comment form.

#[path = "../support/mod.rs"]
mod support;

mod form;
mod inline_status;
mod moderation;
mod queue;
mod realtime;
mod saved_views;
mod trash;
mod undo;
