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

The package carries its prebuilt `dist` directory: `app.js`, `app.css`, `fonts.css`, Vite's `manifest.json` and `version.json`, with the shared runtime entries, each page's chunk and the chunks they import. Commit the files that the published module embeds as real files: the Go module's zip drops symbolic links.

The build can write a [Brotli copy](../../shared/renderer-contract.md#compressed-copies) of each script and stylesheet beside it, such as `app.js.br`, for a route that sends the copies. `halogenhq.dev/halogen/react` ships them for files of 1 KiB or more.

A bundle with an [`ssr.js`](../../shared/renderer-contract.md#render-on-the-server) supports `Panel.SSR`. Without one, `laravel.New` refuses a panel that calls it.

`version.json` declares the schema version that the bundle renders, such as `{"schema": 1}`. The frontend's build writes it from the `VERSION` of the `@halogenhq/core` it runs, so the package states no version of its own. The panel reads the file from the embedded bundle when it starts, and refuses a bundle built for another version:

```text
halogen: the admin panel: the renderer svelte was built for schema version 2, but this Halogen's is version 1: update it to a release built for version 1
```

A bundle whose file isn't `{"schema": N}` fails the same way, naming `version.json`, and a bundle without it lists the file among those it lacks.

The frontend's build and its page handling are Shared's. The package binds those files to Halogen's server, generators, import map and links to the pages' code.

## Declare the renderer

Implement the `halogen.Renderer` interface. `Bundle` returns a `halogen.RendererBundle`, and `Register`, the method of every `laravel.Package`, serves it:

::include[../../../go/examples/shop/docs/extending/renderer-integration/svelte/svelte.go#extending/renderer-integration/1]{meta='title="svelte/svelte.go"'}

A real package embeds its built `dist` and its templates. The sample shows the bundle's shape. A bundle that boots a panel but holds no page isn't a conforming renderer.

| Field | Purpose |
|---|---|
| `ID` | The renderer's plain name, the suffix of its vendor namespace |
| `Package` | The frontend package that a theme installs |
| `Stylesheet` | The stylesheet inside that package |
| `Assets` | The embedded files |
| `SharedModules` | The import map's specifiers, each with its runtime entry |
| `Extension` | The file extension of its pages and generated components |
| `Pages` | The directory of its pages' sources, as the manifest keys them |
| `Stubs` | The generator templates, by the contract's names |

The renderer's value also has an `ID` method that returns the bundle's ID. That makes it a `halogen.ModuleTarget`, so an application's asset module for the renderer names its value, as `halogen.NewAssetModule(svelte.New(), url)`. `Register` serves the bundle under `/vendor/halogen-{ID}/`, as Laravel Go's package assets, which the application can override file by file in `public/vendor/halogen-{ID}/`. That route sends each file as the bundle holds it. `halogenhq.dev/halogen/react` registers a route of its own on `app.Bare` for the same URLs, which sends the Brotli copies, compresses the other files with gzip and caches the hashed chunks for a year.

`Panel.Renderer` reads the bundle once. `RendererBundle.Check` returns what keeps it from serving a panel, joined: an ID that isn't a plain name, the schema version, a missing file of the contract or shared entry, and a manifest with no entry of `app.js`. The panel's start runs it, and so does the test kit.

## Preload the first page

The root view links the code of the panel's pages. It reads the manifest's `app.js` entry and each page's own entry, whose key is `Pages`, the page component's name without `Halogen/`, and `Extension`: `Halogen/Resources/Index` is `src/pages/Resources/Index.svelte` here. A build whose pages are lazy imports of their own source files, as Vite's code splitting makes them, has these entries with no configuration. Import a page's layout in the page's module, so that the entry lists it.

Before the bundle's script, the view writes a `<link rel="modulepreload">` with the response's CSP nonce for each chunk that `app.js` imports, then for the requested page's own chunk and each chunk that it imports, so the browser fetches them beside the bundle. After the script, a `<link rel="prefetch">` names each chunk that the panel's other pages import beyond those, which the browser fetches when it's idle. The [renderer contract](../../shared/renderer-contract.md#root-document) says which pages count. Entries, the script's and the shared modules', load at their versioned URLs and have no link of either kind.

The panel reads the manifest once, when it starts, from the embedded files, so a rebuilt bundle takes a rebuilt binary.

## Supply shared entries

The bundle contains an entry for each of `@halogenhq/core`, `@halogenhq/core/registry`, `@inertiajs/core` and `@tiptap/core`, at the paths that the documentation of `RendererBundle.SharedModules` gives, and for each of the renderer's own shared modules. Every shared file is an entry of the Vite manifest too. An application's asset modules import those specifiers as externals, so they share the renderer's runtime.

The shared [asset-module contract](../../shared/element-contract.md#asset-module-contract) defines how modules load and register. Never bundle a second registry into an application's extensions.

## Supply generator templates [#stubs]

Provide `component.field`, `component.column`, `component.entry`, `page.custom`, `extensions.vite.config` and `theme.css` in `Stubs`. Their names don't depend on the frontend's file extension, which `Extension` gives the generated components.

The templates target the renderer's public package entries and build options. Keep them in the frontend package, where its tests fill and compile them, and embed a copy in the Go package with a test that compares the copy with the source, as `halogenhq.dev/halogen/react` does with `packages/react/stubs`. The `extensions.vite.config` template builds an application's asset module into a directory of its own with the Vite manifest beside it, which the [asset module contract](../../shared/element-contract.md#vite-builds) describes. [Customize the generators](generators.md) explains an application's overrides.

## Register the renderer on a panel

The application requires the renderer's module and chooses its value on each panel with `Panel.Renderer`. The panel registers the renderer, once however many panels use it. The application's asset modules for that renderer name the same value, or its `halogen.RendererID`, as their target. Each panel has one renderer, and custom elements work under any of them. A panel without one fails its start:

```text
halogen: the admin panel has no renderer: set one with Renderer
```

## Check both packages

`halogentest.AssertRendererConforms(t, svelte.New())` runs the bundle's `Check`, the panel's own check. Then it checks what the boot doesn't: every shared entry in the manifest, an entry for every built-in page under `Pages` with its chunk in the bundle, the stylesheet's package path, the six templates, and that the value's `ID` is the bundle's. Run it in the package's tests against the files it embeds, as [Check a renderer](../testing/extensions.md#check-a-renderer) shows. A page that the manifest lacks fails it by name. The sample's bundle holds no page, so its failure lists each, starting with:

```text
the renderer svelte doesn't conform:
- its manifest has no entry src/pages/Auth/Login.svelte, of the page Halogen/Auth/Login
- its manifest has no entry src/pages/Auth/RequestPasswordReset.svelte, of the page Halogen/Auth/RequestPasswordReset
```

The server's check renders no page. The browser half passes `@halogenhq/conformance`, which npm publishes with `@halogenhq/core` at the same version: its frozen corpus of every schema version the renderer reads, its custom-element cases and its CSS hooks, as [frontend conformance](../../shared/write-a-renderer.md#frontend-conformance) describes. Run it in the renderer's CI at the version of the Halogen release the module requires.

## See also

- Reference: [Asset modules](asset-modules.md)
- Explanation: [Declarations, the schema and the renderer](../concepts/schema-and-renderers.md)
- Testing: [Frontend conformance](../../shared/write-a-renderer.md#frontend-conformance)
- Testing: [Test server extensions and stores](../testing/extensions.md)
