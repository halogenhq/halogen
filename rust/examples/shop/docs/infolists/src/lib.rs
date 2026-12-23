//! The samples of docs/infolists, which the pages include by region.

// The samples keep the reader's private items, which nothing calls.
#![allow(dead_code)]

// The samples are the reader's app code, which names the shop's modules from its crate
// root.
use app::{admin, models};

pub mod entry_basics;
pub mod file_entry;
pub mod icon_entry;
pub mod index;
pub mod repeatable_entry;
pub mod text_entry;
