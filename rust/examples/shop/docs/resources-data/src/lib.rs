//! Resource samples included by region in docs/resources.

// The samples keep the reader's private items, which nothing calls.
#![allow(dead_code)]

// The samples are the reader's app code, which names the shop's modules from its crate
// root.
use app::{admin, models, policies, stores};

pub mod activity_log;
pub mod drafts_and_publishing;
pub mod exports;
pub mod file_library;
pub mod global_search;
pub mod lenses;
pub mod lifecycle_hooks;
pub mod record_stores;
pub mod soft_deletes;
