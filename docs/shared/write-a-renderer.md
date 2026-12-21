---
title: "Implement a renderer"
description: Build a renderer on @halogenhq/core, with its sessions, pages, icons, extensions, CSS hooks, bundle and templates, and pass the conformance suites.
type: how-to
related:
  - shared/renderer-contract
  - shared/frontend-conformance
  - shared/javascript-core
  - shared/css-hooks
prerequisites:
  - shared/schema
---

A renderer turns Halogen's contract into an interactive panel. Build its browser package on core, then package its bundle for each language's backend.

Before you start, read the [schema](schema.md) and the [renderer requirements](renderer-contract.md). Your language's [renderer guide](../extending/asset-modules.md#renderer-integration) covers the server package, the renderer's declaration and its packaging checks.

## Establish the package boundary

Put behavior that needs no framework in `@halogenhq/core`, and let the renderer bind it to its framework's lifecycle and components. Schema types, expressions, form decoding, queries, messages, drawings and the registry take no framework dependency.

Keep the framework's controls, the pages' resolution and the drawing in the renderer's package. Import other packages through their public entries, never through another renderer's internal paths.

## Bind the sessions

Core keeps the state that outlives a render in sessions, plain objects of one shape: `subscribe(listener)` returns the function that stops it, and `getSnapshot()` returns the same object until something changes. Bind both to your framework's external store, as React's `useSyncExternalStore` takes them, and call the session's methods from your event handlers. A session that takes options has `setOptions`, which you call after each render.

| Session | Create it | What it runs |
|---|---|---|
| `createFormSession` | For each form | Values, validation, live updates, drafts, autosave, conflicts and the save |
| `createListSession` | For each list | Its visits, the summary that a visit announces and the query that the browser remembers. Call `start()` once the list shows, and the function that it returns when it goes. |
| `createSelection` | For each list | The selected rows across pages, a range, every matching record but those left out, and the versions that the rows showed |
| `createAllSummaries` | For each list | The summaries of every record that the list matches, asked for again after another search, filter or tab. Call `start()` once the list shows. |
| `createFilterLabels` | For each list with filters | The labels of the filters' values: those of the options that the page carries, and those of the records that a filter searching the server has chosen, which it asks the filter's options for. Call `start()` once the filters show. |
| `createActionRun` | For each page that lists actions | A run, the modal that an action opens first, the action that the address names, an optimistic run with its refusal, and where the focus goes as the modal closes. Pass `run` the trigger, give the modal `finalFocus`, and call `restoreFocus()` once it has closed. |
| `createActionModal` | For each modal of an action | What the modal shows of its record, read each time it opens while its options say that it `loads` one, with the record's `key`. Call `start()` once the modal is drawn, and the function that it returns when it goes. |
| `createDatabaseNotifications` | For the notifications' drawer | Its list and the changes that show at once. Call `start()` once the drawer shows, and the function that it returns when it closes. |
| `createRealtime` | Once for the document | The connection of a panel that broadcasts. It has no snapshot: call `connect(broadcasting)` once the first page has painted. |
| `createRecordPresence` | For each record's form | Who else has the record open, and the field that each of them is in |
| `createLiveRecord` | For each record's form | The saves and the deletes of others |

The [feature entries](javascript-core.md#feature-entries) name the entry of each. Import `@halogenhq/core/realtime` dynamically in the layout, so that a panel that doesn't broadcast never loads it.

Mark each record's row or card in a list with `data-record-row`, whose value is its route key, inside the list's `data-halogen-table`. When a run takes an action's trigger away, the action's session gives the focus to the first control of the record that took its place, or to the list's `caption`.

## Resolve every page

Create a typed map of every generated `PageComponent`, each page taking its generated props type. Honor Inertia's once, deferred, optional and partial props as [Page components](pages.md) describes.

Call core's `trackVisits`, `followPage` and [`followSession`](javascript-core.md#an-ended-session) before the first visit, pass its [`visitOptions`](javascript-core.md#the-visits-that-save-the-session) to `createInertiaApp`, and keep the order that [the server expects of requests](renderer-contract.md#requests).

Load the asset modules that each page needs, and the messages at `panel.catalogUrl`, before the page resolves:

```ts {title="app.ts"}
import { keepPageIconNodes, loadCatalog, type SharedProps } from '@halogenhq/core';
import { loadAssetModules, modulesOf } from '@halogenhq/core/registry';
import type { Page, PageProps } from '@inertiajs/core';

async function resolve(name: string, page: Page<SharedProps & PageProps>) {
    keepPageIconNodes(page.props);
    const [component] = await Promise.all([
        pages[name](),
        loadCatalog(page.props.panel.catalogUrl),
        loadAssetModules(modulesOf(page)),
    ]);
    return component;
}
```

`modulesOf(page)` picks from `panel.assetModules` each module that lists nothing, and each that lists the page's component, a component that its props name outside the shared `panel`, or the component of a render hook that it shows. `loadAssetModules` imports each module once and links its stylesheets, so a plugin's component paints with the page. It resolves when a module fails too, and records the failure for `describeMissing`.

`loadCatalog` loads each URL once, so a visit in the same locale waits for nothing, and one that switches it has its words before the page changes. A catalog's module that fails to load rejects, as a page's own chunk does, and the next page asks for it again. Set the document's `lang` and `dir` from `panel.locale` and `directionOf(translator(props))` as each page shows, since the server writes them on the first page alone.

For an application's page, read `registeredPage` or the custom element's registration, and keep the panel's persistent layout around it, with its title, breadcrumbs, width and authorized header actions.

## Draw the schema

Draw every built-in component in each of its states from the frozen corpus. Size a responsive schema value by its container, not by the viewport. Connect each field's label, helper text and errors to its control.

Use core's form state and the expressions' semantics, so that a hidden or disabled field is left out the same way in the browser and on the server. Keep the requests' serialization, the version tokens, the optimistic rollback and the validation feedback to the contract. Hold a form with `holdUnsavedForm` while its values aren't saved, so that the page outlives its session.

A missing custom component shows an explanation in its region, and a missing custom page shows the layout's error page. Never leave out a built-in that you don't support without a word.

## Draw the icons

A response carries the [drawing of each icon](icons.md#drawings) that it names. `keepPageIconNodes(props)` keeps those of a page, its deferred and partial props included. Call `keepIconNodes(value)` with what arrives otherwise, such as the flash of a visit and a broadcast notification. `requestJson` calls it with each answer.

Draw an icon's name in this order:

1. `iconNode(name)` returns the drawing of a name that a response brought, a Lucide icon's or an icon set's `custom:` one. Pass it to the component of your Lucide package that draws a list of nodes, as `lucide-react`'s `Icon` does, under the name that your framework gives each SVG attribute, such as `fillRule` for `fill-rule`.
2. Any other `custom:` name is an icon of the host's asset module, whose nodes `registeredIcon` returns, without the prefix, in the browser after hydration, since a server-rendered page runs no asset module. One that isn't registered leaves its place empty.
3. Any other Lucide name comes from the browser alone, such as from a host's component. Load your Lucide package's dynamic icon on the first one, behind a placeholder of the icon's size.

Load that dynamic icon on no built-in page. Its map names the file of every icon, and each icon is then a request of its own.

## Host extensions

Support custom fields, columns, entries, widgets, render hooks and pages. A framework's component gets core's custom-props types. A custom element gets its props as properties before it connects, updates in place, the field's change and blur events and the page's layout events, as the [element contract](element-contract.md) says.

Draw every [render hook's place](../extending/render-hooks.md#places), apply its resource and page filters with core's `placeOf` and `renderHooksAt`, and request its computed props. Load the custom icons and the editor extensions that the registry holds.

A partial reload or a deferred prop can bring a component whose module the page didn't load. When the registry doesn't hold a name, suspend on `moduleLoading(name, panel.assetModules)` behind the component's placeholder, and look the name up again once it settles. Show the missing component's explanation only when `moduleLoading` returns `undefined`.

## Mark the parts with the CSS hooks

Set the frozen [CSS hooks](css-hooks.md) on the parts they name, with the values and the states that their tables list: the shell, the navigation, sections and cards, modals and sheets, buttons and badges, fields, tables, tabs, widgets, empty states, the login card and toasts. A theme written for one renderer restyles another through them alone, so set no `data-halogen-*` attribute that isn't one of them, and keep a component's own state attributes apart from `data-halogen-state`.

## Build the shared runtime

Build `app.js`, `app.css`, `fonts.css`, `manifest.json`, `version.json`, the four [runtime entries](renderer-contract.md#the-import-map) that every renderer shares and your framework's own. Use your bundler's documented multi-entry configuration and keep each entry's exports. The entries and the feature chunks import the same implementation modules.

Write `version.json` from the `VERSION` that `@halogenhq/core` exports, in the build itself, such as with a plugin that emits the file through the bundler's `emitFile`, so that the bundle always declares the schema version of the core it runs. The [schema version](renderer-contract.md#schema-version) section shows the React renderer's plugin.

The server serves the bundle under `/vendor/halogen-{id}/`, and an application's module reaches the runtime through the import map. Split the code with dynamic imports, so that a chart, an editor or an extension doesn't make the shell load every feature.

To let a panel render its pages on the server, build [`ssr.js`](renderer-contract.md#render-on-the-server) from the same components in a second build, with every package inlined.

Import core's preset, tokens and fonts. Keep the request's CSP nonce on the styles and scripts created at run time. Export the panel's stylesheet from the npm package, for the application's theme to import.

## Provide the generator templates

Keep the six [generator templates](renderer-contract.md#generator-templates) in a `stubs` directory of the renderer's frontend package, the one source that each backend's package copies. Fill each template in the package's tests as the generators fill it, and type-check the result with your framework's compiler, so that a template that doesn't compile fails in the renderer's own tests rather than in an application's build. The React renderer's `src/stubs.test.ts` writes its component and page templates beside a props type, and its Vite template with the import map's specifiers, and checks them with TypeScript's compiler.

The Vite template builds the application's asset module in library mode into a directory of its own, with `build.manifest: 'manifest.json'` and the default chunk names, as the [asset module contract](asset-module-contract.md#vite-builds) describes.

## Supply the conformance adapter

`@halogenhq/conformance`, published on npm at the version of `@halogenhq/core`, takes a mount function:

```ts {title="src/conformance.test.ts"}
import { runActions, runCorpus, runElements, runList } from '@halogenhq/conformance';
import pkg from '../package.json' with { type: 'json' };
import { mount } from './conformance-mount';

runCorpus({ mount, lucide: pkg.dependencies['lucide-react'] });
runElements({ mount });
runList({ mount });
runActions({ mount });
```

Use your renderer's own Lucide dependency key: `runCorpus` fails when it isn't the contract's Lucide release. `mount(scene, container)` draws the scene and returns, or resolves to, the function that unmounts it. The adapter draws through the real renderer rather than replacing its controls with test markup. `runList` and `runActions` read the visits that your list and your actions ask Inertia's router for, which core's sessions send. The [frontend testing guide](frontend-conformance.md) covers the suites' setup and what each failure means.

## Verify the complete panel

Pass the corpus, element, list and action suites, the template checks, each backend's packaging check and The Forge's browser scenarios for your renderer, under projects of its own. Check loading, an authorization denial, validation, a stale save, keyboard operation and both themes, beyond the static schema.

## See also

- **Reference** [Element hosting](element-contract.md)
- **Reference** [CSS hooks](css-hooks.md)
- **Reference** [Core JavaScript exports](javascript-core.md)
- **Reference** [Design tokens](design-tokens.md)
- **Testing** [Frontend conformance](frontend-conformance.md)
