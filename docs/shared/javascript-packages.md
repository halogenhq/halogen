---
title: JavaScript Packages
description: Use the types and functions of Halogen's npm packages, for requests, records, numbers, dates and the registry.
type: reference
related:
  - shared/element-contract
  - shared/renderer-contract
  - customization/custom-components
  - customization/panel-controls
---

## Introduction

You need Halogen's npm packages when you write a component, a page, a plugin or a renderer:

| Package | Holds |
|---|---|
| `@halogenhq/core` | Types and logic that work with any framework. This page describes it. |
| `@halogenhq/react`, `@halogenhq/vue`, `@halogenhq/svelte` | The [controls and hooks](../customization/panel-controls.md) that the panel itself uses. Install the one of your panel's renderer. |
| `@halogenhq/conformance` | [Tests](index.md#frontend-conformance) for a renderer or for the elements of a plugin. |

Use the same release as your Halogen server. If you build an [asset module](element-contract.md#asset-module-contract), leave the imports of the [import map](renderer-contract.md#the-import-map) out of the build. The panel gives your module its own copy of them. Build everything else into your module. For example, `@halogenhq/core` is in the map, but `@halogenhq/core/formatted-date` isn't.

## The core package [#core]

`@halogenhq/core` never imports a UI framework. Its [main entry](https://github.com/halogenhq/halogen/blob/main/packages/core/src/index.ts) holds what most components need. Other features have [an entry of their own](#other-entries), so a page only loads what it uses.

### What you may rely on [#internal]

The package also holds the code that only a renderer runs. This code is marked `@internal`, and it may change or go in any release. Your editor shows the mark when you point at a name of the main entry.

Everything else follows the [support policy](../prologue/support-policy.md#additions). You find it in these entries:

| Entry | What you may rely on |
|---|---|
| `@halogenhq/core` | The types of the contract, and each export without `@internal` |
| `@halogenhq/core/registry` | The functions that [register your code](#registry) |
| `@halogenhq/core/formatted-date`, `@halogenhq/core/formatted-value` | [`formatDate`](#numbers-and-dates), `formatValue`, `replaceValues` and their types |
| `@halogenhq/core/upload` | `uploadError`, which reads why the server refused a [file](routes.md) |
| `@halogenhq/core/assistant` | The functions for a [conversation](assistant-protocol.md#using-core) |
| `@halogenhq/core/realtime`, `@halogenhq/core/collaboration` | The functions for [broadcasts](broadcasts.md) |
| `@halogenhq/core/lang/en.json`, `@halogenhq/core/lang/vi.json` | The keys of the [messages](catalog-and-icons.md). Their words may change |
| `@halogenhq/core/plugin.css` | The Tailwind classes for the [stylesheet of a plugin](../plugins/build-a-plugin.md#styling-the-plugin) |

The packages of the renderers, such as `@halogenhq/react`, have no internal exports. You may rely on all of them.

### Types

There is a type for everything that the server sends, such as `ResourceRecord` and `Notification`. They are generated from the [contract](schema.md). `VERSION` is the version of the schema, and `LUCIDE_VERSION` the release of the icons.

The props of your own components have types too:

| Type | For |
|---|---|
| `CustomFieldProps<P, V>` | A field. `P` is its props, and `V` its value. |
| `CustomColumnProps<P, V>`, `CustomEntryProps<P, V>` | A column and an entry. |
| `CustomFilterProps<P>` | A filter. |
| `CustomLayoutProps<P>` | A layout. |
| `CustomWidgetProps<P>` | A widget. |
| `CustomPageProps<P>` | A page. |
| `RenderHookProps<P>` | A render hook. |

You may [generate `P` and `V`](../customization/custom-components.md#draw) from the JSON Schema beside the component, using the script that `make:halogen-component` writes:

```sh
npm run types:halogen
```

The script runs `json2ts`, from the package `json-schema-to-typescript`. Without `--unreachableDefinitions`, the type of the value is missing. The value may always be `null`, so check for it. For a custom element, use the matching type, such as `HalogenFieldElement`.

### Typing Inertia's props [#inertias-page-types]

Inertia doesn't know the props that every page of the panel has. Tell it once, and `usePage` has the right types everywhere:

```ts {title="resources/js/global.d.ts"}
import type { Flash, LayoutProps, SharedProps } from '@halogenhq/core'
import type { PageProps } from '@inertiajs/core'

declare module '@inertiajs/core' {
    interface InertiaConfig {
        flashDataType: Flash
        sharedPageProps: SharedProps & PageProps
        layoutProps: LayoutProps
    }
}
```

### Sending requests

To read JSON from the server, use `requestJson`. It sends the session and the CSRF token, and keeps the icons of the answer. If the request fails, the promise is rejected, and these functions read the error:

```ts
import {
    endSession,
    errorMessage,
    fieldErrors,
    isConfirmationRequired,
    isUnauthenticated,
    requestJson,
} from '@halogenhq/core'

try {
    await requestJson({ method: 'post', url: '/admin/stock/42', data: { units: 12 } })
} catch (failure) {
    if (isUnauthenticated(failure)) {
        endSession()
    } else if (isConfirmationRequired(failure)) {
        router.visit(`${panel.path}/confirm-password`)
    } else {
        showErrors(fieldErrors(failure) ?? {}, errorMessage(failure))
    }
}
```

- `isUnauthenticated` is true after a `401`, when the session has ended. `endSession` then asks the user to log in.
- `isConfirmationRequired` is true after a `423`, when the user must confirm who they are. A `423` with `Retry-After` only means that another request is running.
- `fieldErrors` returns the first message of each field after a `422`, such as `{ units: 'The units must be at least 0.' }`. After any other error, it returns `undefined`.
- `errorMessage` returns the message of the server, or `undefined` if there is none for the user.

If you send visits with Inertia's router, the [renderer contract](renderer-contract.md#requests) shows how to keep them in order. `isWriting()` and `isVisiting()` say what is on its way, and `subscribeToVisits` tells you when this changes.

### Keeping a draft when the session ends

If your component holds unsaved work, call `holdUnsavedForm`. The panel then stays on the page when the session ends, and asks the user to log in in another tab. Call the function that it returns when the work is saved:

```ts
import { holdUnsavedForm } from '@halogenhq/core'

const release = holdUnsavedForm()
// After the save:
release()
```

A form of the panel does this by itself. If you handle a `401` on your own, call `endSession` for the same behavior.

### Remembering a choice in the browser

Several people may use the same browser, and one person may work in several tenants. `userStorageKey` makes a key that belongs to one user in one tenant. Pass it to `readJson`, `writeJson` and `removeStorage`. These don't fail when the browser has no storage. `storageOwnerKey` returns the owner's part of the key.

`forgetUserStorage` clears what the panel keeps in this browser, for every user and every tenant. Only the setting for shortcuts of a single key stays.

The panel also remembers the last search and filters of a list. `rememberQuery` stores them, `rememberedQuery` reads them, and `rememberedUrl` adds them to a link. `subscribeToRememberedQueries` tells you when they change.

### Showing records and links

These functions read a record as the panel does:

```ts
import { cellState, recordKey, recordTitle } from '@halogenhq/core'

recordTitle(resource, record) // Order 10320
recordKey(resource, record) // '10320'
cellState(record, 'status') // { tooltip: 'Paid by card' }
```

`recordTitle` takes `$title`, or else the attribute that the resource uses as its title, or else the key. `cellState` returns `undefined` when the server gave the cell nothing.

These functions work with text and links:

```ts
import { initials, isPanelUrl, isSafeUrl, limitWords, pathOf, resolveUrl, splitList } from '@halogenhq/core'

initials('Olivia Martin') // OM
limitWords('Leave it at the back door', 3) // { text: 'Leave it at…', cut: true }
splitList('red, blue,', ',') // ['red', 'blue']

isSafeUrl('javascript:alert(1)') // false
isPanelUrl('/admin/orders', '/admin') // true
resolveUrl('/admin/orders').origin // https://shop.example.com
pathOf('https://shop.example.com/admin/orders?tab=paid') // /admin/orders?tab=paid
```

`pageAddress()` returns the address of the page. These functions cover the rest:

- `isColor(value)` says whether a text is a color of the panel. `colorClass(color)` returns its class, and `chartColor(color)` its value for a chart.
- `iconNode(name)` returns the [drawing](catalog-and-icons.md#icons) of an icon.
- `translator(props)` returns the function that [translates a message](catalog-and-icons.md#showing-a-message).
- `openDatabaseNotifications()` opens the list of notifications.

If your component listens to [broadcasts](broadcasts.md) itself, `RECORDS_CHANGED` and `COLLABORATION_UPDATED` are the names of two events.

### Numbers and dates [#numbers-and-dates]

Write a number with the settings of the panel and not those of the browser, so it looks the same everywhere:

```ts
import { formatNumber } from '@halogenhq/core'

formatNumber('1250.5', { locale: panel.formattingLocale, currency: 'EUR' }) // €1,250.50
```

`formatNumber` accepts these options:

| Option | Does |
|---|---|
| `locale` | The language to write it in. This one is required. |
| `currency` | Shows an amount of money, such as `EUR`. |
| `decimalPlaces` | Always shows this many decimals. |
| `divideBy` | Divides the number first, for example by 1000 to show grams in kilograms. |
| `minorUnits` | Reads an amount stored in cents, or in the smallest unit of its currency. |
| `compact` | Shortens it, as in 1.2K. |

If the value isn't a number, it returns `null`. Pass a large or exact decimal as text, because a JavaScript number may already have lost digits. The result is still rounded to the decimals that it shows. `divideBy` is exact for 10, 100 and other powers of ten.

`formatMoney` and `parseMoney` write and read an amount that a user types. `formatPattern` puts text into a pattern, such as a phone number. `formatKilobytes` writes the size of a file.

For dates, use `formatDate` from its own entry:

```ts
import { formatDate } from '@halogenhq/core/formatted-date'

formatDate(order.placed_at, {
    format: 'since',
    locale: panel.formattingLocale,
    timeZone: panel.timezone,
})?.text // 2 hours ago
```

`format` is `date`, `dateTime`, `time` or `since`. You may set `dateStyle` and `timeStyle` to `short`, `medium`, `long` or `full`. The default date is `medium` and the default time `short`. For `since`, `now` sets the moment to count from. A moment more than 30 days away gives its day instead, such as `Nov 11`.

The answer also has `machine`, for the `dateTime` attribute of a `<time>` element, and `full`, for its title. If the text isn't a date, you receive `null`.

A widget may receive values with their format from the server. `formatValue` and `replaceValues` from `@halogenhq/core/formatted-value` write those.

### Registering components [#registry]

`@halogenhq/core/registry` connects the names on the server to your code. Call its functions in your [asset module](element-contract.md#asset-module-contract):

```ts {title="resources/js/halogen/extensions.ts"}
import {
    registerHalogenComponent,
    registerHalogenEditorExtensions,
    registerHalogenElement,
    registerHalogenIcon,
    registerHalogenPage,
} from '@halogenhq/core/registry'

registerHalogenComponent('MapPicker', () => import('./map-picker'))
registerHalogenPage('StockReport', () => import('./stock-report'))
registerHalogenElement('StarRating', 'shop-star-rating', () => import('./star-rating'))
registerHalogenIcon('parcel', [['path', { d: 'M3 7h18v13H3z' }], ['path', { d: 'M3 7l3-4h12l3 4' }]])
registerHalogenEditorExtensions('callout', () => import('./callout'))
```

The first argument is always the name on the server. The rest depends on what you register:

- **A component or a page.** A function that loads the module. Its default export is a component of the renderer's framework. For a `.vue` or `.svelte` file, write the ending in the import, as in `import('./map-picker.vue')`.
- **An element.** The tag of the [custom element](element-contract.md#registering-an-element), and a function that loads the module that defines it.
- **An icon.** The drawing itself, as a list of SVG elements in a box of 24 by 24. The server names this one as `custom:parcel`.
- **Extensions of the [rich editor](../forms/rich-editor.md).** A function that loads the module. Its default export is a list of TipTap extensions.

A name can only be registered once. The name of a component, page or element can't be a built-in one or start with `Halogen/`.

Only a renderer reads them, with `registeredComponent`, `registeredElement`, `registeredPage`, `registeredIcon` and `registeredEditorExtensions`. Load the [modules](element-contract.md#asset-module-contract) first. Before you create an element, wait for `defineHalogenElement`, which returns its tag once the browser knows it.

### Other entries

The other entries hold what a [renderer](index.md) draws a panel with. They are `@internal` as a whole:

| Area | Entries |
|---|---|
| Forms | `form-session`, `form-layout`, `form-control`, `list-fields`, `choices`, `number-input`, `phone`, `tags`, `codes`, `date-time`, `content-locales`, `image`, `icon-grid`, `markdown`, `markdown-edit`, `rich-content`, `rich-editor`, `rich-editor-collaboration`, `stepper` |
| Lists | `table`, `rows`, `filters`, `date-filter`, `query-builder`, `board`, `calendar`, `record-summaries`, `sortable`, `tree-sortable`, `progress`, `sparkline` |
| Actions | `action-items`, `action-link`, `action-run`, `password-confirmation`, `record-modal`, `import` |
| Layout | `grid`, `fit`, `dashboard-layout`, `heading`, `page-cards`, `chart`, `chart-shape`, `chart-layout`, `side-panel`, `screens`, `error-page` |
| The panel | `activity`, `ai-access`, `assistant-context`, `database-notifications`, `discussions`, `files`, `idle`, `mcp-screen`, `multi-factor-authentication`, `tenant-menu` |
| Styles | `tokens.css`, `preset.css`, `controls.css`, `fonts.css` |
