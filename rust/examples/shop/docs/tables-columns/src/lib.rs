//! The samples of docs/rust/tables' column pages, which the pages include by region.

// The samples keep the reader's private items, which nothing calls.
#![allow(dead_code)]

// The samples are the reader's app code, which names the shop's modules from its crate
// root.
use app::{admin, models};

pub mod checkbox_column;
pub mod color_column;
pub mod column_basics;
pub mod icon_column;
pub mod image_column;
pub mod progress_column;
pub mod relationship_columns;
pub mod select_column;
pub mod text_column;
pub mod text_formatting;
pub mod text_input_column;
pub mod toggle_column;
