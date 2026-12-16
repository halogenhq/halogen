//! The samples of docs/rust/resources' global search, lifecycle hooks, replacing writes,
//! stale saves, soft deletes, exports, imports, lenses, record stores and activity log,
//! which the pages include by region.

// The samples keep the reader's private items, which nothing calls.
#![allow(dead_code)]

// The samples are the reader's app code, which names the shop's modules from its crate
// root.
use app::{admin, models, policies};

pub mod activity_log;
pub mod exports;
pub mod global_search;
pub mod imports;
pub mod lenses;
pub mod lifecycle_hooks;
pub mod replacing_writes;
pub mod soft_deletes;
pub mod stale_saves;
