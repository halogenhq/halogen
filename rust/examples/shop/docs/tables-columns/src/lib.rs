//! The column examples for docs/tables.

// The samples keep the reader's private items, which nothing calls.
#![allow(dead_code)]

// The samples are the reader's app code, which names the shop's modules from its crate
// root.
use app::{admin, models};

pub mod column_basics;
pub mod editable_cells;
pub mod icon_column;
pub mod relationship_columns;
pub mod text_column;
