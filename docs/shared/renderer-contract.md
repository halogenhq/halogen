---
title: "Renderer requirements"
description: Required renderer assets, the schema version file, shared runtime entries, page resolution, component hosting and conformance guarantees.
type: reference
related:
  - shared/pages
  - shared/element-contract
  - shared/asset-module-contract
  - shared/frontend-conformance
---

A renderer supplies the assets and runtime entries for a panel. It resolves the page name, draws the schema and loads components registered by the application. Its frontend and server packages share the following contract.

## Bundle files

The server serves a renderer under `/vendor/halogen-{id}/`. The build uses that base and supplies these files:

| File | Purpose |
|---|---|
| `app.js` | Starts the Inertia application |
| `app.css` | Default panel stylesheet |
| `fonts.css` | Fonts linked beside the panel stylesheet or its replacement theme |
| `manifest.json` | Vite manifest with the shared runtime modules marked as entries and each built-in page's module as an entry |
| `version.json` | The schema version that the bundle renders, such as `{"schema": 1}` |
| `runtime/halogen-core.js` | Shared core runtime |
| `runtime/halogen-core-registry.js` | Shared application registry |
| `runtime/inertia-core.js` | Shared Inertia router and HTTP client |
| `runtime/tiptap-core.js` | Shared TipTap core, on which a rich editor's extensions run |

A renderer that also [renders on the server](#render-on-the-server) has `ssr.js` beside them.

The renderer also supplies entries for its framework's runtime. Chunks and fonts ship alongside the fixed entries. Content-versioned vendor URLs support immutable caching. The main script, main stylesheet and fonts stylesheet contribute to Inertia's asset version.

The [edition renderer guide](../rust/extending/renderer-integration.md) covers the server declaration, embedded assets and packaging checks. Those checks compare the schema version, required files, manifest entries, page entries and generator templates.

### Compressed copies

Any file of the bundle may have a copy that the build compressed with Brotli beside it, named after the file with `.br` added: `app.js.br` beside `app.js`. The copies are optional, and the manifest doesn't list them. A route that knows them sends the copy to a browser that accepts Brotli, at the file's own URL:

| Request | Response |
|---|---|
| `Accept-Encoding` includes `br` above weight zero | The copy, with `Content-Encoding: br` and the file's own `Content-Type` |
| Any other `Accept-Encoding`, or a file without a copy | The file, compressed as it's sent to a client that accepts gzip |
| No `Accept-Encoding` | The file as it is |

Each response carries `Vary: Accept-Encoding` and a weak `ETag` of the file's content, the same in every encoding, so a conditional request is answered with a 304 whatever the browser accepts.

The React renderer's build writes a copy of each script and stylesheet of 1 KiB or more with `vite-plugin-compression2`.

## Schema version

`version.json` holds one object with one integer, the `VERSION` of the `@halogenhq/core` that built the bundle:

```json
{"schema": 1}
```

The build writes the file, so the number can't drift from the core that the bundle runs. The React renderer's Vite config emits it from core's `VERSION` with a plugin's `emitFile`:

```ts
import { VERSION } from '../core/src/version';

function schemaVersion(): Plugin {
    return {
        name: 'halogen:schema-version',
        generateBundle() {
            this.emitFile({
                type: 'asset',
                fileName: 'version.json',
                source: `${JSON.stringify({ schema: VERSION })}\n`,
            });
        },
    };
}
```

The server reads the file from the embedded bundle when the panel boots. A bundle without it, with a file that isn't `{"schema": N}`, or with another number than the server's own schema version fails the boot, naming the renderer and both versions. Update the server and the renderer together, so both read the same version.

## Root document

The initial HTML contains Inertia's `#app` and its page data, the import map, stylesheet links, brand variables, the links to the pages' code and the script's CSP nonce. A first-paint shell uses those props until the renderer mounts, and draws the navigation's icons from [their drawings](icons.md#drawings).

The server reads the links to the pages' code from `manifest.json` and writes each with the request's nonce, after the link to the page's messages:

| Link | What it loads |
|---|---|
| `<link rel="modulepreload">`, first | The [module of messages](catalog.md#the-catalogs-module) at `panel.catalogUrl` |
| `<link rel="modulepreload">`, before the bundle's script | Every chunk that the `app.js` entry imports, then the visited page's own chunk and every chunk it imports |
| `<link rel="prefetch" as="script" crossorigin>`, after it | What the panel's other pages import beyond those, for the browser to fetch when it is idle, in CORS mode, as a module's import is, so that the import reuses it |

The renderer waits for that module before it draws the page, so it loads beside the code.

The panel's other pages are the built-in ones that a visit opens, so a login page prefetches the dashboard, the list and the record pages. The guest pages, the OAuth consent page and the error page are never prefetched, nor the screens' pages, which load on intent, as the assistant does. Only static imports count: what a page loads with `import()` waits until the page asks for it. Entries load at their own URLs and are in neither of the two lists. The error page preloads the bundle's chunks alone.

Both lists grow with the bundle's chunks, so cut the code by the pages that use it rather than by what any two modules share. Import a page's layout in the page's own module and set it as Inertia's persistent `layout`, so that the manifest lists it among the page's imports.

Preserve the request nonce for scripts and styles created in the browser. Core exposes it as `cspNonce`. Avoid runtime code generation or a second router that bypasses the panel's request handling.

## Render on the server

`ssr.js` is optional. With it, a panel may ask for its pages [rendered on the server](../rust/deployment/server-rendering.md), and the document holds the page's markup in the painted shell's place. It's one ES module that Node runs with no package beside it, and it exports two functions:

| Export | What it does |
|---|---|
| `render(page)` | Takes Inertia's page object and resolves to Inertia's `{ "head": ["…"], "body": "…" }`, or to `null` for a page that it leaves to the browser |
| `serve({ host, port })` | Starts Inertia's SSR server for `render`, on `127.0.0.1` and port `13714` unless told otherwise |

The server sends the dashboard, the schema pages, the resources' pages and the activity log. It keeps the guest pages, the error page and the application's own pages for the browser.

`halogen:ssr` writes the module into the application as `bootstrap/ssr/halogen.js`, with `halogen.json` beside it:

```json
{
    "messages": {
        "/admin/lang/en.js?id=4f1c": { "actions.cancel": "Cancel" }
    },
    "versions": ["9b2d"]
}
```

`messages` holds the catalog behind each `panel.catalogUrl`. `versions` holds the asset version of each panel, as in the page object's `version`. Answer `null` for a page of another version or with another catalog, since the browser would draw something else over it.

- **One process serves every user.** Keep nothing of a page in a module's state, and draw each page from its own props.
- **Draw the same on both sides.** What only the browser knows, such as its stored state, its width and its clock, applies after the page is hydrated.
- **Hold back the input.** Keep the page's content inert until the browser has taken it over, and load the code of every part that the server drew before that.
- **Leave to the browser what needs it.** Draw a placeholder for a registered component, a custom element and an editor.
- **Keep data out of the log.** An error's message can quote the page's props.

## The import map

Every renderer shares `@halogenhq/core`, `@halogenhq/core/registry`, `@inertiajs/core` and `@tiptap/core` through the runtime entries above. An application module leaves these specifiers external.

The rich editor of every renderer runs on `@tiptap/core`, so an extension that imports it works under each of them. An extension that draws its node with a framework's components belongs in that renderer's module.

The React renderer also shares `react`, `react/jsx-runtime`, `react-dom`, `@inertiajs/react` and `@halogenhq/react`. Each has a manifest entry and preserves its public exports. The entries and feature chunks use the same implementation modules, so there is one registry, router and framework instance.

Direct `@ui-sdk/*` imports aren't in that map. Application React controls compose the renderer's exported primitives.

The same map carries the chunks of the plugins' embedded asset modules at their content hashes, as the [asset module contract](asset-module-contract.md#loading-and-versions) describes.

## Pages

Resolve the complete [page-component inventory](pages.md#page-components). A typed map keyed by core's generated `PageComponent` catches missing built-in pages. Keep application pages outside `Halogen/` and resolve them through the registry.

Load each built-in page as a lazy import of its own source module, which the bundler splits into a chunk and the manifest lists as a dynamic entry. Its key is the pages' source directory, the page component's name without `Halogen/`, and the framework's file extension: the React renderer's `Halogen/Resources/Index` is `src/pages/Resources/Index.tsx`. Each edition's server package names the directory and the extension, and its packaging check fails on a page whose entry or chunk is missing.

Resolving a page receives the page's props, so start the code that they name there without waiting for it: the chunks of the form's controls, the charts and the tables. Wait for the [page's messages](javascript-core.md#the-pages-messages) beside the page's module, and keep the [icons' drawings](write-a-renderer.md#draw-the-icons) before it renders.

Preserve omission on partial visits. Support once schemas, optional modal props, deferred records, badges and widget data, and live updates. If `table.lazyLoaded` is true, show placeholders inside the table frame until `records`, `can` and `query` arrive. Keep a registered custom page inside the panel layout and honor its title, width and authorized header actions.

## Requests

The server saves the session for a write and for a visit to a whole page, which extends it and takes its toasts and errors. Any other request only reads it: a partial reload, a Precognition request, an upload and a read that answers JSON. Those run side by side, leave the toasts for the next page and let an idle session end on time.

Send `X-Halogen-Save-Session: true` with a partial reload that saves the session too. Core's [`visitOptions`](javascript-core.md#the-visits-that-save-the-session) decides it for every visit.

| Visit | Sends the header |
|---|---|
| A write | Yes. The browser repeats the header on the request that follows the redirect, which carries the write's toasts and errors even when the renderer asks for part of that page. |
| A synchronous visit with `only`, `except` or `reset`, such as a search, a filter or a tab | Yes, as the user starts it |
| An async reload, such as a poll's, a deferred prop's or a live update's | No |
| A whole page | No. The server saves the session without it, and a click whose headers differ from its prefetch's fetches the page again. |

| Request | When it goes |
|---|---|
| A write visit | Once no other write and no visit to another page is in flight. Inertia interrupts a visit when the next one starts, and a session that the browser's cookie holds has no lock on the server. |
| A reload of the page's props | Once no write is in flight. A write that starts cancels a poll, a badge's reload or a lazy prop's, which is asked for again afterwards. |
| JSON, uploads and channel authorizations | At once |

Once the session has ended, a write, a request for JSON and a request that only reads the session get a `401` with an [error body](flash-and-errors.md#request-errors). It holds no Inertia page, so Inertia hands it to the `httpException` event. Every other visit goes to the login page.

Core's [`followSession`](javascript-core.md#an-ended-session) answers the `401`: a page whose form isn't saved stays and leads to the login in another tab, and any other page goes to the login. A visit with an `onHttpException` of its own returns nothing for a `401`, so that core gets it.

## The registry

Load `panel.assetModules` through `loadAssetModules` before resolving the first page. Then use the registered component, page, element, icon and editor-extension loaders. Feature code loads on first use; keep its loading placeholder within the component's region.

| Function | Renderer use |
|---|---|
| `registeredComponent` | Custom field, column, entry, widget or hook component |
| `registeredPage` | Custom page component |
| `registeredElement`, `defineHalogenElement` | Element definition and its loaded tag |
| `registeredIcon` | Custom icon node |
| `registeredEditorExtensions` | A rich editor's TipTap extensions, by the names in its `extensions` |
| `describeMissing` | Translated missing-registration or load-failure feedback |

An unknown component displays a notice in place. A failed custom page displays an error inside the panel layout. One failed module doesn't prevent unrelated regions from rendering.

## Drawing requirements

| Area | Guarantee |
|---|---|
| Built-ins | Every corpus component and state renders without an unknown-component fallback |
| Layout | Responsive schema values follow their container, including inside a modal |
| Visits | A visit to another page that runs past `SLOW_VISIT_DELAY`, which core's `watchSlowVisits` reports, swaps the page it leaves for a busy skeleton |
| Extensions | Framework components and every [custom-element kind](element-contract.md#properties) receive the documented props |
| Hooks | Every render-hook place, scope and computed-props request is honored |
| Styling | Core tokens, patterns, fonts and documented CSS hooks remain available |
| Icons | An icon that a response names shows in the first render, from its drawing, an icon set's included. A custom icon that only the browser names renders from its registered nodes, and so does any other name of the contract's Lucide release. |
| Words | No render shows a key, the first included, and a visit that switches the locale shows no other language's words |
| Security | Request nonce and authorized record projections are preserved |
| Accessibility | Named controls, keyboard operation, focus restoration and WCAG checks hold |

## Generator templates

Provide templates named `component.field`, `component.column`, `component.entry`, `page.custom`, `extensions.vite.config` and `theme.css`. Each fills `{{ key }}` placeholders, and the framework-specific file extension belongs to the renderer.

| Template | Fills | Writes |
|---|---|---|
| `component.field`, `component.column`, `component.entry` | `name`, `kebab` | A host's component, typed by the props and value types beside it |
| `page.custom` | `name`, `kebab` | A host's custom page |
| `extensions.vite.config` | `entry`, `out_dir`, `file_name`, `external`, `build_script`, `watch_script` | The asset module's Vite config, with the import map's specifiers external and the manifest beside the module |
| `theme.css` | `stylesheet`, `build` | A theme that imports the renderer's stylesheet |

The Vite template builds in library mode into a directory of its own, emptied on each build, with `build.manifest: 'manifest.json'` and Vite's default chunk names, which hold each chunk's content hash. The [asset module contract](asset-module-contract.md#loading-and-versions) explains how the server reads that manifest.

The templates have one source, the renderer's frontend package: the React renderer keeps them in `packages/react/stubs`, where its tests fill each one as the generators do and type-check the result with TypeScript's compiler. Each edition's server package carries a copy of that directory, and its tests fail when the copy differs from the source.

## Conformance

Package suites check the frozen corpus and custom-element fixtures. The browser suite checks complete workflows, widths and themes against The Forge. Server packaging checks verify required assets, the schema version, page entries and templates; they don't inspect the published npm package, so also verify its exported stylesheet when packing it.

## See also

- How-to: [Write a renderer](write-a-renderer.md)
- How-to: [Build custom components](custom-components.md)
- Reference: [Core JavaScript exports](javascript-core.md)
- Testing: [Frontend conformance](frontend-conformance.md)
