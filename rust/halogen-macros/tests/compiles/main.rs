//! The programs that the macros accept, built as one crate; `tests/ui` holds the ones that they reject.

// The cases declare types that only the compiler reads.
#![allow(dead_code)]

#[path = "../ui/support/mod.rs"]
mod support;

// The user of a resource that names none.
mod models {
    pub use super::support::User;
}

mod cluster;
mod generic_over_the_model;
mod generic_over_the_store;
mod generic_over_the_user;
mod imports_of_one_name;
mod nullable_position;
mod resource_kinds;
mod resources;
mod row;
mod scopes;
mod store_resource;
mod tenant_owned;
mod view_policy;
