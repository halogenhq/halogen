//! The samples of docs/rust/actions, which the pages include by region.

// The samples keep the reader's private items, which nothing calls.
#![allow(dead_code)]

// The samples are the reader's app code, which names the shop's modules from its crate
// root.
use app::{admin, models};

pub mod built_in_actions;
pub mod bulk_actions;
pub mod confirmation;
pub mod key_bindings;
pub mod modals;
pub mod optimistic;
pub mod placing_actions;
pub mod queued_actions;
pub mod rate_limits;
pub mod reference;
pub mod results;
pub mod undo;
pub mod url_actions;
pub mod write_an_action;
