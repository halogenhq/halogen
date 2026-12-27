//! The Vue renderer for Halogen, embedded as assets served by your Laravel Rust application.
//!
//! Select [`Vue`] with `Panel::renderer::<Vue>()`. The crate embeds the bundle built by
//! `@halogenhq/vue`, so serving the panel needs no Node process.
//!
//! # Example
//!
//! Register the renderer's installation and generator commands before configuring a panel:
//!
//! ```
//! use halogen::HalogenServiceProvider;
//! use halogen_vue::Vue;
//!
//! let provider = HalogenServiceProvider::<Vue>::new();
//! ```
//!
//! The [installation guide](https://halogenhq.dev/rust/docs/0.x/getting-started/installation)
//! shows where to register this provider and choose the panel's renderer.

#![warn(missing_docs, missing_debug_implementations)]

use halogen::Renderer;
use laravel::embed::Embedded;

/// Draws a panel's pages with Vue 3, Inertia's Vue adapter and shadcn-vue's components on UI SDK.
#[derive(Debug)]
pub struct Vue;

impl Renderer for Vue {
    const ID: &'static str = "vue";
    const PATH: &'static str = "halogen_vue::Vue";
    const PACKAGE: &'static str = "@halogenhq/vue";
    const STYLESHEET: &'static str = "@halogenhq/vue/app.css";
    const ASSETS: Embedded = laravel::embed!("dist");
    const DIST: &'static str = concat!(env!("CARGO_MANIFEST_DIR"), "/dist");
    #[cfg(feature = "ssr")]
    const SSR: Option<&'static [u8]> = Some(include_bytes!("../ssr/ssr.js"));
    const SCREEN: Option<&'static str> = Some(include_str!("../mcp/screen.html"));
    // UI SDK isn't among them: a host composes the primitives that `@halogenhq/vue` exports, which run on the
    // panel's one copy of UI SDK's core, as UI SDK requires, and keep the host on Halogen's API rather than a beta's.
    const SHARED_MODULES: &'static [(&'static str, &'static str)] = &[
        ("vue", "runtime/vue.js"),
        ("@inertiajs/vue3", "runtime/inertia-vue3.js"),
        ("@halogenhq/vue", "runtime/halogen-vue.js"),
    ];
    const EXTENSION: &'static str = "vue";
    const PAGES: &'static str = "src/pages";
    const STUBS: &'static [(&'static str, &'static str)] = &[
        ("component.field", include_str!("../stubs/component.field.vue.stub")),
        ("component.column", include_str!("../stubs/component.column.vue.stub")),
        ("component.entry", include_str!("../stubs/component.entry.vue.stub")),
        ("page.custom", include_str!("../stubs/page.custom.vue.stub")),
        (
            "extensions.vite.config",
            include_str!("../stubs/extensions.vite.config.stub"),
        ),
        ("theme.css", include_str!("../stubs/theme.css.stub")),
    ];
}
