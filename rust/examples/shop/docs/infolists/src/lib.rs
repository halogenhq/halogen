//! The samples of docs/rust/infolists, which the pages include by region.

// The samples keep the reader's private items, which nothing calls.
#![allow(dead_code)]

// The samples are the reader's app code, which names the shop's modules from its crate
// root.
use app::{admin, models};

pub mod code_entry;
pub mod color_entry;
pub mod entry_basics;
pub mod icon_entry;
pub mod image_entry;
pub mod index;
pub mod key_value_entry;
pub mod progress_entry;
pub mod repeatable_entry;
pub mod text_entry;
