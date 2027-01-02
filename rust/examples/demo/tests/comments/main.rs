//! The Comments moderation queue at `/admin/comments`: its tabs, search, filters and sidebar badge,
//! the status that a row changes, `Approve`, `MarkAsSpam` and their bulk group, the undo of an
//! approval, the trash of deleted comments, the comment form, and the website's comments, which the
//! queue follows live.

#[path = "../support/mod.rs"]
mod support;

mod api;
mod form;
mod inline_status;
mod mcp;
mod moderation;
mod nested_trash;
mod queue;
mod realtime;
mod refused_writes;
mod related_trash;
mod saved_views;
mod section_comments;
mod trash;
mod trash_hooks;
mod undo;
mod website;
