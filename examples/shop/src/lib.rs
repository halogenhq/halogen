pub mod admin;
mod app;
pub mod http;
pub mod models;
pub mod policies;
#[path = "../database/seeders/mod.rs"]
pub mod seeders;
pub mod testing;

pub use app::{configure, create};

#[cfg(doctest)]
mod docs;
