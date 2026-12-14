//! The samples of docs/rust/concepts, which the pages include by region.

// The samples keep the reader's private items, which nothing calls.
#![allow(dead_code)]

// The samples are the reader's app code, which names the shop's modules from its crate
// root.
use app::models;

pub mod authorization;
pub mod performance;
pub mod schema_and_renderers;
pub mod type_safety;
pub mod writes;
