//! The samples of docs/rust/tables' filter layout and filter pages, which the pages
//! include by region.

// The samples keep the reader's private items, which nothing calls.
#![allow(dead_code)]

// The samples are the reader's app code, which names the shop's modules from its crate
// root.
use app::models;

pub mod date_filter;
pub mod filter_basics;
pub mod filter_layout;
pub mod query_builder;
pub mod query_filter;
pub mod select_filter;
pub mod ternary_filter;
pub mod trashed_filter;
