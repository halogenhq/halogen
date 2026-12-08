pub mod admin;
mod app;
mod console;
pub mod http;
pub mod invitations;
pub mod jobs;
pub mod models;
pub mod policies;
pub mod routes;
#[path = "../database/seeders/mod.rs"]
pub mod seeders;
pub mod stores;
pub mod testing;

pub use app::{configure, create};

#[cfg(doctest)]
mod docs;
