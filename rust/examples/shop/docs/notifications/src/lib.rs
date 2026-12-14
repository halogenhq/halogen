//! The samples of docs/rust/notifications, which the pages include by region.

// The samples keep the reader's private items, which nothing calls.
#![allow(dead_code)]

// The samples are the reader's app code, which names the shop's modules from its crate
// root.
use app::{admin, models, policies};

pub mod broadcast;
pub mod database;
pub mod reference;
pub mod toasts;
