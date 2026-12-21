//! Resource samples included by region in docs/resources.

// The samples keep the reader's private items, which nothing calls.
#![allow(dead_code)]

// The samples are the reader's app code, which names the shop's modules from its crate
// root.
use app::{models, policies};

mod admin {
    pub use app::admin::*;

    // Shop's own panel has no manager of a customer's orders.
    pub mod relation_managers;
}

pub mod authorization;
pub mod definition;
pub mod index;
pub mod pages;
pub mod scoping;
