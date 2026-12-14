//! The samples of docs/rust/tables' index and guides but filter layout, which the pages
//! include by region.

// The samples keep the reader's private items, which nothing calls.
#![allow(dead_code)]

// The samples are the reader's app code, which names the shop's modules from its crate
// root.
use app::{models, policies};

pub mod client_side;
pub mod custom_data;
pub mod editable_cells;
pub mod empty_state;
pub mod grouping;
pub mod index;
pub mod large_tables;
pub mod layout;
pub mod pagination;
pub mod reordering;
pub mod saved_views;
pub mod search;
pub mod sort;
pub mod summaries;
pub mod tabs;
