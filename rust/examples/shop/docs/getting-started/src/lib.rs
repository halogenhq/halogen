//! The samples of docs/getting-started, which the pages include by region.

// The samples keep the reader's private items, which nothing calls.
#![allow(dead_code)]

// The samples are the reader's app code, which names the shop's modules from its crate
// root.
use app::{admin, models, policies};

pub mod how_it_works;
pub mod index;
pub mod installation;
pub mod tutorial;
pub mod tutorial_actions;
pub mod tutorial_orders;
