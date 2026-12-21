---
title: "Renderer requirements"
description: The files a renderer's bundle holds, its schema version, the root document, page resolution, requests, the registry and the conformance checks.
type: reference
related:
  - shared/pages
  - shared/element-contract
  - shared/asset-module-contract
  - shared/frontend-conformance
---

A renderer is an npm package's built bundle, which each backend's server package embeds. It resolves the page component that Inertia names, draws the schema and loads the components that the application registers. This page lists what both backends require of it.

## Bundle files

The server serves a renderer's bundle under `/vendor/halogen-{id}/`, so the build uses that base. The bundle holds these files:

| File | Purpose |
|---|---|
| `app.js` | Starts the Inertia application |
| `app.css` | The panel's stylesheet, which a theme of the application replaces |
| `fonts.css` | The fonts, linked beside the panel's stylesheet or the theme |
| `manifest.json` | Vite's manifest, with each runtime module and each built-in page's module as an entry |
| `version.json` | The schema version that the bundle draws, such as `{"schema": 1}` |
| `runtime/halogen-core.js` | `@halogenhq/core` |
| `runtime/halogen-core-registry.js` | `@halogenhq/core/registry`, the application's registry |
| `runtime/inertia-core.js` | `@inertiajs/core`, Inertia's router and HTTP client |
| `runtime/tiptap-core.js` | `@tiptap/core`, on which a rich editor's extensions run |

The renderer adds an entry for each module of its framework's runtime, and a renderer that [renders on the server](#render-on-the-server) has `ssr.js` beside them. Chunks and fonts ship beside the fixed entries. A versioned URL is cached for good, and the main script, the main stylesheet and the fonts' stylesheet count in Inertia's asset version.

Your language's [renderer guide](../extending/asset-modules.md#renderer-integration) covers the server package, the embedded assets and the packaging checks, which compare the schema version, the required files, the manifest's entries, the pages' entries and the generator templates.

### Compressed copies

A file of the bundle may have a copy that the build compressed with Brotli beside it, named after the file with `.br` added: `app.js.br` beside `app.js`. The copies are optional, and the manifest doesn't list them. The route sends the copy at the file's own URL:

| Request | Response |
|---|---|
| `Accept-Encoding` holds `br` with a weight above zero, and the file has a copy | The copy, with `Content-Encoding: br` and the file's own `Content-Type` |
| Any other request | The file, which the route may compress on the fly in an encoding that the client accepts, such as gzip |

Each response carries `Vary: Accept-Encoding` and a weak `ETag` of the file's content, the same in every encoding, so a conditional request gets a `304` whatever the browser accepts.

The React renderer's build writes a Brotli copy of each script and stylesheet of 1 KiB or more, with `vite-plugin-compression2`.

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

The server reads the file from the embedded bundle when the panel boots. A bundle without it, with a file that isn't `{"schema": N}`, or with another number than the server's schema version fails the boot with a message that names the renderer and both versions. Update the server and the renderer together.

## Root document

The first HTML holds Inertia's `#app` and its page data, the stylesheets' links, the brand's variables, the import map of a panel with asset modules, the links to the pages' code and the request's CSP nonce. A first-paint shell draws the layout from those props until the renderer mounts, with the navigation's icons from [their drawings](icons.md#drawings).

The server reads the links to the pages' code from `manifest.json` and writes each with the request's nonce:

| Link | What it loads |
|---|---|
| `<link rel="modulepreload">`, first | The [module of messages](catalog.md#the-catalogs-module) at `panel.catalogUrl` |
| `<link rel="modulepreload">`, before the bundle's script | Every chunk that the `app.js` entry imports, then the visited page's own chunk and every chunk that it imports |
| `<link rel="prefetch" as="script" crossorigin>`, after it | What the panel's other pages import beyond those, for the browser to fetch when it is idle, in CORS mode as a module's import is, so that the import reuses it |

The renderer waits for the messages' module before it draws the page, so it loads beside the code.

The panel's other pages are the built-in ones that a visit opens, so a login page prefetches the dashboard, the list and the record pages. The guest pages, the OAuth consent page and the error page are never prefetched, and the error page preloads the bundle's chunks alone. The screens' pages aren't prefetched either: they load on intent, as the assistant does. Only static imports count: what a page loads with `import()` waits until the page asks for it. Entries load at their own URLs and are in neither list.

Both lists grow with the bundle's chunks, so cut the code by the pages that use it rather than by what any two modules share. Import a page's layout in the page's own module and set it as Inertia's persistent `layout`, so that the manifest lists it among the page's imports.

A panel with asset modules writes its [import map](#the-import-map) before every module script. The map holds the shared specifiers and the chunks of every embedded module, since any module may load with a later page. A `<link rel="modulepreload">` follows for each asset module that the page needs and each chunk that the module imports statically, as the [asset module contract](asset-module-contract.md#loading-and-versions) decides.

The stylesheets' links come next, in this order, and the brand's variables after them:

| Order | Stylesheet |
|---|---|
| 1 | `fonts.css` |
| 2 | The renderer's `app.css`, or the application's theme in its place |
| 3 | The [theme presets](../extending/themes.md#style), in the order the panel adds them |
| 4 | The stylesheets of the asset modules that the page needs |
| 5 | `<meta name="halogen-module-stylesheets" content="">`, when any module loads on demand |
| 6 | The panel's own stylesheets |

`loadAssetModules` links the stylesheets of a module that a later page loads before that meta. The panel's own stay last, so the application's rules win over the plugins'.

Keep the request's nonce on the scripts and styles that the browser creates, which core exports as `cspNonce`. Generate no code at run time, and add no second router that bypasses the panel's request handling.

## Render on the server

`ssr.js` is optional. With it, a panel may ask for its pages [rendered on the server](../rust/deployment/server-rendering.md), and the document holds the page's markup in the shell's place. It's one ES module that Node runs with no package beside it, and it exports two functions:

| Export | What it does |
|---|---|
| `render(page)` | Takes Inertia's page object and resolves to Inertia's `{ "head": ["…"], "body": "…" }`, or to `null` for a page that it leaves to the browser |
| `serve({ host, port })` | Starts Inertia's SSR server for `render`, on `127.0.0.1` and port `13714` unless told otherwise |

The server renders the dashboard, the schema pages, the resources' pages and the activity log. It leaves the guest pages, the error page and the application's own pages to the browser.

`halogen:ssr` writes the module into the application as `bootstrap/ssr/halogen.js`, with `halogen.json` beside it:

```json
{
    "messages": {
        "/admin/lang/en.js?id=4f1c": { "actions.cancel": "Cancel" }
    },
    "versions": ["9b2d"]
}
```

`messages` holds the catalog behind each `panel.catalogUrl`, and `versions` the asset version of each panel, as the page object's `version` gives it. Answer `null` for a page of another version or with another catalog, since the browser would draw something else over it.

- **One process serves every user.** Keep nothing of a page in a module's state, and draw each page from its own props.
- **Draw the same on both sides.** What only the browser knows, such as its stored state, its width and its clock, applies after the page is hydrated.
- **Hold back the input.** Keep the page's content inert until the browser has taken it over, and load the code of every part that the server drew before that.
- **Leave to the browser what needs it.** Draw a placeholder for a registered component, a custom element and an editor.
- **Keep data out of the log.** An error's message can quote the page's props.

## The import map

Every renderer shares `@halogenhq/core`, `@halogenhq/core/registry`, `@inertiajs/core` and `@tiptap/core` through the runtime entries above, and an application's module leaves these specifiers external. The same map carries the chunks of every embedded asset module at their content hashes, those of a module that the page doesn't load included, as the [asset module contract](asset-module-contract.md#loading-and-versions) describes.

The rich editor of every renderer runs on `@tiptap/core`, so an extension that imports it works under each of them. An extension that draws its node with a framework's components belongs in that renderer's module.

The React renderer also shares `react`, `react/jsx-runtime`, `react-dom`, `@inertiajs/react` and `@halogenhq/react`. Each has a manifest entry that keeps its public exports. The entries and the feature chunks import the same implementation modules, so a page has one registry, one router and one instance of the framework.

The map leaves `@ui-sdk/*` out, so an application's React control composes the primitives that the renderer exports.

## Pages

Resolve the whole [inventory of page components](pages.md#page-components). A typed map keyed by core's generated `PageComponent` catches a missing built-in page. Keep the application's pages outside `Halogen/` and resolve them through the registry.

Load each built-in page as a lazy import of its own source module, which the bundler splits into a chunk and the manifest lists as a dynamic entry. Its key is the pages' source directory, the page component's name without `Halogen/` and the framework's file extension: the React renderer's `Halogen/Resources/Index` is `src/pages/Resources/Index.tsx`. Each language's server package names the directory and the extension, and its packaging check fails on a page whose entry or chunk is missing.

Resolving a page receives the page's props, so start the code that they name there without waiting for it: the chunks of the form's controls, the charts and the tables. Wait for the [page's messages](javascript-core.md#the-pages-messages) beside the page's module, and keep the [icons' drawings](write-a-renderer.md#draw-the-icons) before it renders.

Keep a prop's absence on a partial visit. Support the once props, such as `resource` and `panel.navigation`, which a visit leaves out while they hold the same, the optional modal props, the deferred records, badges and widget data, and the live props. When `table.lazyLoaded` is `true`, show placeholders inside the table's frame until `records`, `can` and `query` arrive. Keep a registered custom page inside the panel's layout, with its title, width and authorized header actions.

## Requests

The server saves the session for a write and for a visit to a whole page, which extends the session and takes its toasts and errors. Any other request only reads it: a partial reload, a Precognition request, an upload and a read that answers JSON. Those run side by side, leave the toasts for the next page and let an idle session end on time.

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

Resolve each page with `loadAssetModules(modulesOf(page))`, which loads the asset modules that the page needs, with their stylesheets. Then use the loaders that the application registered for its components, pages, elements, icons and editor extensions. A feature's code loads on first use, behind a placeholder that stays inside the component's region.

A partial reload or a deferred prop can bring a component whose module the page didn't load. Before you show a component as unknown, suspend on `moduleLoading(name, panel.assetModules)` behind its placeholder, and look it up again once that load settles.

| Function | What the renderer reads |
|---|---|
| `modulesOf`, `loadAssetModules` | The asset modules that a page needs, and their load |
| `moduleLoading` | The load of the module that lists a component and hasn't loaded yet, or `undefined` |
| `registeredComponent` | A custom field, column, entry, widget or render hook's component |
| `registeredPage` | A custom page's component |
| `registeredElement`, `defineHalogenElement` | A custom element's registration, and its tag once the module defines it |
| `registeredIcon` | A custom icon's nodes |
| `registeredEditorExtensions` | A rich editor's TipTap extensions, by the names in its `extensions` |
| `describeMissing` | The translated notice of a missing registration or a module that failed to load |

An unknown component shows a notice in its place, and a custom page that fails shows an error inside the panel's layout. A module that fails doesn't stop the other regions from drawing.

## Drawing requirements

| Area | Guarantee |
|---|---|
| Built-ins | Every component and state of the corpus draws without the unknown component's notice |
| Layout | A responsive schema value follows its container, a modal's included |
| Visits | A visit to another page that runs past 300 ms, which core's `watchSlowVisits` reports, swaps the page it leaves for a busy skeleton |
| Extensions | A framework's components and every [kind of custom element](element-contract.md#properties) receive the documented props |
| Hooks | Every render hook's place, scope and request for computed props is honored |
| Styling | Core's tokens, patterns, fonts and documented CSS hooks stay available |
| Icons | An icon that a response names shows in the first render, from its drawing, an icon set's included. A custom icon that only the browser names draws from its registered nodes, and so does any other name of the contract's Lucide release. |
| Words | No render shows a key, the first included, and a visit that switches the locale shows no other language's words |
| Security | The request's nonce and the authorized projection of each record are kept |
| Accessibility | Named controls, keyboard operation, focus restoration and the WCAG checks hold |

## Generator templates

A renderer provides six templates, named `component.field`, `component.column`, `component.entry`, `page.custom`, `extensions.vite.config` and `theme.css`. Each holds `{{ key }}` placeholders that the generators fill, and the renderer chooses a component's file extension.

| Template | Fills | Writes |
|---|---|---|
| `component.field`, `component.column`, `component.entry` | `name`, `kebab` | An application's component, typed by the props and value types beside it |
| `page.custom` | `name`, `kebab` | An application's custom page |
| `extensions.vite.config` | `entry`, `out_dir`, `file_name`, `external`, `build_script`, `watch_script` | The asset module's Vite config, with the import map's specifiers external and the manifest beside the module |
| `theme.css` | `stylesheet`, `build` | A theme that imports the renderer's stylesheet |

The Vite template builds in library mode into a directory of its own, emptied on each build, with `build.manifest: 'manifest.json'` and Vite's default chunk names, which hold each chunk's content hash. The [asset module contract](asset-module-contract.md#vite-builds) explains how the server reads that manifest.

The templates have one source, the renderer's frontend package: the React renderer keeps them in `packages/react/stubs`, where its tests fill each one as the generators do and type-check the result with TypeScript's compiler. Each language's server package carries a copy of that directory, and its tests fail when the copy differs from the source.

## Conformance

The package suites check the frozen corpus and the custom-element fixtures. The browser suite checks whole workflows, widths and themes against The Forge. Each backend's packaging check, which its test kit runs on the renderer's server package, verifies the required files, the schema version, the pages' entries, the templates and that the stylesheet names a file of the npm package. It doesn't open the published package, so check its exported stylesheet when you pack it.

## See also

- **How-to** [Implement a renderer](write-a-renderer.md)
- **How-to** [Build custom components](../extending/custom-components.md#draw)
- **Reference** [Core JavaScript exports](javascript-core.md)
- **Testing** [Frontend conformance](frontend-conformance.md)
