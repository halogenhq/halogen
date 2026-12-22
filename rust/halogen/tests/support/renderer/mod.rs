//! A renderer over a static bundle, a fixture of the renderer contract that proves the panel assumes
//! nothing of a framework: empty modules for each file of the contract and each shared entry, a
//! stylesheet and a manifest, and a stub of each contract name. It is never offered to hosts.
//!
//! Its parent module brings `Embedded` and `Renderer` into scope, as `halogen`'s own tests
//! and its integration tests name them differently.

use super::{Embedded, Renderer};

pub struct Fixture;

impl Renderer for Fixture {
    const ID: &'static str = "fixture";
    const PATH: &'static str = "support::renderer::Fixture";
    const PACKAGE: &'static str = "@halogenhq/fixture";
    const STYLESHEET: &'static str = "@halogenhq/fixture/app.css";
    const ASSETS: Embedded = laravel::embed!("tests/support/renderer/dist");
    const DIST: &'static str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/support/renderer/dist");
    const SSR: Option<&'static [u8]> = Some(include_bytes!("ssr.js"));
    const SHARED_MODULES: &'static [(&'static str, &'static str)] = &[("@halogenhq/fixture", "runtime/fixture.js")];
    const EXTENSION: &'static str = "js";
    const PAGES: &'static str = "src/pages";
    const STUBS: &'static [(&'static str, &'static str)] = &[
        ("component.field", include_str!("stubs/component.field.js.stub")),
        ("component.column", include_str!("stubs/component.column.js.stub")),
        ("component.entry", include_str!("stubs/component.entry.js.stub")),
        ("page.custom", include_str!("stubs/page.custom.js.stub")),
        (
            "extensions.vite.config",
            include_str!("stubs/extensions.vite.config.stub"),
        ),
        ("theme.css", include_str!("stubs/theme.css.stub")),
    ];
}
