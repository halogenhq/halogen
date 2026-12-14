---
title: Package and register a renderer
description: Package a renderer's frontend in a crate with its embedded assets and generator templates, register it on a panel, and check it with the server and frontend conformance suites.
type: how-to
related:
  - shared/renderer-contract
  - shared/write-a-renderer
  - extending/asset-modules
  - testing/extensions
prerequisites:
  - concepts/schema-and-renderers
---

Package a renderer as a Rust crate so a panel can serve its pages and generate matching extensions. Start with a working frontend that follows [Write a renderer](../../shared/write-a-renderer.md) and the [renderer contract](../../shared/renderer-contract.md).

## Prepare the bundle

Put the built frontend in the crate's `dist/` directory. Include `app.js`, `app.css`, `fonts.css` and Vite's `manifest.json`. Copy the shared runtime entries, each page chunk and all their imports. Check that the Cargo package contains the complete directory.

## Declare the renderer

Implement `halogen::Renderer` for the type your application will select. This example uses `Svelte`. Define `BUNDLE` as an `Embedded` constant with `laravel::embed!("dist")` and `TEMPLATES` as a slice of [template name and source pairs](#stubs) in the crate.

::include[../../../rust/examples/shop/tests/docs/extending/renderer_integration.rs#extending/renderer-integration/1]{meta='title="crate/src/lib.rs"'}

The implementation connects the frontend's filenames to the server.

| Constant | Purpose |
|---|---|
| `ID` | The renderer's plain name, the suffix of its vendor namespace |
| `PATH` | The Rust path that the generators write |
| `PACKAGE` | The frontend package that a theme installs |
| `STYLESHEET` | The stylesheet inside that package |
| `SCHEMA` | The schema version that the crate draws |
| `ASSETS`, `DIST` | The embedded files and the development directory |
| `SHARED_MODULES` | The import map's specifiers, each with its runtime entry |
| `EXTENSION` | The file extension of its pages and generated components |
| `PAGES` | The directory of its pages' sources, as the manifest keys them |
| `STUBS` | The generator templates, by the contract's names |

With `ID` set to `svelte` the files appear under `/vendor/halogen-svelte/`. With `APP_DEBUG` enabled, the panel reads `DIST` while the directory exists. A frontend build can refresh those files without a Rust rebuild.

## Preload the first page

The root view looks up `app.js` and the requested page in the manifest. For `Halogen/Resources/Index` it strips `Halogen/`, prepends `PAGES` and appends the extension. The resulting key is `src/pages/Resources/Index.svelte`. Give every page its own lazy import so the manifest contains that key.

Before the script, the view emits `<link rel="modulepreload">` tags with the response's CSP nonce. It preloads imports of `app.js`, then the page chunk and its imports. The application script and shared entries load through their versioned URLs.

Halogen caches the manifest per renderer. Debug mode reads it on every initial page load.

## Supply shared entries

Build manifest entries for `@halogenhq/core`, `@halogenhq/core/registry` and `@inertiajs/core`. Add the two entries in `SHARED_MODULES` for `svelte` and `@inertiajs/svelte`.

Application extensions leave those imports external. The import map then directs every component to the same runtime and registry. See the [asset module contract](../../shared/asset-module-contract.md).

## Supply generator templates [#stubs]

Supply six source templates in `TEMPLATES`. Name them `component.field`, `component.column`, `component.entry`, `page.custom`, `extensions.vite.config` and `theme.css`. `EXTENSION` determines the suffix of generated component files.

Use the frontend package's public imports and build options. Applications can [override the generator templates](generators.md).

## Register the renderer on a panel

Add the crate as a dependency. Import `svelte_halogen::Svelte` and select `Panel::renderer::<Svelte>()`. Use the same type for renderer-specific asset modules. Each panel selects one renderer and can also load custom elements.

## Check both packages

Give the crate an integration test that calls `assert_renderer_conforms` on the type it declares, so that the test reads the files that the package embeds:

::include[../../../rust/examples/shop/tests/docs/extending/renderer_integration.rs#extending/renderer-integration/2]{meta='title="crate/tests/conforms.rs"'}

It checks the ID, schema version, stylesheet package path and six template names. It also checks the required assets, shared entries and each built-in page's manifest key and chunk. A missing entry identifies the page:

```text
the renderer `svelte` doesn't conform:
- its manifest has no entry `src/pages/Resources/Index.svelte`, of the page `Halogen/Resources/Index`
```

Run `@halogenhq/conformance` in the frontend's CI at the release matching `@halogenhq/core` and the crate. It exercises the schema corpus, custom elements and CSS hooks in the browser. The Rust test only inspects the package.

## See also

- Reference: [Asset modules](asset-modules.md)
- Explanation: [Declarations, the schema and the renderer](../concepts/schema-and-renderers.md)
- Testing: [Frontend conformance](../../shared/frontend-conformance.md)
- Testing: [Test server extensions](../testing/extensions.md)
