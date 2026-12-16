//! The samples of docs/rust/deployment, which the pages include by region.

// The samples keep the reader's private items, which nothing calls.
#![allow(dead_code)]

// The samples are the reader's app code, which names the shop's modules from its crate
// root.
use app::{admin, models, policies};

pub mod csp;
pub mod deployment;
pub mod doctor;
pub mod files;
pub mod performance;
pub mod realtime;
pub mod server_rendering;
