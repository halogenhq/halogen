# Renderers

Paths start at `rust/halogen/src/` unless they name another directory.

Follow the host's `.renderer::<React>()` from `halogen::Renderer` to the `PanelRenderer` in `renderer.rs`. A panel serving pages needs a renderer with a valid ID, all required assets and the same schema version as the panel. Check a change to that contract against the implementation in `rust/halogen-react/src/lib.rs`.

| Constants               | What to verify                                                                                                                  |
| ----------------------- | ------------------------------------------------------------------------------------------------------------------------------- |
| `ID`, `PATH`            | The asset target is `react`, the namespace is `halogen-react` and the generated Rust path is `halogen_react::React`.            |
| `PACKAGE`, `STYLESHEET` | Installation selects `@halogenhq/react` and a generated theme imports `@halogenhq/react/app.css`.                               |
| `ASSETS`, `DIST`        | Embed `dist` with `laravel::embed!` and keep the directory available for debug reads.                                           |
| `SHARED_MODULES`        | Give each shared specifier a runtime entry. The import map must resolve it to the same instance for host modules and the panel. |
| `PAGES`, `EXTENSION`    | A page such as `Halogen/Resources/Index` resolves to `src/pages/Resources/Index.tsx` in the manifest.                           |
| `STUBS`                 | Each generator can look up its stub by name and read the embedded source.                                                       |
| `SCREEN`                | The document has an empty `<script type="application/json"></script>` for the panel's words. Without one, no `show-screen`.     |

Check for `app.js`, `app.css`, `fonts.css`, `manifest.json`, `version.json` and each shared entry in the browser bundle. Compare the `schema` in `version.json` with `schema::VERSION`. Server rendering also needs `Renderer::SSR`, which `halogen-react` has behind its `ssr` feature. Panels using one renderer share its bundle route.

For an unexpected request on first paint, trace `PanelRenderer::chunks`. Follow static imports from the app and the opening page for preloads. A host page and `Halogen/Error` add no page chunk. Prefetch other panel pages, skipping guest pages, consent and errors. Read the manifest afresh in debug builds so local bundle changes reach the browser.

Keep default features off on the renderer crate's dependency on `halogen`. Edit the bundle sources and stubs in `packages/react`. CI copies them into the crate. In `rust/halogen-react/tests/conforms.rs`, check the stub copies and `assert_renderer_conforms::<React>()`. That assertion covers boot, page entries, shared modules, stubs and the package stylesheet. For a package test without a real bundle, use `rust/halogen/tests/support/renderer/`.
