//! The samples of docs/rust/extending, which the pages include by region.

// The samples keep the reader's private items, which nothing calls.
#![allow(dead_code)]

// The samples are the reader's app code, which names the shop's modules from its crate
// root.
use app::{admin, models, policies};

pub mod asset_modules;
pub mod custom_components;
pub mod custom_elements;
pub mod render_hooks;
pub mod themes;
