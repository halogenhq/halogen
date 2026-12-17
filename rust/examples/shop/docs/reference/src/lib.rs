//! The samples of docs/rust/reference, which the pages include by region.

// The samples keep the reader's private items, which nothing calls.
#![allow(dead_code)]

// The samples are the reader's app code, which names the shop's modules from its crate
// root.
use app::{admin, models};

pub mod configuration;
pub mod databases;
pub mod routes;
pub mod server_api;
