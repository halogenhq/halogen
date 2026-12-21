---
title: "@halogenhq/core"
description: Find the shared JavaScript types and functions for custom components, asset modules, server requests, browser storage and renderer startup.
type: reference
related:
  - shared/javascript-react
  - shared/asset-module-contract
  - shared/write-a-renderer
  - shared/element-contract
---

Use `@halogenhq/core` for the [contract types](schema.md) and browser functions shared by Halogen's renderers. Import the entry that owns each feature.

| Import from | When you need |
|---|---|
| `@halogenhq/core` | Wire types, component props, requests, formatting, storage and the renderer's shared functions |
| [`@halogenhq/core/registry`](#registry-entry) | To register or look up components in an [asset module](asset-module-contract.md) |
| [Feature entries](#feature-entries) | The logic of one page or control |
| [CSS and catalog entries](#css-and-catalog-entries) | Styles, fonts, English and Vietnamese messages |

## Contract and component types

The package's root exports the types generated from `contract/v1/*.schema.json`: `Resource`, `Form`, `Table`, `Expr`, `ResourceRecord`, `SharedProps`, `Flash`, the props of each [page](pages.md) and the bodies of each [JSON endpoint](routes.md). `VERSION` names the schema's version and `LUCIDE_VERSION` the icons' release.

A form's `Component` can come from an application or a plugin. Call `isBuiltin(component)` before you switch on `component.component`, to narrow the type to the built-ins, and `isBuiltinColumn(column)` for a table's column.

| Type | What your code receives |
|---|---|
| `FieldProps<C>` | The schema as `component`, `value`, `onChange`, `id`, `disabled` and optional `onBlur`, `ariaDescribedBy` and `error` |
| `CustomFieldProps<P, V>` | A field's props with a typed schema, value and change callback, and the field's `options` |
| `FieldOptions` | `search(text)` and `labels(values)`, each resolving to the `SelectOption`s that the field's options route answers |
| `CustomColumnProps<P, V>` | `column`, `value` and `record` |
| `CustomEntryProps<P, V>` | `component` and `value` |
| `CustomFilterProps<P>` | `filter`, `value`, `onChange` and `labelId`. Pass `undefined` to clear the filter. |
| `CustomLayoutProps<P, S>` | `component` and an ordered list of child `slots` of type `S` |
| `CustomWidgetProps<P>` | `widget` and its `data` |
| `RenderHookProps<P>` | `props` and an optional `recordKey` for a row's hook |
| `CustomPageProps<P>` | The shared props, `title`, `props`, `headerActions` and an optional nullable `maxContentWidth` |
| `LayoutProps<Node>` | `title` and optional `heading`, `description`, `breadcrumbs`, `actions`, `headerFilters` and nullable `maxContentWidth` |
| `BreadcrumbItem` | `title` and an optional `href` |
| `WithOnceProps<P, K>` | The page's props `P`, with the once props that `K` names present and not null |

For a [custom component](../extending/custom-components.md#draw), give the props type generated from its `.schema.json` as `P`. The schema around it keeps its wire type. Generate `V` from the value's definition under `$defs` with json-schema-to-typescript's `--unreachableDefinitions`.

A field, column or entry receives `V | null` as its value, and a field's `onChange` takes the same type. Without `V`, a field takes any form value, and a column or entry receives `unknown`.

A `ResourceRecord` holds the record's columns as `unknown`. Beside them, the server can add `$title`, the title that the resource words for the record, `$cells`, what the columns' callbacks give each cell, and `$maxValues`, the number that fills each progress bar whose maximum is the record's own. Read them with `recordTitle(resource, record)`, `cellState(record, name)` and, from `@halogenhq/core/progress`, `ownMaxValue(record, name)`.

## Inertia's page types

When your application reads the page through an adapter's `usePage`, declare Inertia's configuration once in your application. The renderer's own declaration applies to its sources alone.

```ts {title="resources/js/global.d.ts"}
import type { Flash, LayoutProps, SharedProps } from '@halogenhq/core';
import type { PageProps } from '@inertiajs/core';

declare module '@inertiajs/core' {
    export interface InertiaConfig {
        flashDataType: Flash;
        sharedPageProps: SharedProps & PageProps;
        layoutProps: LayoutProps;
    }
}
```

The intersection with `PageProps` gives the index signature that the generated `SharedProps` interface lacks.

## Follow visits and the page

Importing core registers no listener. In a renderer, call these functions before `createInertiaApp`, so that the first `navigate` event reaches core, and call the first two in your test setup too.

```ts {title="vitest.setup.ts"}
import { followPage, trackVisits } from '@halogenhq/core';

trackVisits();
followPage();
```

| Function | Events and consumers |
|---|---|
| `trackVisits()` | Counts the router's visits from `start` to `finish`, for the functions below |
| `followPage()` | Reads the shared props on `navigate` for `toastTranslator`, `toastPanelPath` and `toastPlacement` |
| `followSession(toasts)` | Answers the `401` of an [ended session](#an-ended-session) |

Each function returns a callback that stops its listeners, and a second call while they listen returns the same callback. Without tracking, a write has no visits in flight to wait for. Without the page's props, the toaster lacks the panel's path and shows catalog keys.

### The visits that save the session

Pass core's `visitOptions` to `createInertiaApp`, as Inertia's [global visit options](https://laravel.com/inertia/docs/v3/the-basics/manual-visits).

```tsx {title="app.tsx"}
import { visitOptions } from '@halogenhq/core';

void createInertiaApp({
    defaults: { visitOptions },
});
```

It sends `X-Halogen-Save-Session: true` with each write, and with each visit that asks for part of the page unless the visit is async. The server [saves the session](renderer-contract.md#requests) for those requests, which extends it and gives the page its toasts.

A reload that your component sends by itself, such as on a timer, is async, or a page that nobody looks at stays logged in. `router.reload` is. With `router.visit` and `router.get`, set `async: true`.

### The order of visits

The server runs the panel's reads side by side. A write goes after the visit in flight, and a reload of the page's props never lands after a write that it didn't see.

| Function | Use |
|---|---|
| `afterVisits()` | Before a write. Resolves once no write and no visit to another page is in flight, for one caller at a time. |
| `afterWrites()` | Before a reload of the page's props. Resolves once no write is in flight. |
| `yieldToWrites(options)` | For a reload that your code asks for again, such as a poll. Takes the reload's options, and cancels it when a write starts. |
| `isWriting()`, `isVisiting()` | Whether a write is in flight, or any visit other than an async read |
| `subscribeToVisits(listener)` | Calls the listener when either changes, and returns a function that stops it |

### An ended session

Once the session has ended, the server answers a write, and what the page sends by itself, with a [`401`](renderer-contract.md#requests). Give `followSession` your toaster, and tell core which forms aren't saved.

```ts {title="app.tsx"}
import { followSession } from '@halogenhq/core';

followSession({ show: toast, dismiss: dismissToast });
```

`show` takes a notification with an `id`, and puts it in place of the toast that shows under that `id`. `dismiss` takes the `id`.

| Function | Use |
|---|---|
| `holdUnsavedForm()` | Call it when a form's values stop being saved, and the function it returns once they are, or the form goes |
| `endSession()` | Call it for a `401` of your own `requestJson`. The form session and `uploadFile` do. |

While a form is held, the page stays under one toast, whose link opens the login in another tab. A poll doesn't show the toast again after the user dismissed it, and a write does. It goes once a visit succeeds. Without a held form, core visits the page's own URL, which the server sends to the login page.

## Request JSON

`requestJson<T>(config)` sends a request through Inertia's client, with its XSRF token and the application's request handlers, and returns the parsed answer. `config` takes the client's `method`, `url`, `params`, `data`, `headers`, `signal` and `onUploadProgress`. An object in `data` goes as JSON and a `FormData` as multipart, and an empty answer returns `undefined`. The request goes out at once, beside any visit.

```ts {title="resources/js/halogen/low-stock.ts"}
import { requestJson } from '@halogenhq/core';

export function lowStock(url: string, signal: AbortSignal): Promise<{ count: number }> {
    return requestJson<{ count: number }>({ method: 'get', url, signal });
}
```

A refusal rejects with Inertia's `HttpResponseError`, which these functions read. The first two return `undefined` when the answer holds neither.

| Function | Returns |
|---|---|
| `errorMessage(failure)` | The answer's `message`, such as a policy's refusal. A `401`'s isn't worded for the user, so it returns `undefined`. |
| `fieldErrors(failure)` | The first message of each field of a `422`, by the field's path |
| `isUnauthenticated(failure)` | Whether the answer is a `401`, for [`endSession`](#an-ended-session) |
| `isConfirmationRequired(failure)` | Whether the answer is the `423` of a missing confirmation, after which a page visits its `confirmUrl` |

## Registry entry

The registration functions come from `@halogenhq/core/registry`. A `Loader<C>` returns a promise for a module whose default export is `C`.

| Register | Look up | Purpose |
|---|---|---|
| `registerHalogenComponent(name, load)` | `registeredComponent` | A field, column, entry, filter, layout, widget or render hook |
| `registerHalogenPage(name, load)` | `registeredPage` | An application's page |
| `registerHalogenElement(name, tag, load)` | `registeredElement` | A [custom element](element-contract.md) with a module that defines its tag |
| `registerHalogenIcon(name, iconNode)` | `registeredIcon` | A custom icon that only the browser names: an `IconNode` array of SVG tags paired with their attributes |
| `registerHalogenEditorExtensions(name, load)` | `registeredEditorExtensions` | A rich editor plugin's list of extensions |

Components, pages and elements share one namespace, and a registration throws an error that names the conflict. Choose a name outside the built-in components, columns and filters, with your own prefix in place of `Halogen/`. When another module registered the name, remove the duplicate, or rename the component in both its declaration and its registration. Icons and editor extensions each have a namespace of their own.

A renderer loads the [asset modules](asset-module-contract.md#loading-and-versions) of `panel.assetModules` with these functions:

| Function | Returns |
|---|---|
| `modulesOf(page)` | The modules that a page needs, from its `panel.assetModules` and `panel.renderHooks`: each that lists nothing, and each that lists the page's component or a component that it shows |
| `loadAssetModules(modules)` | A promise that resolves once each module has loaded and linked its stylesheets. It imports a module once, and links its stylesheets before the `halogen-module-stylesheets` meta, or at the end of `<head>` without one. A module that fails is recorded, and a stylesheet that fails is logged. |
| `moduleLoading(name, modules)` | The load of the module that lists `name` and hasn't loaded yet, the same promise on every call, or `undefined`. A renderer suspends on it when a partial reload or a deferred prop brings a component that the page didn't show. |
| `defineHalogenElement(name)` | A promise of the tag once its module defines it, or of `undefined` when it fails |
| `describeMissing(t, name, modules, isBroken?)` | The translated message that a user sees when a component can't load. `isBroken` means that the component's own code failed. |

## Functions for your components

| Root exports | Purpose |
|---|---|
| `translator`, `Translator`, `MessageKey`, `localeName` | Translate with the [page's messages](#the-pages-messages), replace values, select plurals and show a locale's own name |
| `iconNode(name)` | Read the [drawing](icons.md#drawings) that a response brought for an icon, a Lucide name or an icon set's `custom:` one, or `undefined` |
| [`formatNumber`](#numbers-and-dates) | Write a number or an amount of money as the panel's columns do |
| `limitWords`, `splitList` | Limit text at a word boundary, or split it into trimmed items |
| `initials` | Read the first letters of a name's first two words, for an avatar without a picture |
| [`colorClass`](#color-classes), `isColor`, `chartColor` | Select classes by a color's role, check a schema's color, or color a chart's mark |
| `cspNonce` | Read the request's nonce for scripts and styles that the browser creates |
| `pageAddress()`, `resolveUrl(url)` | Read the page's address, and resolve a URL against it, in the browser and while a server renders the page |
| `isSafeUrl(url)` | Check that a URL resolves to `http:`, `https:`, `mailto:` or `tel:` |
| `isPanelUrl(url, panelPath)` | Check that a URL leads to a page of the panel at `panelPath`, which an Inertia visit can open |
| `pathOf(url)` | Read a URL's path and query without its origin |
| `openDatabaseNotifications` | Open the notifications' drawer on a panel that has it |
| `RECORDS_CHANGED`, `COLLABORATION_UPDATED` | Name the events of a [record's writes](broadcasts.md) and of a shared document |
| `HALOGEN_CHANGE`, `HALOGEN_LAYOUT`, `layoutSlot` | Name a custom element's events and a child's slot |

### The page's messages

Call `translator(props)` to read the page's merged [messages](catalog.md#the-catalogs-module). The function uses `panel.locale` for plurals and `panel.catalogUrl` for the active catalog, including application overrides. In React, `useTranslator()` returns the same function.

```ts {title="resources/js/halogen/confirm-sale.ts"}
import { translator, type SharedProps } from '@halogenhq/core';

export function confirmSale(props: SharedProps): boolean {
    return window.confirm(translator(props)('actions.modal.confirmation'));
}
```

The renderer loads the module before your component renders, so `t` answers at once. These functions are for a renderer, and for a test of your component:

| Function | Use |
|---|---|
| `loadCatalog(url)` | Loads the messages at a `catalogUrl` once. Resolves when `translator` can read them, and rejects when the module fails to load. |
| `registerCatalog(url, messages)` | Gives the messages at a URL without a server |
| `directionOf(t)` | The direction that the messages are written in, `ltr` or `rtl` |

### Numbers, dates, sizes and lengths of time [#numbers-and-dates]

Each function takes the value and one object of options, and returns `null` for a value that it can't read. `formatNumber` comes from the root. `formatDate` comes from `@halogenhq/core/formatted-date`, and `formatValue` and `replaceValues`, which only a stat uses, from `@halogenhq/core/formatted-value`. Those two entries load with the parts of a page that show a date or a stat, not with every page. To write as the panel's columns and stats do, pass the shared props' `panel.formattingLocale` as `locale` and `panel.timezone` as `timeZone`.

```ts {title="resources/js/halogen/order-summary.ts"}
import { formatNumber, type Panel } from '@halogenhq/core';
import { formatDate } from '@halogenhq/core/formatted-date';
import { formatValue } from '@halogenhq/core/formatted-value';

export function orderSummary(total: string, placedAt: string, bytes: number, panel: Panel) {
    const locale = panel.formattingLocale;
    return {
        total: formatNumber(total, { locale, currency: 'USD' }),
        placed: formatDate(placedAt, { format: 'dateTime', locale, timeZone: panel.timezone }),
        invoice: formatValue(bytes, { type: 'bytes' }, { locale }),
    };
}
```

| Function | Options | Returns |
|---|---|---|
| `formatNumber(value, options)` | `locale`, and the schema's optional `currency`, `decimalPlaces`, `divideBy` and `compact` | The text. A decimal string keeps every digit. |
| `formatDate(value, options)` | `format` (`date`, `dateTime`, `time` or `since`), and optional `locale`, `timeZone`, `dateStyle`, `timeStyle` and `now` | `text`, `machine` for a `<time>`'s `datetime`, and `full` for its title |
| `formatValue(value, format, options)` | The contract's `ValueFormat`, a `moment` with its `format`, `bytes` or `duration`, then `locale` and optional `timeZone` and `now` | The text: a moment as `formatDate` writes it, a count of bytes in the largest unit of 1,000 that keeps it at one or more, and a count of seconds in its largest unit and the one below it |
| `replaceValues(text, values, options)` | A stat's `descriptionValues`, by name, and the options of `formatValue` | The text with each `:name` that `values` has written in place, and any other `:name` as it is |

`formatDate` reads a timestamp, a calendar date such as `2026-03-04`, a wall time such as `2026-03-04T09:30:00` and a time of day such as `18:30:00` or `18:30`. Without `locale` and `timeZone`, it follows the browser. A calendar date, a wall time and a time of day show the day and the time they name in every time zone. A time of day shows its time in every format, `since` included, with its seconds from a `timeStyle` of `medium` on.

### Color classes

`colorClass(color, role)` returns the classes that draw a schema's color in one role. It takes a built-in color, or a `custom:<name>` that the panel registers.

| Role | Draws |
|---|---|
| `text`, `solidText` | Text in the readable tone, or an icon in the solid |
| `subtle`, `tint` | The subtle fill with its text, or the fill alone |
| `surface` | A tinted surface with its boundary and text, such as a banner's |
| `solid`, `outline` | A filled or an outlined control with its hover |
| `pressed`, `checked`, `unchecked` | A toggle or a switch in that state |
| `chart` | The CSS color of a chart's mark rather than a class |

The classes read the element's [`--tone` variables](design-tokens.md#color-tones), so give an element one color. `tokens.css` sets them for the built-in colors, and the panel's stylesheet for the registered ones.

## Browser storage and drafts

`userStorageKey(name, owner, path)` scopes a preference to a user, a tenant and a path, with the page's shared props as `owner`. `storageOwnerKey(owner)` serves a stored object that carries its own owner.

| Root export | Behavior |
|---|---|
| `writeJson(key, value)` | Stores the value's JSON, with quotes around a string |
| `readJson<T>(key)` | Parses the stored JSON. Missing, inaccessible or malformed data returns `null`, and the type argument doesn't validate the shape. |
| `writeJson(key, text, 'text')`, `readJson(key, 'text')` | Keep a query string, an identifier or a flag as plain text, leading zeros included |
| `removeStorage(key)` | Removes one value |
| `forgetUserStorage()` | Clears the `halogen:` keys on logout, except `SINGLE_KEYS`, the browser's preference of single-key shortcuts |

Storage can refuse a write, so keep the current value in your component, which then lasts through the visit.

Drafts use Inertia's remembered history state. Pass `formDraftKey(slug, key?)` as the form session's `draftKey`, and it remembers the unsaved values half a second after the last change, before a visit and when the page becomes hidden. `restoreDraft` reads them and checks the record's version, and `rememberDraft(key, fields, null, version)` forgets them. A discussion's draft takes `discussionDraftKey(url)` from `@halogenhq/core/discussions`.

## The renderer's kit

`isObject` narrows a JSON value to an object, without lists and `null`. `sameJson` compares serialized values, so the properties' order matters. `isBlankText`, `trim` and `trimEnd` follow Unicode's `White_Space` property.

`formatPattern` applies a text mask. `parseMoney` reads a mask's fixed separators, and `formatMoney` groups the digits at its precision. Keep exact strings of digits as they are between them, since converting `9007199254740993` to a JavaScript number loses its last digit.

The root also exports the components' guards, `placement`, `unreachable`, `fieldState`, helpers of forms and records, navigation, cache tags and the tables' layouts. `readLayout` checks a saved layout against its columns, and `writeJson` stores it.

`placeOf(page)` returns the page's `Place`: its `component` and the `resource` slug of its props, if any. `renderHooksAt(hooks, place)` returns the render hooks' components that the place shows, by each hook's `pages` and `resources`, as `modulesOf` reads them.

`fieldOptions(optionsUrl, path)` gives a custom field its `options`, for the field at `path` in the form's schema, such as `speakers.topics` in a repeater's items, under the form's `optionsUrl`. `search(text)` sends `GET {optionsUrl}/fields/{path}/options?search={text}`, without `search` for empty text, and `labels(values)` sends `?values[]=` for each value, or nothing for none. Keep one object for each URL and path, so that the field's component or element receives the same one on every render.

`watchSlowVisits(onSlow, delay?)` calls `onSlow(true)` once a visit to another path takes 300 milliseconds, or the delay that you give. It calls `onSlow(false)` when the visit finishes, and follows a visit that supersedes it. It skips prefetches, partial reloads, async visits, instant visits and writes. The function that it returns stops it.

## Feature entries

Import these subpaths of `@halogenhq/core` with the feature that needs them.

| Entry | Purpose |
|---|---|
| `./form-session` | Run a form's values, validation, live updates, drafts, autosave, conflicts and save with `createFormSession` |
| `./realtime` | Connect a panel that broadcasts with `createRealtime`, follow who has a record open with `createRecordPresence`, and merge what others save into its form with `createLiveRecord` |
| `./grid` | Turn a schema's responsive columns and spans into grid classes with `gridColumns`, `tracks` and `gridItem`, and lay out choices with `choiceLayout` |
| `./date-time` | Convert a date and time picker's value between the wire and the panel's time zone with `partsOf` and `wireOf`, and list its `steppedTimes` |
| `./number-input` | Read plain digits with `readNumber(text)`, or localized input with `readNumber(text, locale, currency?)`, and show values with `numberInputText` and `currencyAffix` |
| `./upload`, `./image` | Queue [uploads](uploads.md) and prepare images |
| `./rich-content`, `./collaboration` | Handle mentions, custom blocks, Markdown images and shared documents |
| `./markdown` | Render a field's Markdown or HTML with `renderMarkdown`, and an answer of the assistant with `renderAnswer`, both sanitized |
| `./content-locales` | Point an address at another content locale with `addressInLocale`, and read which locale gave a translatable value with `fallbackLocale` |
| `./database-notifications` | Run the notifications' drawer with `createDatabaseNotifications` |
| `./discussions` | Read threads, mentions, unread state and draft keys |
| `./assistant`, `./assistant-context` | Hold a conversation with the panel's [assistant](assistant-protocol.md) with `createConversation`, and offer what a page shares with a message with `offerContext` |
| `./screens` | Load the data of a part of a screen that the assistant composed with `screenPartData` |
| `./side-panel` | Size the side panel beside the page with the `sidePanelHandle` primitive |
| `./multi-factor-authentication` | Check `isPasskeySupported` and `isConditionalMediationAvailable`, run a passkey's ceremony with `createPasskey` or `getPasskey`, and draw an authenticator app's set-up with `qrCode` |
| `./chart` | Write a bucket's label with `formatBucket(label, { interval, locale, timeZone })` and a comparison with `comparisonChange(comparison, { locale })`, and find empty charts and partial buckets |
| `./formatted-date` | Write a timestamp, a date or a time of day with `formatDate`, as [the formats](#numbers-and-dates) describe |
| `./formatted-value` | Write a stat's moment, size or length of time with `formatValue`, and its description's values with `replaceValues` |
| `./progress` | Find the value, the maximum and the color that a progress bar draws with `progressBar(value, max, { color, thresholds })`, or `null` where the value shows alone, and read a record's own maximum with `ownMaxValue` |
| `./filters`, `./date-filter`, `./query-builder` | Render filter forms, read their values' labels with `createFilterLabels`, resolve date ranges with `dateRange` and build rules |
| `./import` | Read a file's header for the columns' mapping |
| `./table` | Run a list's query with `createListSession`, its selection with `createSelection` and its summaries with `createAllSummaries`, and read its sorts, groups, pages, saved views, summaries and lazy columns |
| `./action-run`, `./action-link` | Run actions with `createActionRun` and `postRun`, tell what opens a modal, read what it shows of its record with `createActionModal`, and read the action that an address names |
| `./sortable`, `./stepper`, `./rows` | Reorder items, move between a wizard's steps and move the focus between rows |
| `./heading`, `./record-modal`, `./page-cards` | Resolve a resource's heading, build a modal's URLs and group a page's cards |
| `./tenant-menu` | Search tenants |

For example, `uploadFile` takes an object with `panelPath`, the contract's [`UploadTarget`](uploads.md#what-an-upload-is-for) as `target`, `field`, `file` and optional `signal` and `onProgress`. It waits for the writes to finish, and returns the token that the form submits.

`createPasskey` and `getPasskey` take the server's options and return the credential as a JSON string, or `null` when the user cancels or the device refuses. `getPasskey`'s second argument takes the request's `mediation` and an abort `signal`: `{ mediation: 'conditional', signal }` offers the device's passkeys in a field whose `autocomplete` holds `webauthn`, and `isConditionalMediationAvailable()` resolves whether the browser can. `qrCode(text)` returns the code's `size` in modules and the `path` of its dark ones, for an SVG whose view box is `0 0 size size`.

## CSS and catalog entries

| Entry | Contents |
|---|---|
| `@halogenhq/core/tokens.css` | Light, dark, density and motion variables, and each built-in color's tone |
| `@halogenhq/core/preset.css` | Tailwind's mappings, variants and the patterns' CSS |
| `@halogenhq/core/fonts.css` | The fonts' stylesheets |
| `@halogenhq/core/plugin.css` | A plugin's utilities and patterns, without preflight or token values |
| `@halogenhq/core/lang/en.json` | English interface messages and fallback text |
| `@halogenhq/core/lang/vi.json` | Vietnamese interface messages |

The preset's `rich-content` utility styles the HTML of a rich editor or of rendered Markdown: its headings, lists, quotes, code, links, images, tables and columns. Sanitize the HTML before you show it.

The package marks its CSS files alone as side effects, so a bundler can drop the script exports that nothing uses. The panel's import map covers some of the runtime entries, and the generated build configuration externalizes those entries in an asset module.

## See also

- How-to · [Draw custom components](../extending/custom-components.md#draw)
- How-to · [Implement a renderer](write-a-renderer.md)
- Reference · [React exports](javascript-react.md)
- Reference · [Element contract](element-contract.md)
- Testing · [Frontend conformance](frontend-conformance.md)
