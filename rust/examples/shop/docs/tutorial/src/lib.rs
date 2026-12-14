//! The samples of docs/rust/tutorial, which the pages include by region.

// The samples keep the reader's private items, which nothing calls.
#![allow(dead_code)]

// The samples are the reader's app code, which names the shop's modules from its crate
// root.
use app::{admin, models, policies};

pub mod actions;
pub mod customers;
pub mod dashboard;
pub mod orders;
pub mod products;
pub mod roles;
pub mod set_up;
pub mod view_page;
