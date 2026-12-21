//! The samples of docs/rust/resources' index, definition, list, create, edit and view
//! pages, authorization and scoping, which the pages include by region.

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
pub mod create_a_resource;
pub mod create_page;
pub mod definition;
pub mod edit_page;
pub mod index;
pub mod list_page;
pub mod scoping;
pub mod view_page;
