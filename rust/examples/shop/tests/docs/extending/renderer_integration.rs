//! The samples of docs/rust/extending/renderer-integration.md: a renderer's crate over
//! the bundle in `tests/fixtures/svelte/dist`, with a template of each contract name.

mod svelte_halogen {
    const BUNDLE: laravel::embed::Embedded =
        laravel::embed!("tests/fixtures/svelte/dist");
    const TEMPLATES: &[(&str, &str)] = &[
        ("component.field", ""),
        ("component.column", ""),
        ("component.entry", ""),
        ("page.custom", ""),
        ("extensions.vite.config", ""),
        ("theme.css", ""),
    ];

    //#region extending/renderer-integration/1
    use halogen::Renderer;
    use laravel::embed::Embedded;

    /// Draws a panel's pages with Svelte and Inertia's Svelte adapter.
    pub struct Svelte;

    impl Renderer for Svelte {
        const ID: &'static str = "svelte";
        const PATH: &'static str = "svelte_halogen::Svelte";
        const PACKAGE: &'static str = "svelte-halogen";
        const STYLESHEET: &'static str = "svelte-halogen/app.css";
        const SCHEMA: u32 = halogen::schema::VERSION;
        const ASSETS: Embedded = BUNDLE;
        const DIST: &'static str = concat!(env!("CARGO_MANIFEST_DIR"), "/dist");
        const SHARED_MODULES: &'static [(&'static str, &'static str)] = &[
            ("svelte", "runtime/svelte.js"),
            ("@inertiajs/svelte", "runtime/inertia-svelte.js"),
        ];
        const EXTENSION: &'static str = "svelte";
        const PAGES: &'static str = "src/pages";
        const STUBS: &'static [(&'static str, &'static str)] = TEMPLATES;
    }
    //#endregion extending/renderer-integration/1
}

mod conforms {
    use super::svelte_halogen;

    //#region extending/renderer-integration/2
    #[test]
    fn the_svelte_renderer_conforms() {
        halogen::testing::assert_renderer_conforms::<svelte_halogen::Svelte>();
    }
    //#endregion extending/renderer-integration/2
}
