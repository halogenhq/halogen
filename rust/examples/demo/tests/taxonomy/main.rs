//! The magazine's taxonomy: Categories at `/admin/categories`, a tree of sections found by slug in
//! the order of the website's menu, and Tags at `/admin/tags`, the hashtags that editors curate.

#[path = "../support/mod.rs"]
mod support;

mod categories;
mod related_posts;
mod reordering;
mod tags;
mod tree;
