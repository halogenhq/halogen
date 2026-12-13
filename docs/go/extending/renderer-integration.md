---
title: Package and register a renderer
description: Package a renderer's frontend in a Go package with its embedded assets and generator templates, register it on a panel, and check it with the server and frontend conformance suites.
type: how-to
related:
  - shared/renderer-contract
  - shared/write-a-renderer
  - extending/asset-modules
  - testing/extensions
prerequisites:
  - concepts/schema-and-renderers
---

Package a renderer's built frontend in a Go package and choose it on a Go panel. Build its browser half first, with Shared's [renderer guide](../../shared/write-a-renderer.md) and [renderer contract](../../shared/renderer-contract.md).

## Prepare the bundle

The package carries its prebuilt `dist` directory: `app.js`, `app.css`, `fonts.css` and Vite's `manifest.json`, with the shared runtime entries, each page's chunk and the chunks they import. Commit the files that the published module embeds as real files: the Go module's zip drops symbolic links.

The frontend's build and its page handling are Shared's. The package binds those files to Halogen's server, generators, import map and preloads.

## Declare the renderer

Implement the `halogen.Renderer` interface, and `laravel.Package`, which serves the bundle:

::include[../../../go/examples/shop/docs/extending/renderer-integration/svelte/svelte.go#extending/renderer-integration/1]{meta='title="svelte/svelte.go"'}

A real package embeds its built `dist` and its templates. The sample shows the interface's shape; embedding a bundle that boots a panel but holds no page doesn't make a conforming renderer.

| Method | Purpose |
|---|---|
| `ID` | The renderer's plain name, the suffix of its vendor namespace and its asset modules' target |
| `Package` | The frontend package that a theme installs |
| `Stylesheet` | The stylesheet inside that package |
| `Schema` | The schema version that the bundle draws |
| `Assets` | The embedded files |
| `SharedModules` | The import map's specifiers, each with its runtime entry |
| `Extension` | The file extension of its pages and generated components |
| `Pages` | The directory of its pages' sources, as the manifest keys them |
| `Stubs` | The generator templates, by the contract's names |

`Register` serves the bundle under `/vendor/halogen-{ID}/`, as Laravel for Go's package assets, which the application can override file by file in `public/vendor/halogen-{ID}/`.

## Preload the first page

The root view preloads the code of the page that a first load opens. It reads the manifest's `app.js` entry and the page's own entry, whose key is `Pages`, the page component's name without `Halogen/`, and `Extension`: `Halogen/Resources/Index` is `src/pages/Resources/Index.svelte` here. Before the bundle's script, it writes a `<link rel="modulepreload">` with the response's CSP nonce for each chunk that `app.js` imports, then for the page's own chunk and each chunk that it imports, so the browser fetches them beside the bundle. Entries, the script's and the shared modules', load at their versioned URLs and aren't preloaded. A build whose pages are lazy imports of their own source files, as Vite's code splitting makes them, has these entries with no configuration.

The panel reads the manifest once, when it starts, from the embedded files, so a rebuilt bundle takes a rebuilt binary.

## Supply shared entries

The bundle contains Halogen's core, registry and Inertia core entries, `halogen.HalogenModules`, and each of the renderer's own shared modules. Every shared file is an entry of the Vite manifest too. An application's asset modules import those specifiers as externals, so they share the renderer's runtime.

The shared [asset-module contract](../../shared/asset-module-contract.md) defines how modules load and register. Never bundle a second registry into an application's extensions.

## Supply generator templates [#stubs]

Provide `component.field`, `component.column`, `component.entry`, `page.custom`, `extensions.vite.config` and `theme.css`, the names of `halogen.StubNames`. Their names don't depend on the frontend's file extension, which `Extension` gives the generated components.

The templates target the renderer's public package entries and build options. [Customize the generators](generators.md) explains an application's overrides.

## Register the renderer on a panel

The application requires the renderer's module, lists its value among `laravel.Options.Packages` before its panels, once however many panels use it, and chooses it on each panel with `Panel.Renderer`. Its asset modules for that renderer name the same value, or its `halogen.RendererID`, as their target. Each panel has one renderer, and custom elements work under any of them. A panel without one fails its start:

```text
halogen: the admin panel has no renderer: set one with Renderer, and list the same renderer in the application's packages
```

## Check both packages

`halogentest.AssertRendererConforms(t, svelte.New())` checks the package's ID, its schema version, the required files, the manifest's entries, the shared entries, an entry for every built-in page under `Pages` with its chunk in the bundle, the stylesheet's package path and the six templates. Run it in the package's tests against the files it embeds. A page that the manifest lacks fails it by name. The sample's bundle holds no page, so its failure lists each, starting with:

```text
the renderer svelte doesn't conform:
- its manifest has no entry src/pages/Auth/Login.svelte, of the page Halogen/Auth/Login
- its manifest has no entry src/pages/Auth/RequestPasswordReset.svelte, of the page Halogen/Auth/RequestPasswordReset
```

The server's check renders no page. The browser half passes `@halogenhq/conformance`, which npm publishes with `@halogenhq/core` at the same version: its frozen corpus of every schema version the renderer reads, its custom-element cases and its CSS hooks, as [frontend conformance](../../shared/frontend-conformance.md) describes. Run it in the renderer's CI at the version of the Halogen release the module requires.

## See also

- Reference: [Asset modules](asset-modules.md)
- Explanation: [Declarations, the schema and the renderer](../concepts/schema-and-renderers.md)
- Testing: [Frontend conformance](../../shared/frontend-conformance.md)
