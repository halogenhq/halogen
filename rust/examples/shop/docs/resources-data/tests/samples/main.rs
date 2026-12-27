//! The samples of docs/resources' global search, lifecycle hooks, replacing writes,
//! stale saves, soft deletes, exports, imports, lenses, record stores and activity log
//! that run as tests or declare items that Laravel Rust discovers, which the pages
//! include by region.

// The samples keep the reader's private items, which no test calls.
#![allow(dead_code)]

// The samples are the reader's app code, which names the shop's modules from its crate
// root.
use app::{models, stores};

mod activity_log;
mod drafts_and_publishing;
mod file_library;
mod global_search;
mod lenses;
mod lifecycle_hooks;
mod record_stores;
