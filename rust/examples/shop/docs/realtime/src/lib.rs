//! The samples of docs/rust/realtime, which the pages include by region.

// The samples keep the reader's private items, which nothing calls.
#![allow(dead_code)]

// The samples are the reader's app code, which names the shop's modules from its crate
// root.
use app::{admin, models, policies};

pub mod collaborative_editing;
pub mod discussions;
pub mod index;
pub mod live_data;
pub mod presence;
pub mod set_up;
