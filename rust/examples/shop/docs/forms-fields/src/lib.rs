//! Shop samples for docs/forms, included by region.

// The samples keep the reader's private items, which nothing calls.
#![allow(dead_code)]

// The samples are the reader's app code, which names the shop's modules from its crate
// root.
use app::{admin, models};

pub mod checkbox_list;
pub mod date_time_picker;
pub mod relationship_select;
pub mod select;
pub mod slider;
pub mod text_input;
pub mod toggle;
