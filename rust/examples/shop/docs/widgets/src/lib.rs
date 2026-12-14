//! The samples of docs/rust/widgets, which the pages include by region.

// The samples keep the reader's private items, which nothing calls.
#![allow(dead_code)]

// The samples are the reader's app code, which names the shop's modules from its crate
// root.
use app::{admin, models, policies};

pub mod charts;
pub mod dashboards;
pub mod stats;
pub mod table_widgets;
pub mod write_a_widget;
