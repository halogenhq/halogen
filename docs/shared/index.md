---
title: Building a Renderer
description: Learn what a renderer does, how the server describes a panel to it, and how to build one of your own.
---

## Introduction

A renderer is the package that draws a panel in the browser. If you want to draw the whole panel in your own way, or with another framework, you may build one. The pages of this section describe what the server sends and what your renderer must do.

Halogen comes with three renderers, for React, Vue and Svelte, and most teams use one of them. If you only want to change the look of the panel, write a [theme](../customization/themes.md). If you want to draw one control yourself, write a [custom component](../customization/custom-components.md) or a [custom element](../customization/custom-elements.md).

The section also helps when you write a custom element, read the panel's data from a test, or connect another client to the assistant.

## How a page reaches the browser

The server describes a form or a table as data, and the renderer decides how to draw it. The data arrives as the props of an [Inertia](https://inertiajs.com) page. For example, a visit to `/admin/orders` answers with a page like this one:

```json
{
  "component": "Halogen/Resources/Index",
  "props": {
    "panel": { "path": "/admin", "locale": "en", "brandName": "Shop" },
    "auth": { "user": { "id": 1, "name": "Olivia Martin", "email": "olivia@example.com", "avatarUrl": null } },
    "resource": { "v": 1, "slug": "orders", "table": { "columns": [] } },
    "records": { "data": [{ "id": 42, "number": "10320", "status": "pending" }] },
    "can": { "42": ["view", "update"] }
  }
}
```

The sample is shortened. Each part has a job:

- `component` names the page to draw.
- `panel` and `auth` describe the shell around it: the brand, the menu and the user.
- `resource` describes the table and its forms.
- `records` holds one page of rows, and `can` says what the user may do with each row.

A renderer may also [draw the first page on the server](renderer-contract.md#render-on-the-server). The answer then holds the HTML beside the same data, and your script takes the page over in the browser.

## Why the server sends data

The server and the browser use the same description. For example, a field may only show when an order is shipped. The server sends this condition with the form, and the renderer checks it while the user types. When the form is saved, the server checks it again.

This also means that you may change how a field looks without touching its value, its validation or how it is saved.

The [contract](https://github.com/halogenhq/halogen/blob/main/contract/README.md) defines this data in JSON Schema. Every backend and every renderer is tested against it with the same cases, so a renderer works with each language that Halogen supports.

## Which page to read

These pages describe what the server sends and accepts:

| Page | Read it to |
|---|---|
| [Schema](schema.md) | Read a resource, its IDs and the conditions of its fields. |
| [Page Props](page-props.md) | Know what each page receives, and when each prop arrives. |
| [Records & Queries](records-and-queries.md) | Draw rows, and read or write the URL of a list. |
| [Routes](routes.md) | Find an endpoint, its answer and its limits. |
| [Broadcasts](broadcasts.md) | Keep a page up to date while others work. |
| [Catalog & Icons](catalog-and-icons.md) | Show translated text and icons. |
| [Assistant Protocol](assistant-protocol.md) | Stream an answer of the assistant. |

These pages describe the code that runs in the browser:

| Page | Read it to |
|---|---|
| [Renderer Contract](renderer-contract.md) | Know which files to build and what your renderer must do. |
| [Element Contract](element-contract.md) | Host custom elements, and load the modules of applications and plugins. |
| [JavaScript Packages](javascript-packages.md) | Use the logic that Halogen has written for you. |

## Building a renderer

You need an Inertia adapter for your framework. Everything that doesn't depend on a framework is in `@halogenhq/core`, such as validation, conditions, selections and drafts. Your renderer draws the result.

Most of these functions are [marked `@internal`](javascript-packages.md#internal), because only a renderer needs them. They may change in any release. Require one exact version of the package, as Halogen's own renderers do, and release your renderer again for the next one:

```sh
npm install --save-exact @halogenhq/core
```

Read the entry file of one of Halogen's own renderers beside these steps, such as the one for [React](https://github.com/halogenhq/halogen/blob/main/packages/react/src/app.tsx), [Vue](https://github.com/halogenhq/halogen/blob/main/packages/vue/src/app.ts) or [Svelte](https://github.com/halogenhq/halogen/blob/main/packages/svelte/src/app.ts).

### Starting the application

Call these functions before you create the Inertia application:

1. `trackVisits` follows the writes and reloads that are on their way, so they don't overtake each other.
2. `followPage` remembers the page shown, for the toasts that are drawn outside it.
3. `followSession` asks the user to log in again when their session has ended.
4. `followVersion` offers to reload the page when the server runs [another version](renderer-contract.md#when-the-server-is-updated).
5. `followGateway` treats the error page of a proxy as [no answer](renderer-contract.md#when-the-server-doesnt-answer).

Then give Inertia `visitOptions` as its default visit options, and `cspNonce` as its nonce. Listen to Inertia's `flash` event to show the [toasts](routes.md#flash-and-errors) in their order.

### Resolving a page

Inertia asks your renderer for a component by its name. Map each name in the `PageComponent` type to an import that loads on demand. If you type the map against that type, your build fails when a page is missing.

A name that doesn't start with `Halogen/` belongs to an application or a plugin. Look it up in the [registry](javascript-packages.md#registry).

Before the page is drawn, load the translated messages and the modules that the page uses. You may load them beside the page itself:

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

`keepPageIconNodes` stores the icons that came with the page. For a flash message or a JSON answer, use `keepIconNodes`.

Keep the panel's layout mounted when the user moves between its pages, so the sidebar doesn't lose its place. The login pages and the consent page of an AI client have a layout of their own.

### Connecting forms and lists

Core has a session for each part of a page that keeps state. All sessions work in the same way. This one reads the labels of the options that the filters of a list have chosen:

```ts
import { createFilterLabels } from '@halogenhq/core/filters'

const session = createFilterLabels({ filters, values, optionsUrl: '/admin/orders', t })
const unsubscribe = session.subscribe(draw)
const stop = session.start()

function draw() {
    const labels = session.getSnapshot()
    // Draw the filters with their labels.
}
```

`t` is the function that [translates a message](catalog-and-icons.md#showing-a-message). Create the session when the part appears, and follow these rules:

- Call `setOptions` with the latest options after each render.
- Draw from `getSnapshot`. It returns the same object until something changes.
- Call `stop` and `unsubscribe` when the part goes away. A session without a `start` method only needs the second one.

### Following a form

`createFormSession` keeps the values, validation, drafts, live updates, autosave and conflicts of a form:

```ts
import { createFormSession } from '@halogenhq/core/form-session'

const form = createFormSession({ components: resource.form.components, operation: 'edit', record, endpoint, t, notify })
```

`notify` receives a notification to show as a toast. A form without a subscriber sends no change and keeps no draft, so subscribe to it even if you read it elsewhere. It has no `start` method. [Forms](../customization/panel-controls.md#forms) lists its other options and how to change and save it.

### Following a list

Four sessions belong to a table. Three of them come from `@halogenhq/core/table`:

```ts
import { createListSession, createSelection } from '@halogenhq/core/table'

const list = createListSession({
    resource, query, records, searchCapped, t,
    base: '/admin/orders',
    hasDefaultView: false,
    queryProps: [],
    owner: { auth, panel },
})
const selection = createSelection({ query, rows: ['10320', '10321'], versions: recordVersions })

list.visit({ page: 2 })
list.sort('-placed_at')
selection.toggle('10320', true)
```

- `createListSession` turns the search, the filters, the order and the page into visits. Take `base` from `listUrl`. `queryProps` names other props that depend on the query. It has `start`.
- `createSelection` keeps the selected rows across pages, with their versions. `rows` holds the keys that may be selected on this page. `selectAll` selects every row that matches, and `clear` empties it.
- `createAllSummaries({ values: allSummaries, query })` asks for the totals of every row that matches. `shown` takes the same options and returns the totals, or `undefined` while they load. It has `start`.
- `createFilterLabels` is in the first sample above.

### Running actions

`createActionRun` runs the actions of a page and opens the modal of an action that needs one:

```ts
import { createActionModal, createActionRun } from '@halogenhq/core/action-run'

const runner = createActionRun({ slug: 'orders', resourceUrl: '/admin/orders', t, notify })

runner.run(action, '/admin/orders/10320/actions/mark-as-shipped', button, { key: '10320' })
```

The third argument is the button, which receives the focus again afterwards. The snapshot has the `opened` action, whether its modal is `open`, and the URL that is `running`. Call `setOpen(false)` to close the modal.

Some modals need data of the record. `createActionModal` reads it each time the modal opens. It takes the `resourceUrl`, the `action`, the `key`, `loads`, `open`, `t`, `notify`, and an `onFailed` function that closes the modal. It has `start`.

### Following notifications and other users

One connection serves the whole document, so create it once and share it:

```ts
import { createLiveRecord, createRealtime, createRecordPresence } from '@halogenhq/core/realtime'

const realtime = createRealtime({ notify })
await realtime.connect(panel.broadcasting)

const presence = createRecordPresence(realtime)
const leave = presence.join(panel.broadcasting, 'halogen.admin.orders.42')

const live = createLiveRecord(form)
const stop = live.follow('orders', presence.member)
```

- `connect` opens the connection. Call it after the first paint, and only if the panel has `broadcasting`.
- `createRecordPresence` says who else has the record open. `focus(fields, name)` tells the others which field this user is in.
- `createLiveRecord` merges what others save into the form. Its snapshot says who saved last, or is `null`.
- `createDatabaseNotifications({ panelPath, open, count, t, notify })` comes from `@halogenhq/core/database-notifications` and keeps the list behind the bell. It has `start`, and `mark`, `remove`, `markAllAsRead` and `clear` change the list.

### Drawing the schema

To draw a schema, choose a component by its `component` value and draw its children inside it. Add the [CSS hooks](../customization/design-tokens.md#css-hooks) to the elements they describe, because themes depend on them.

### Packaging the renderer

Build your entry, pages and shared code into one folder, and embed it in a package for the server. The [renderer contract](renderer-contract.md#bundle-files) lists the files. [Writing your own renderer](../customization/index.md#renderer-integration) shows the server's side.

The package also holds six templates. Commands such as `make:halogen-component` write files from them, and replace these placeholders:

| Template | Placeholders |
|---|---|
| `component.field`, `component.column`, `component.entry`, `page.custom` | `name` for the name of the component, and `kebab` for its file name. |
| `extensions.vite.config` | `entry`, `out_dir`, `file_name`, `external`, `build_script`, `watch_script` |
| `theme.css` | `stylesheet`, `build` |

A placeholder has two braces and a space on each side, as in `{{ name }}`.

## Testing a renderer [#frontend-conformance]

`@halogenhq/conformance` has the tests that every renderer must pass. They draw real pages with your components and check what a user would see. They run in Vitest with jsdom.

First write a `mount` function. It receives a scene and an HTML element. Draw the scene in the element with your own components, and return a function that removes it. Both may be asynchronous. `scenePage`, from `@halogenhq/conformance/scene`, gives the component, the URL and the props of the page that a scene stands on. Then pass `mount` to each suite:

```ts {title="src/corpus.test.ts"}
// @vitest-environment jsdom
import { runActions, runCorpus, runElements, runFields, runForms, runList, runTable } from '@halogenhq/conformance'
import pkg from '../package.json' with { type: 'json' }
import { mount } from './mount'

runCorpus({ mount, lucide: pkg.dependencies['lucide-react'] })
runElements({ mount })
runFields({ mount })
runForms({ mount })
runList({ mount })
runTable({ mount })
runActions({ mount })
```

`lucide` is the exact version of the icon package that your renderer uses, such as `lucide-react`, `@lucide/vue` or `@lucide/svelte`. It must be the one that the contract names. Run the file with this command:

```sh
npx vitest run src/corpus.test.ts
```

Each suite covers a part of the panel:

| Suite | Checks |
|---|---|
| `runCorpus` | Every built-in component draws in each of its states, with the right icons and CSS hooks. Layouts follow the width of their container. |
| `runElements` | Custom elements receive their properties, fields keep their labels, filters send their changes, layouts place their children and pages change the header. |
| `runFields`, `runSelects`, `runDates`, `runUploads`, `runItems` | Each kind of field shows its value, takes what the user types or picks, and sends it in the right form. |
| `runEditors` | The editors of Markdown, code and rich text write what the user types and what the toolbar changes. Images upload, and mentions, merge tags and custom blocks go in where the user is. |
| `runForms`, `runLayouts` | Fields hide and change as others do, errors get the focus, and tabs and wizard steps open in order. |
| `runList` | Sorting, search, filters, tabs and pages ask the server for the right props. The browser remembers the last query, and a list without records says why. Selected rows are kept, including the ones that a user leaves out of all rows. |
| `runTable`, `runFilters`, `runColumns` | Rows, groups, pages, summaries, the board and the phone's cards work, filters are filled and cleared, and cells can be edited. |
| `runEntries` | Each entry shows its value on a View page, and a lazy section shows a placeholder until its entries load. |
| `runManagers` | Each relation manager loads its table as its tab opens. A related record opens in a form, which asks before it drops a change, and is saved under its owner. |
| `runActivity` | A record's activity shows each field from its old value to its new one, hides a secret value, and restores the earlier values that the user picks. |
| `runActions` | A confirmed action runs once. Cancel gives the focus back. A modal reads its record again each time, and a link to an action opens the modal without running it. An action that requires a confirmation asks over its modal, and then runs once with what the user typed. |
| `runNetwork` | A dialog that the network dropped opens again from its button. |
| `runWidgets` | Figures, charts and the widgets over a list show their data and reload alone. |
| `runShell` | The sidebar, the top bar, the menus, the side panel and the notifications work with the mouse and the keyboard. The panel says when the browser is offline and when a visit fails. |
| `runPalette` | The command palette offers the pages, the actions and the user's last records, finds records on the server and opens what the user picks. |
| `runPages` | A record's page has its title, its tabs and links to the records beside it. A dashboard applies and resets its filters. The home without a dashboard and an error page lead the user on. A page that fails to draw keeps the panel around it. |
| `runAccounts` | The user logs in with a password, a passkey or another login, resets a password, confirms who they are, lets a client in, edits the profile, its AI access and its devices, and deletes the account. An idle login asks before it ends. A page with a form asks which value to keep when someone else saved first. |
| `runAssistant` | The assistant opens beside the page, shares what the user turns on, shows an answer as it comes and reads it out once. It asks before it writes, offers an undo and keeps the user's conversations. A screen that it builds draws its parts, on a page of its own and in the conversation. |
| `runDiscussions` | A record's discussion shows its messages and replies, posts what the user writes, finds the users to mention and keeps a message that the server refuses. A question to the assistant says who sees the answer before it posts. |

Replace navigation and network requests with stubs, and restore them after each test. The [React](https://github.com/halogenhq/halogen/blob/main/packages/react/src/test/mount-scene.tsx), [Vue](https://github.com/halogenhq/halogen/blob/main/packages/vue/src/test/mount-scene.ts) and [Svelte](https://github.com/halogenhq/halogen/blob/main/packages/svelte/src/test/mount-scene.ts) renderers have a complete `mount` function.

`runNetwork` also takes `network`, an object with an `isDown` flag. Mock the imports of your dialogs so that they fail while it is `true`. The three renderers show how in `src/conformance/network.test.ts`.

A mention menu opens only for what a person types, and a test's events don't count as that. Mock your menu's text field so that they do, as `src/conformance/discussions.test.ts` shows.

The suites can't tell you how the panel feels. When they pass, open a real panel and try a few things by hand: partial visits, a save that fails, the keyboard, a theme in light and dark mode, and the [accessibility checks](renderer-contract.md#accessibility).

### Testing the elements of a plugin

A plugin's custom elements don't need a panel for their tests. Pass them to `runPluginElements`:

```ts {title="src/elements.test.ts"}
// @vitest-environment jsdom
import { runPluginElements } from '@halogenhq/conformance/plugin'

runPluginElements({
    load: () => import('./elements'),
    cases: [
        {
            name: 'sends the units as a number',
            kind: 'field',
            component: 'StockStepper',
            label: 'Stock',
            props: { value: 10 },
            input: { value: '15', detail: 15 },
        },
    ],
})
```

`load` imports the module that registers the elements. Every case has a `name`, a `kind`, the `component` that the server names, and the `props` that the panel would set. These keys describe what you expect:

| Key | Kinds | Meaning |
|---|---|---|
| `expect` | All | What the element shows, such as a text or a role. |
| `label` | Field, filter | The label beside the control. The test finds the control by it. |
| `helperText` | Field | The text that `describedBy` leads to. |
| `input` | Field, filter | A `value` to type, and the `detail` that the element must send. |
| `children` | Layout | The texts to put in its slots. |
| `layout` | Page | The title and breadcrumbs that the element must send. |

The kinds are `field`, `filter`, `layout`, `page`, `column`, `entry`, `widget` and `hook`. Each case also fails when the element writes an error to the console or has an accessibility problem.
