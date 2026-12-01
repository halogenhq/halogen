//! Halogen: a type-safe admin panel framework for Laravel for Rust.

mod http;
mod panel;
mod resource;
mod routes;

pub use panel::{Panel, any_user};
pub use resource::{BoxAbility, BoxFuture, BoxRecordAbility, Resource, TableQuery};
