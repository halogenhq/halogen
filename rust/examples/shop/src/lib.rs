pub mod admin;
mod app;
pub mod billing;
// The samples keep the reader's private items, which nothing in Shop calls.
#[allow(dead_code)]
pub mod docs;
pub mod events;
pub mod http;
pub mod models;
pub mod policies;
#[path = "../database/seeders/mod.rs"]
pub mod seeders;
pub mod stores;
pub mod testing;
pub mod warehouse;

pub use app::{configure, configure_with, create};

#[doc = include_str!("../../../../README.md")]
#[cfg(doctest)]
pub struct RepositoryReadme;

#[doc = include_str!("../../../halogen/README.md")]
#[cfg(doctest)]
pub struct CrateReadme;
