//! The samples of docs/actions, which the pages include by region.

// The samples keep the reader's private items, which nothing calls.
#![allow(dead_code)]

// The samples are the reader's app code, which names the shop's modules from its crate
// root.
use app::{admin, models};

pub mod bulk_actions;
pub mod index;
pub mod modals;
pub mod placing_actions;
pub mod queued_actions;
pub mod reference;
pub mod results;
