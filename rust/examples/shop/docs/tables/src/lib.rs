//! The list and query examples for docs/tables.

// The samples keep the reader's private items, which nothing calls.
#![allow(dead_code)]

// The samples are the reader's app code, which names the shop's modules from its crate
// root.
use app::{models, policies};

pub mod board;
pub mod calendar;
pub mod custom_data;
pub mod grouping;
pub mod index;
pub mod layout;
pub mod reordering;
pub mod saved_views;
pub mod search;
