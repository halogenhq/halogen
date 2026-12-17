//! The samples of docs/rust/resources' global search, lifecycle hooks, replacing writes,
//! stale saves, soft deletes, exports, imports, lenses, record stores and activity log
//! that run as tests or declare items that Laravel for Rust discovers, which the pages
//! include by region.

// The samples keep the reader's private items, which no test calls.
#![allow(dead_code)]

// The samples are the reader's app code, which names the shop's modules from its crate
// root.
use app::{admin, models, stores};

mod activity_log;
mod global_search;
mod lenses;
mod record_stores;
mod replacing_writes;
mod stale_saves;
