//! Halogen: a type-safe admin panel framework for Laravel for Rust.

pub mod form;
mod http;
mod model_column;
mod panel;
mod resource;
mod routes;
pub mod table;

pub use halogen_schema as schema;
pub use model_column::{Boolean, DateTime, ModelColumn, Searchable, Ternary, Text};
pub use panel::{Panel, any_user};
pub use resource::{BoxAbility, BoxFuture, BoxRecordAbility, Resource, TableQuery};
