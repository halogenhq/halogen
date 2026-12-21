---
title: Write a renderer
description: Connect a frontend to core, package its runtime and test real components against the shared cases.
type: how-to
related:
  - shared/renderer-contract
  - shared/javascript-core
  - shared/element-contract
---

Build a renderer with an Inertia adapter that can draw a page from the [wire contract](schema.md). Start with the [shipped application entry](https://github.com/halogenhq/halogen/blob/main/packages/react/src/app.tsx) and the [bundle requirements](renderer-contract.md).

## Resolve a visit

1. Map each `PageComponent` to a lazy page import. Type the map against that union so a missing page fails the build. Resolve host names through the registry.
2. Start `trackVisits`, `followPage` and `followSession` before the first visit. Install `visitOptions`. Connect the flash event to your toast presenter in array order.
3. Load the catalog and registrations alongside the page. The following helper handles a member page.

```ts {title="src/prepare.ts"}
import { keepPageIconNodes, loadCatalog, type SharedProps } from '@halogenhq/core'
import { loadAssetModules, modulesOf } from '@halogenhq/core/registry'
import type { PageProps } from '@inertiajs/core'

export async function prepare(page: { component: string, props: SharedProps & PageProps }) {
    keepPageIconNodes(page.props)
    await Promise.all([
        loadCatalog(page.props.panel.catalogUrl),
        loadAssetModules(modulesOf(page)),
    ])
}
```

Use `keepIconNodes` for flash and standalone JSON data. Resolve `iconNode` before falling back to registered or dynamic icons. Keep the member layout across visits. Give account and consent pages their own layout.

## Bind the sessions

Create each session at the lifetime of the control it manages. Subscribe to changes, pass updated props back and release subscriptions on unmount. Where `start()` returns a cleanup function, call it when the view closes.

| Lifetime | Core helper and responsibility |
|---|---|
| Form | `createFormSession` manages values, validation, drafts, live updates, autosave and conflicts. Bind actual inputs and report blur. |
| List | `createListSession` visits the applied query. `createSelection` tracks keys and versions across pages. `createAllSummaries` follows the matching set. `createFilterLabels` resolves selected labels. |
| Page and modal | `createActionRun` handles confirmations, linked actions, optimistic updates and focus. `createActionModal` reads record data for each opening. |
| Notification drawer | `createDatabaseNotifications` loads the list and reflects changes. |
| Document | `createRealtime` connects after paint. Bind `createRecordPresence` and `createLiveRecord` to the open record. |

Dispatch on the schema's `component`. Place children recursively and expose [CSS hooks](design-tokens.md#css-hooks) on the nodes they describe. Pass host controls their typed properties and connect [element events](element-contract.md#events).

## Package the renderer

Build the entry, pages and shared runtime together. Check that the manifest resolves every import. Include chunks, fonts, the schema version and these generator templates in the server package.

| Template | Substitutions |
|---|---|
| `component.field`, `component.column`, `component.entry`, `page.custom` | `name`, `kebab` for names and paths |
| `extensions.vite.config` | `entry`, `out_dir`, `file_name`, `external`, `build_script`, `watch_script` |
| `theme.css` | `stylesheet`, `build` |

## Conformance [#frontend-conformance]

In Vitest with jsdom, implement `Mount` from `@halogenhq/conformance`. It takes a `Scene` and an `HTMLElement`. Supply the scene's Inertia props, mount production components in the container and return an unmount function. Both steps may be asynchronous. Stub navigation and network boundaries. Restore them after each test.

Register the suites as in the [renderer test](https://github.com/halogenhq/halogen/blob/main/packages/react/src/corpus.test.tsx). Pass the exact Lucide dependency version your renderer pins.

```ts {title="src/corpus.test.ts"}
// @vitest-environment jsdom
import { runActions, runCorpus, runElements, runList } from '@halogenhq/conformance'
import pkg from '../package.json' with { type: 'json' }
import { mount } from './mount'

runCorpus({ mount, lucide: pkg.dependencies['lucide-react'] })
runElements({ mount })
runList({ mount })
runActions({ mount })
```

```sh
npx vitest run src/corpus.test.ts
```

| Suite | What to verify |
|---|---|
| `runCorpus` | Each supported schema version renders with the pinned icon set. Components follow their container. Keep expectations independent of the renderer. |
| `runElements` | Fields keep their external labels, filters send changes, layouts project children and custom pages update the header. |
| `runList` | Sorting, debounced search, filters, tabs and pagination visit the right props. Check both selected keys and matching records with exclusions. |
| `runActions` | Confirm runs once. Cancel restores focus. Reopening a modal refreshes its record data. A link opens the same modal without executing the action. |

For a plugin, call `runPluginElements` from `@halogenhq/conformance/plugin` with `load` to register its module and `cases` describing input and expected output. The [element cases](https://github.com/halogenhq/halogen/blob/main/packages/react/src/plugin-elements.test.ts) run without a panel. Give each case a `name`, `kind`, `component` and `props`. Use `expect` for visible output, `label` and `input` for controls, `children` for layout slots and `layout` for page events. Check the emitted `detail`, console output and accessibility results.

Finish in a running panel. Exercise partial visits, failed saves, keyboard focus, themes and the [accessibility checks](renderer-contract.md#accessibility) with your host components.
