//! The filter examples for docs/tables and the soft-delete filter.

// The samples keep the reader's private items, which nothing calls.
#![allow(dead_code)]

// The samples are the reader's app code, which names the shop's modules from its crate
// root.
use app::models;

pub mod filters;
pub mod trashed_filter;
