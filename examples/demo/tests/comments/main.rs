//! The Comments moderation queue at `/admin/comments`: its tabs, search, filters and sidebar badge,
//! `Approve`, `MarkAsSpam` and their bulk group, and the comment form.

#[path = "../support/mod.rs"]
mod support;

mod form;
mod inline_status;
mod moderation;
mod queue;
mod saved_views;
