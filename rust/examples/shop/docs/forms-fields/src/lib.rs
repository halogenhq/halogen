//! The samples of docs/rust/forms' field pages from text input to hidden, which the pages
//! include by region.

// The samples keep the reader's private items, which nothing calls.
#![allow(dead_code)]

// The samples are the reader's app code, which names the shop's modules from its crate
// root.
use app::{admin, models};

pub mod checkbox;
pub mod checkbox_list;
pub mod color_picker;
pub mod date_range_picker;
pub mod date_time_picker;
pub mod hidden;
pub mod morph_to_select;
pub mod one_time_code_input;
pub mod radio;
pub mod relationship_select;
pub mod select;
pub mod slider;
pub mod text_input;
pub mod textarea;
pub mod time_picker;
pub mod toggle;
pub mod toggle_buttons;
