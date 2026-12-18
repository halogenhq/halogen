---
title: "Implement a renderer"
description: Implement the page map, schema drawing, registry, custom-element hosting, CSS hooks and runtime bundle on the shared core, and pass the conformance suites.
type: how-to
related:
  - shared/renderer-contract
  - shared/frontend-conformance
  - shared/javascript-core
  - shared/css-hooks
prerequisites:
  - shared/schema
---

A renderer turns Halogen's contract into an interactive panel. Build its browser package around core, then package its assets for each backend edition.

Before you start, read the [schema](schema.md) and the [renderer requirements](renderer-contract.md). The [edition's integration guide](../rust/extending/renderer-integration.md) covers the server package, the renderer's declaration and its packaging checks.

## Establish the package boundary

Put framework-free behavior in `@halogenhq/core`. The renderer binds that behavior to its framework's lifecycle and components. Schema types, expressions, form decoding, queries, messages, drawings and the registry never take a framework dependency.

Keep framework-specific controls, page resolution and rendering in the renderer's package. Use public package entries rather than another renderer's internal paths.

## Bind the sessions

Core keeps the state that outlives a render in sessions, plain objects with one shape: `subscribe(listener)` returns the function that stops it, and `getSnapshot()` returns the same object until something changes. Bind both to your framework's external store, as `useSyncExternalStore` takes them in React, and call the session's methods from your event handlers. A session that takes options has `setOptions`, which you call after each render.

| Session | Create it | What it runs |
|---|---|---|
| `createFormSession` | For each form | Values, validation, live updates, drafts, autosave, conflicts and the save |
| `createListSession` | For each list | Its visits, the summary that a visit announces and the query that the browser remembers. Call `start()` once the list shows, and the function that it returns when it goes |
| `createSelection` | For each list | The selected rows across pages, a range, every matching record but those left out, and the versions that the rows showed |
| `createAllSummaries` | For each list | The summaries of every record that it matches, asked for again after the rows of another search, filter or tab. Call `start()` once the list shows |
| `createActionRun` | For each page that lists actions | A run, the modal that an action opens first, the action that the address names, and an optimistic run with its refusal |
| `createActionModal` | For each modal of an action | What the modal shows of its record. Call `load()` as it opens, and the function that it returns as it closes |
| `createDatabaseNotifications` | For the notifications' drawer | Its list, which loads as it opens, and the changes that show at once |
| `createRealtime` | Once for the document | The connection of a panel that broadcasts. It has no snapshot: call `connect(broadcasting)` once the first page has painted |
| `createRecordPresence` | For each record's form | Who else has the record open, and the field each of them is in |
| `createLiveRecord` | For each record's form | The saves and the deletes of others |

The [feature entries](javascript-core.md#feature-entries) name the entry of each. Import `@halogenhq/core/realtime` dynamically in the layout, so that a panel that doesn't broadcast never loads it there.

## Resolve every page

Create a typed map for every generated `PageComponent`. Each page takes its generated core props type. Honor Inertia's retained, deferred, optional and partial props as [Page components](pages.md) describes.

Call core's `trackVisits`, `followPage` and [`followSession`](javascript-core.md#an-ended-session) before the first visit, pass its [`visitOptions`](javascript-core.md#the-visits-that-save-the-session) to `createInertiaApp`, and keep the order that [the server expects of requests](renderer-contract.md#requests).

Load `panel.assetModules` before the first page resolves, and the messages at `panel.catalogUrl` before every page does:

```ts {title="app.ts"}
import { keepPageIconNodes, loadCatalog, type SharedProps } from '@halogenhq/core';
import { loadAssetModules } from '@halogenhq/core/registry';
import type { Page, PageProps } from '@inertiajs/core';

async function resolve(name: string, page: Page<SharedProps & PageProps>) {
    keepPageIconNodes(page.props);
    const { catalogUrl, assetModules = [] } = page.props.panel;
    const [component] = await Promise.all([pages[name](), loadCatalog(catalogUrl), loadAssetModules(assetModules)]);
    return component;
}
```

`loadCatalog` loads each URL once, so a visit in the same locale waits for nothing, and one that switches it has its words before the page changes. A module that fails to load rejects, as a page's own chunk does, and the next page asks for it again. Set the document's `lang` and `dir` from `panel.locale` and `directionOf(translator(props))` as each page shows, since the server writes them on the first one alone.

For an application's page, read `registeredPage` or the custom-element registration and keep the panel's persistent layout. Provide the title, breadcrumbs, width and authorized header actions.

## Draw the schema

Render every built-in component and its states from the frozen corpus. Use container dimensions for responsive schema values, not the viewport's. Keep field labels, helper text and errors connected to their controls.

Use core's form state and expression semantics. Hidden or disabled exclusions settle the same way in the browser and on the server. Keep request serialization, version tokens, optimistic rollback and validation feedback aligned with the contract. Hold a form with `holdUnsavedForm` while its values aren't saved, so that the page outlives its session.

A missing custom component shows an explanation in its region. A missing custom page shows the layout's error page. Never omit an unsupported built-in without a word.

## Draw the icons

A response carries the [drawing of each icon](icons.md#drawings) that it names. `keepPageIconNodes(props)` keeps those of a page, its deferred and partial props included. Call `keepIconNodes(value)` with what arrives otherwise: the flash data of a visit and a broadcast notification. `requestJson` calls it with each answer.

Draw an icon's name in this order:

1. `iconNode(name)` returns the drawing of a name that a response brought, a Lucide icon's or an icon set's `custom:` one. Pass it to the component of your Lucide package that draws a list of nodes, as `lucide-react`'s `Icon` does, under the name that your framework gives each SVG attribute, such as `fillRule` for `fill-rule`.
2. Any other `custom:` name is an icon of the host's asset module, whose nodes `registeredIcon` returns in the browser, after hydration, since a server-rendered page runs no asset module. One that isn't registered leaves its place empty.
3. Any other Lucide name comes from the browser alone, such as from a host's component. Load your Lucide package's dynamic icon on the first one, behind a placeholder of the icon's size.

Load that dynamic icon for no built-in page. Its map names the file of every icon, and each icon is then a request of its own.

## Host extensions

Support custom fields, columns, entries, widgets, hooks and pages. A framework component gets core's custom-props types. A custom element gets its props as properties before it connects, updates in place, field change and blur handling, and page layout events, as the [element contract](element-contract.md) says.

Render every [hook place](render-hook-places.md), apply the resource and page filters, and request computed hook props. Support custom icons and editor-extension loaders.

## Mark the parts with the CSS hooks

Set the frozen [CSS hooks](css-hooks.md) on the parts they name, with the values and the states their tables list: the shell, the navigation, sections and cards, modals and sheets, buttons and badges, fields, tables, tabs, widgets, empty states, the login card and toasts. A theme written for one renderer restyles another through them alone, so set no `data-halogen-*` attribute that isn't one of them, and keep a component's own state attributes apart from `data-halogen-state`.

## Build the shared runtime

Produce `app.js`, `app.css`, `fonts.css`, `manifest.json`, `version.json`, the four [runtime entries](renderer-contract.md#the-import-map) that every renderer shares and your framework's own. Use the bundler's documented multi-entry configuration and keep each entry's exports. Entries and feature chunks share their implementation modules.

Write `version.json` from the `VERSION` that `@halogenhq/core` exports, in the build itself, such as a plugin that emits the file with the bundler's `emitFile`, so that the bundle always declares the schema version of the core it runs. The [schema version](renderer-contract.md#schema-version) section shows the React renderer's plugin.

Paths are served under `/vendor/halogen-{id}/`. An application's module resolves the runtime through the import map. Keep code splitting through dynamic imports, so that a chart, an editor or an extension doesn't make the shell load every feature.

To let a panel render its pages on the server, build [`ssr.js`](renderer-contract.md#render-on-the-server) from the same components in a second build, with every package inlined.

Import core's preset, tokens and fonts. Keep the request's CSP nonce on styles and scripts created at run time. Export the theme's stylesheet from the npm package.

## Provide the generator templates

Keep the six [generator templates](renderer-contract.md#generator-templates) in a `stubs` directory of the renderer's frontend package, the one source that each backend package copies. Fill each template in the package's tests as the generators fill it, and type-check the result with the framework's compiler, so that a template that doesn't compile fails in the renderer's own tests rather than in a host's build. The React renderer's `src/stubs.test.ts` writes its component and page templates beside a props type, and its Vite template with the import map's specifiers, and checks them with TypeScript's compiler API.

The Vite template builds the host's asset module in library mode into a directory of its own, with `build.manifest: 'manifest.json'` and the default chunk names, as the [asset module contract](asset-module-contract.md#vite-builds) describes.

## Supply the conformance adapter

`@halogenhq/conformance`, published on npm at the version of `@halogenhq/core`, takes a mount function:

```ts {title="src/conformance.test.ts"}
import { runCorpus, runElements } from '@halogenhq/conformance';
import pkg from '../package.json' with { type: 'json' };
import { mount } from './conformance-mount';

runCorpus({ mount, lucide: pkg.dependencies['lucide-react'] });
runElements({ mount });
```

Use your renderer's own icon dependency key. `mount(scene, container)` renders the scene and returns an unmount function, synchronously or asynchronously. The adapter draws through the real renderer rather than replacing controls with test markup. The [frontend testing guide](frontend-conformance.md) covers the suites' setup and what each failure means.

## Verify the complete panel

Pass the corpus and element suites, the template checks, the backend's packaging checks and The Forge's browser scenarios for your renderer. Keep its screenshots under its own project. Check loading, authorization denial, validation, stale saves, keyboard operation and both themes, beyond static schema rendering.

## See also

- Reference: [Element hosting](element-contract.md)
- Reference: [CSS hooks](css-hooks.md)
- Reference: [Core JavaScript exports](javascript-core.md)
- Reference: [Design tokens](design-tokens.md)
- Testing: [Frontend conformance](frontend-conformance.md)
