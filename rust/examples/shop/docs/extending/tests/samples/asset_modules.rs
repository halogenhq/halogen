//! The samples of docs/customization/custom-components.md: a renderer's crate over
//! the bundle in `tests/fixtures/solid/dist`, with a template of each contract name.

mod solid_halogen {
    //#region extending/asset-modules/renderer-integration-1
    use halogen::Renderer;
    use laravel::embed::Embedded;

    const BUNDLE: Embedded = laravel::embed!("tests/fixtures/solid/dist");

    const TEMPLATES: &[(&str, &str)] = &[
        ("component.field", ""),
        ("component.column", ""),
        ("component.entry", ""),
        ("page.custom", ""),
        ("extensions.vite.config", ""),
        ("theme.css", ""),
    ];

    /// Draws a panel's pages with Solid and its Inertia adapter.
    pub struct Solid;

    impl Renderer for Solid {
        const ID: &'static str = "solid";
        const PATH: &'static str = "solid_halogen::Solid";
        const PACKAGE: &'static str = "solid-halogen";
        const STYLESHEET: &'static str = "solid-halogen/app.css";
        const ASSETS: Embedded = BUNDLE;
        const DIST: &'static str = concat!(env!("CARGO_MANIFEST_DIR"), "/dist");
        const SHARED_MODULES: &'static [(&'static str, &'static str)] = &[
            ("solid-js", "runtime/solid.js"),
            ("inertia-adapter-solid", "runtime/inertia-solid.js"),
        ];
        const EXTENSION: &'static str = "tsx";
        const PAGES: &'static str = "src/pages";
        const STUBS: &'static [(&'static str, &'static str)] = TEMPLATES;
    }
    //#endregion extending/asset-modules/renderer-integration-1
}

mod conforms {
    use super::solid_halogen;

    //#region extending/asset-modules/renderer-integration-2
    #[test]
    fn the_solid_renderer_conforms() {
        halogen::testing::assert_renderer_conforms::<solid_halogen::Solid>();
    }
    //#endregion extending/asset-modules/renderer-integration-2
}
