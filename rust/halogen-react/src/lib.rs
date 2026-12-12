//! The React renderer of [Halogen](https://crates.io/crates/halogen): the bundle that
//! `@halogenhq/react` builds, embedded in the crate, which a panel chooses with
//! `.renderer::<halogen_react::React>()`.

#![warn(missing_docs, missing_debug_implementations)]

use halogen::Renderer;
use laravel::embed::Embedded;

/// Draws a panel's pages with React 19, Inertia's React adapter and shadcn's components on UI SDK.
#[derive(Debug)]
pub struct React;

impl Renderer for React {
    const ID: &'static str = "react";
    const PATH: &'static str = "halogen_react::React";
    const PACKAGE: &'static str = "@halogenhq/react";
    const STYLESHEET: &'static str = "@halogenhq/react/app.css";
    const SCHEMA: u32 = halogen::schema::VERSION;
    const ASSETS: Embedded = laravel::embed!("dist");
    const DIST: &'static str = concat!(env!("CARGO_MANIFEST_DIR"), "/dist");
    // UI SDK isn't among them: a host composes the primitives that `@halogenhq/react` exports, which run on the
    // panel's one copy of UI SDK's core, as UI SDK requires, and keep the host on Halogen's API rather than a beta's.
    const SHARED_MODULES: &'static [(&'static str, &'static str)] = &[
        ("react", "runtime/react.js"),
        ("react/jsx-runtime", "runtime/react-jsx-runtime.js"),
        ("react-dom", "runtime/react-dom.js"),
        ("@inertiajs/react", "runtime/inertia-react.js"),
        ("@halogenhq/react", "runtime/halogen-react.js"),
        ("@tiptap/core", "runtime/tiptap-core.js"),
    ];
    const EXTENSION: &'static str = "tsx";
    const PAGES: &'static str = "src/pages";
    const STUBS: &'static [(&'static str, &'static str)] = &[
        ("component.field", include_str!("../stubs/component.field.tsx.stub")),
        ("component.column", include_str!("../stubs/component.column.tsx.stub")),
        ("component.entry", include_str!("../stubs/component.entry.tsx.stub")),
        ("page.custom", include_str!("../stubs/page.custom.tsx.stub")),
        (
            "extensions.vite.config",
            include_str!("../stubs/extensions.vite.config.stub"),
        ),
        ("theme.css", include_str!("../stubs/theme.css.stub")),
    ];
}
