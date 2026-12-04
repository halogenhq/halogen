pub mod admin;
mod app;
mod config;
mod console;
pub mod http;
pub mod jobs;
pub mod listeners;
pub mod models;
pub mod policies;
pub mod routes;
#[path = "../database/seeders/mod.rs"]
pub mod seeders;
pub mod testing;

pub use app::{configure, create};

#[cfg(doctest)]
mod docs;
