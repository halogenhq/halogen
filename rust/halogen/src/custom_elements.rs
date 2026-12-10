//! Components written as the platform's custom elements, which every renderer hosts (D57): an asset
//! module of the target [`CustomElements`] registers each with `registerHalogenElement(name, tag,
//! load)` from `@halogenhq/core/registry`, and the panel loads it whatever renders its pages.
//!
//! ```ignore
//! panel
//!     .render_hook::<RedirectsNotice>(RenderHook::SidebarNavEnd, props)
//!     .asset_module(
//!         AssetModule::embedded::<CustomElements>("redirects", laravel::embed!("dist"), "redirects.js")
//!             .components(["RedirectsNotice"]),
//!     )
//! ```
//!
//! The component keeps its Rust type, a [`CustomField`](crate::custom::CustomField),
//! [`HookComponent`](crate::HookComponent) or another, with its typed `Props`: the module that
//! registers it decides whether a renderer's component or a custom element draws it, so a component
//! moves between the two without a change in Rust.

/// The target of an asset module whose components are custom elements, which the panel loads on
/// every renderer: `AssetModule::new::<CustomElements>(url)` or
/// `AssetModule::embedded::<CustomElements>(namespace, files, path)`.
#[derive(Debug, Clone, Copy)]
pub struct CustomElements;
