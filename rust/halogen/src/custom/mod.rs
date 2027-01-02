//! Components and pages that the host's own code renders: the contract between the Rust side,
//! which types their props, and the host's asset module, which registers their components (D15).
//!
//! The host adds the module with [`Panel::asset_module`](crate::Panel::asset_module). Inside it,
//! `registerHalogenComponent('MapPicker', () => import('./map-picker'))` registers the loader of the
//! renderer's component of a [`CustomField`], [`CustomColumn`], [`CustomEntry`], [`CustomFilter`]
//! or [`CustomLayout`] by its `COMPONENT`, `registerHalogenPage('Reports', () => import('./reports'))` the page of a
//! [`CustomPage`], and `registerHalogenElement('MapPicker', 'forge-map-picker', () =>
//! import('./map-picker.js'))` a custom element in place of either, which every renderer hosts
//! ([`CustomElements`](crate::CustomElements)). Each one's `Props` are described by a
//! `<name>.schema.json` beside its component, and a field's, column's or entry's `Value` under the
//! schema's `$defs`, which the renderer's TypeScript is generated from.

mod components;
mod handler;
mod page;
mod params;
#[cfg(test)]
mod tests;

pub(crate) use self::components::HostProps;
pub use self::components::{
    CustomColumn, CustomEntry, CustomField, CustomFilter, CustomLayout, HostColumn, HostEntry, HostField,
};
pub(crate) use self::handler::handle;
pub use self::handler::{PageHandler, PageHandlers};
pub(crate) use self::page::RegisteredPage;
pub use self::page::{CustomPage, PageQuery, show};
pub use self::params::param;
pub(crate) use self::params::{
    KeepParams, address, address_problems, fixed_path, has_params, is_segment, params_in, slug_problems, switch_path,
};
/// A boxed future of a `laravel::Result<T>`, as `futures::future::BoxFuture<'a, laravel::Result<T>>`
/// is, which a hook returns where its trait boxes it.
pub use crate::resource::BoxFuture;
