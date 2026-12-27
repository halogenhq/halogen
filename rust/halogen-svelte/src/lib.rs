//! The Svelte renderer for Halogen, embedded as assets served by your Laravel Rust application.
//!
//! Select [`Svelte`] with `Panel::renderer::<Svelte>()`. The crate embeds the bundle built by
//! `@halogenhq/svelte`, so serving the panel needs no Node process.
//!
//! # Example
//!
//! Register the renderer's installation and generator commands before configuring a panel:
//!
//! ```
//! use halogen::HalogenServiceProvider;
//! use halogen_svelte::Svelte;
//!
//! let provider = HalogenServiceProvider::<Svelte>::new();
//! ```
//!
//! The [installation guide](https://halogenhq.dev/rust/docs/0.x/getting-started/installation)
//! shows where to register this provider and choose the panel's renderer.

#![warn(missing_docs, missing_debug_implementations)]

use halogen::Renderer;
use laravel::embed::Embedded;

/// Draws a panel's pages with Svelte 5, Inertia's Svelte adapter and shadcn-svelte's components on UI SDK.
#[derive(Debug)]
pub struct Svelte;

impl Renderer for Svelte {
    const ID: &'static str = "svelte";
    const PATH: &'static str = "halogen_svelte::Svelte";
    const PACKAGE: &'static str = "@halogenhq/svelte";
    const STYLESHEET: &'static str = "@halogenhq/svelte/app.css";
    const ASSETS: Embedded = laravel::embed!("dist");
    const DIST: &'static str = concat!(env!("CARGO_MANIFEST_DIR"), "/dist");
    #[cfg(feature = "ssr")]
    const SSR: Option<&'static [u8]> = Some(include_bytes!("../ssr/ssr.js"));
    const SCREEN: Option<&'static str> = Some(include_str!("../mcp/screen.html"));
    // Svelte's compiler imports the modules of its runtime, so a host's components share each with the panel.
    // UI SDK isn't among them: a host composes the primitives that `@halogenhq/svelte` exports, which run on the
    // panel's one copy of UI SDK's core, as UI SDK requires, and keep the host on Halogen's API rather than a beta's.
    const SHARED_MODULES: &'static [(&'static str, &'static str)] = &[
        ("svelte", "runtime/svelte.js"),
        ("svelte/animate", "runtime/svelte-animate.js"),
        ("svelte/attachments", "runtime/svelte-attachments.js"),
        ("svelte/easing", "runtime/svelte-easing.js"),
        ("svelte/events", "runtime/svelte-events.js"),
        ("svelte/internal/client", "runtime/svelte-internal-client.js"),
        (
            "svelte/internal/disclose-version",
            "runtime/svelte-internal-disclose-version.js",
        ),
        ("svelte/internal/flags/async", "runtime/svelte-internal-flags-async.js"),
        (
            "svelte/internal/flags/custom-renderer",
            "runtime/svelte-internal-flags-custom-renderer.js",
        ),
        (
            "svelte/internal/flags/legacy",
            "runtime/svelte-internal-flags-legacy.js",
        ),
        (
            "svelte/internal/flags/tracing",
            "runtime/svelte-internal-flags-tracing.js",
        ),
        (
            "svelte/internal/init-operations",
            "runtime/svelte-internal-init-operations.js",
        ),
        ("svelte/legacy", "runtime/svelte-legacy.js"),
        ("svelte/motion", "runtime/svelte-motion.js"),
        ("svelte/reactivity", "runtime/svelte-reactivity.js"),
        ("svelte/reactivity/window", "runtime/svelte-reactivity-window.js"),
        ("svelte/store", "runtime/svelte-store.js"),
        ("svelte/transition", "runtime/svelte-transition.js"),
        ("@inertiajs/svelte", "runtime/inertia-svelte.js"),
        ("@halogenhq/svelte", "runtime/halogen-svelte.js"),
    ];
    const EXTENSION: &'static str = "svelte";
    const PAGES: &'static str = "src/pages";
    const STUBS: &'static [(&'static str, &'static str)] = &[
        ("component.field", include_str!("../stubs/component.field.svelte.stub")),
        (
            "component.column",
            include_str!("../stubs/component.column.svelte.stub"),
        ),
        ("component.entry", include_str!("../stubs/component.entry.svelte.stub")),
        ("page.custom", include_str!("../stubs/page.custom.svelte.stub")),
        (
            "extensions.vite.config",
            include_str!("../stubs/extensions.vite.config.stub"),
        ),
        ("theme.css", include_str!("../stubs/theme.css.stub")),
    ];
}
