//! The samples of docs/rust/tables' filter layout and filter pages that run as tests or
//! declare items that Laravel for Rust discovers, which the pages include by region.

// The samples keep the reader's private items, which no test calls.
#![allow(dead_code)]

mod date_filter;
mod filter_basics;
mod query_builder;
mod query_filter;
mod select_filter;
mod ternary_filter;
mod trashed_filter;
