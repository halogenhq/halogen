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

A renderer reaches a panel as a Rust crate: the crate embeds the built frontend, names its files for the server and carries the templates that the generators write extensions from. Build the frontend first, by [Write a renderer](../../shared/write-a-renderer.md) and the [renderer contract](../../shared/renderer-contract.md). This page packages it as `svelte-halogen`, whose type is `Svelte`.

## Prepare the bundle

Build the frontend into the crate's `dist/` directory. It holds `app.js`, `app.css`, `fonts.css`, Vite's `manifest.json` and `version.json`, the shared runtime entries, one chunk per page and every file those import. Run `cargo package --list` and check that the whole directory is in the package. crates.io takes a crate of up to 10 MB.

Let the build write a [Brotli copy](../../shared/renderer-contract.md#compressed-copies) of each script and stylesheet, such as `app.js.br`. The panel sends the copy to a browser that accepts Brotli, and compresses any other file on each request. The copies are optional, and `halogen-react` ships them for files of 1 KiB or more.

Add [`ssr.js`](../../shared/renderer-contract.md#render-on-the-server) to the bundle to support `Panel::ssr`. A panel that calls it fails to boot with a renderer that has none.

`version.json` declares the schema version that the bundle renders, such as `{"schema": 1}`. The frontend's build writes it from the `VERSION` of the `@halogenhq/core` it runs, so the crate states no version of its own. The panel reads the file from the embedded bundle when it boots, and refuses a bundle built for another version:

```text
the panel at `/admin` can't boot:
- the renderer `svelte` (Svelte) was built for schema version 2, but this Halogen's is version 1: update it to a release built for version 1
```

A bundle whose file isn't `{"schema": N}` fails the same way, naming `version.json`, and a bundle without it lists the file among those it lacks.

## Declare the renderer

Implement `halogen::Renderer` for the type that applications select. The crate defines two constants beside it: `BUNDLE`, the `Embedded` files of `laravel::embed!("dist")`, and `TEMPLATES`, a slice of [template names and sources](#stubs).

::include[../../../rust/examples/shop/docs/extending/tests/samples/renderer_integration.rs#extending/renderer-integration/1]{meta='title="crate/src/lib.rs"'}

Each constant tells the server where the frontend keeps one of its parts.

| Constant | Purpose |
|---|---|
| `ID` | The renderer's plain name, the suffix of its vendor namespace |
| `PATH` | The Rust path that the generators write |
| `PACKAGE` | The frontend package that a theme installs |
| `STYLESHEET` | The stylesheet inside that package |
| `ASSETS`, `DIST` | The embedded files and the development directory |
| `SHARED_MODULES` | The import map's specifiers, each with its runtime entry |
| `EXTENSION` | The file extension of its pages and generated components |
| `PAGES` | The directory of its pages' sources, as the manifest keys them |
| `STUBS` | The generator templates, by the contract's names |

The panel serves the files under `/vendor/halogen-svelte/`, from the `ID` of `svelte`. With `APP_DEBUG` on, it reads them from `DIST` while that directory exists, so a frontend build shows without a Rust rebuild.

## Preload the first page

The root view finds `app.js` and each page in the manifest. For `Halogen/Resources/Index` it drops `Halogen/`, puts `PAGES` in front and the extension after, which gives the key `src/pages/Resources/Index.svelte`. Import every page lazily on its own, so that the manifest has a key for each, and import a page's layout in the page's module, so that the key lists it.

Before the script, the view writes `<link rel="modulepreload">` tags that carry the response's CSP nonce: the imports of `app.js` first, then the requested page's chunk and its imports. After the script come `<link rel="prefetch">` tags for what the panel's other pages import beyond those, which the browser fetches when it's idle. The [renderer contract](../../shared/renderer-contract.md#root-document) says which pages count. The application script and the shared entries load from their versioned URLs.

Halogen caches each renderer's manifest. In debug mode it reads the manifest again on every first page load.

## Supply shared entries

Give the manifest an entry for each of `@halogenhq/core`, `@halogenhq/core/registry`, `@inertiajs/core` and `@tiptap/core`. `SHARED_MODULES` adds the renderer's own two, `svelte` and `@inertiajs/svelte`.

An application's extensions keep those imports external, and the import map points them at the same files, so every component shares one runtime, one registry and one TipTap core. The [asset module contract](../../shared/element-contract.md#asset-module-contract) has the details.

## Supply generator templates [#stubs]

`TEMPLATES` holds six source templates, named `component.field`, `component.column`, `component.entry`, `page.custom`, `extensions.vite.config` and `theme.css`. Generated component files take the suffix of `EXTENSION`.

Write the templates against the frontend package's public imports and build options, and keep them in that package, where its tests fill and compile them. The crate carries a copy in its `stubs/` directory, which `include_str!` reads, and a test that compares the copy with the source, as `halogen-react` does with `packages/react/stubs`. The `extensions.vite.config` template builds an application's asset module into a directory of its own with the Vite manifest beside it, which the [asset module contract](../../shared/element-contract.md#vite-builds) describes. An application can [override any of them](generators.md).

## Register the renderer on a panel

An application adds the crate as a dependency, imports `svelte_halogen::Svelte` and selects it with `Panel::renderer::<Svelte>()`. Its asset modules for this renderer take the type's value, `Svelte`, as their target, and a plugin's take `RendererId("svelte")`. A panel has one renderer, and custom elements load beside it.

## Check both packages

Give the crate an integration test that calls `assert_renderer_conforms` with its type. The test reads the files the package embeds.

::include[../../../rust/examples/shop/docs/extending/tests/samples/renderer_integration.rs#extending/renderer-integration/2]{meta='title="crate/tests/conforms.rs"'}

The assertion runs the panel's own boot check of the renderer: the ID, the schema version in `version.json`, the required assets and the shared entries. Beyond the boot, it checks that the manifest lists every shared entry, that every built-in page has its manifest key and chunk, the stylesheet's place in its package and the six template names. A missing entry names its page:

```text
the renderer `svelte` doesn't conform:
- its manifest has no entry `src/pages/Resources/Index.svelte`, of the page `Halogen/Resources/Index`
```

The Rust test reads the package and nothing else. In the frontend's CI, run `@halogenhq/conformance` at the release that matches `@halogenhq/core` and the crate. It draws the schema corpus, custom elements and CSS hooks in a browser.

## See also

- Reference: [Asset modules](asset-modules.md)
- Explanation: [Declarations, the schema and the renderer](../concepts/schema-and-renderers.md)
- Testing: [Frontend conformance](../../shared/write-a-renderer.md#frontend-conformance)
- Testing: [Test server extensions](../testing/extensions.md)
