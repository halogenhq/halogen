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

Use `@halogenhq/core` for the [contract](schema.md) types and the browser rules that Halogen renderers share.

| Import from | When you need |
|---|---|
| `@halogenhq/core` | Wire types, component props, requests, formatting, storage and the renderer's shared functions |
| [`@halogenhq/core/registry`](#registry-entry) | To register or look up components in an [asset module](asset-module-contract.md) |
| [Feature entries](#feature-entries) | The logic a particular page or control uses |
| [CSS and catalog entries](#css-and-catalog-entries) | Styles, fonts and English messages |

## Contract and component types

The package root exports the types generated from `contract/v1/*.schema.json`. These include `Resource`, `Form`, `Table`, `Expr`, `ResourceRecord`, `SharedProps`, `Flash`, the props of each [page](pages.md) and the bodies of each [JSON endpoint](routes.md). `VERSION` identifies the schema version and `LUCIDE_VERSION` identifies the icon release.

A form's `Component` can come from an application or plugin. Call `isBuiltin(component)` before switching on `component.component` to narrow the type to the built-ins. Use `isBuiltinColumn(column)` for the same check on a table column.

| Type | What your code receives |
|---|---|
| `FieldProps<C>` | Schema as `component`, `value`, `onChange`, `id`, `disabled` and optional `onBlur`, `ariaDescribedBy` and `error` |
| `CustomFieldProps<P, V>` | Field props with a typed schema, value and change callback, and the field's `options` |
| `FieldOptions` | `search(text)` and `labels(values)`, each resolving to the `SelectOption`s that the field's options route answers |
| `CustomColumnProps<P, V>` | `column`, `value` and `record` |
| `CustomEntryProps<P, V>` | `component` and `value` |
| `CustomFilterProps<P>` | `filter`, `value`, `onChange` and `labelId`. Pass `undefined` to clear the filter. |
| `CustomLayoutProps<P, S>` | `component` and an ordered list of child `slots` of type `S` |
| `CustomWidgetProps<P>` | `widget` and its `data` |
| `RenderHookProps<P>` | `props` and an optional `recordKey` for a row hook |
| `CustomPageProps<P>` | Shared props, `title`, `props`, `headerActions` and optional nullable `maxContentWidth` |
| `LayoutProps<Node>` | `title` and optional `heading`, `description`, `breadcrumbs`, `actions`, `headerFilters` and nullable `maxContentWidth` |
| `BreadcrumbItem` | `title` and optional `href` |
| `WithOnceProps<P, K>` | Page props `P` with the once props named by `K` present and non-null |

For a [custom component](custom-components.md), supply the props type generated from its `.schema.json` as `P`. The enclosing schema keeps its wire type. Generate `V` from the value definition under `$defs` with json-schema-to-typescript's `--unreachableDefinitions`.

A field, column or entry receives `V | null` as its value. A field's `onChange` accepts the same type. If you omit `V`, a field accepts any form value and a column or entry receives `unknown`.

A `ResourceRecord` holds the record's columns as `unknown`. Beside them the server can add `$title`, the title that the resource words for the record, and `$cells`, what the columns' callbacks give each cell. Read them with `recordTitle(resource, record)` and `cellState(record, name)`.

## Inertia's page types

If your application reads the page through an adapter's `usePage`, declare Inertia's configuration once in your application. The renderer's own declaration applies only to its sources.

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

The intersection with `PageProps` supplies the index signature that the generated `SharedProps` interface lacks.

## Follow visits and the page

Importing core registers no listeners. In a renderer, call these functions before `createInertiaApp` so the first `navigate` event reaches core. Call the first two in your test setup too.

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

Each function returns a callback that stops its listeners. Calling it again while the listeners are active returns the same callback. Without tracking, writes have no pending visits to wait for. Without page props, the toaster lacks the panel path and displays catalog keys.

### The visits that save the session

Pass core's `visitOptions` to `createInertiaApp`, as Inertia's [global visit options](https://laravel.com/inertia/docs/v3/the-basics/manual-visits).

```tsx {title="app.tsx"}
import { visitOptions } from '@halogenhq/core';

void createInertiaApp({
    defaults: { visitOptions },
});
```

It sends `X-Halogen-Save-Session: true` with each write and with each visit that asks for part of the page, unless the visit is async. The server [saves the session](renderer-contract.md#requests) for those requests, which extends it and gives the page its toasts.

A reload that your component sends by itself, such as on a timer, has to be async, or a page that nobody looks at stays logged in. `router.reload` is. With `router.visit` and `router.get`, set `async: true`.

### The order of visits

The server runs the panel's reads side by side. A write visit goes after the one in flight, and a reload of the page's props never lands after a write that it didn't see.

| Function | Use |
|---|---|
| `afterVisits()` | Before a write. Resolves once no write and no visit to another page is in flight, for one caller at a time. |
| `afterWrites()` | Before a reload of the page's props. Resolves once no write is in flight. |
| `yieldToWrites(options)` | For a reload that your code asks for again, such as a poll. Takes the reload's options and cancels it when a write starts. |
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
| `holdUnsavedForm()` | Call it when a form's values stop being saved, and the function it returns once they are or the form goes |
| `endSession()` | Call it for a `401` of your own `requestJson`. The form session and `uploadFile` do. |

While a form is held, the page stays under one toast, whose link opens the login in another tab. A poll doesn't show the toast again after the user dismissed it, and a write does. It goes once a visit succeeds. Without a held form, core visits the page's own URL, which the server sends to the login page.

## Request JSON

`requestJson<T>(config)` sends a request through Inertia's client, with its XSRF token and the application's request handlers, and returns the parsed answer. `config` takes the client's `method`, `url`, `params`, `data`, `headers`, `signal` and `onUploadProgress`. An object in `data` goes as JSON and a `FormData` as multipart. An empty answer returns `undefined`. The request goes out at once, beside any visit.

```ts {title="resources/js/halogen/low-stock.ts"}
import { requestJson } from '@halogenhq/core';

export function lowStock(url: string, signal: AbortSignal): Promise<{ count: number }> {
    return requestJson<{ count: number }>({ method: 'get', url, signal });
}
```

A refusal rejects with Inertia's `HttpResponseError`. Pass it to these readers. The first two return `undefined` when the answer holds neither.

| Function | Returns |
|---|---|
| `errorMessage(failure)` | The `message` of the answer, such as a policy's refusal. A `401`'s isn't worded for the user, so it returns `undefined`. |
| `fieldErrors(failure)` | The first message of each field of a `422`, by the field's path |
| `isUnauthenticated(failure)` | Whether the answer is a `401`, for [`endSession`](#an-ended-session) |
| `isConfirmationRequired(failure)` | Whether the answer is the `423` of a missing confirmation, after which a page visits its `confirmUrl` |

## Registry entry

Import registration functions from `@halogenhq/core/registry`. A `Loader<C>` returns a promise for a module whose default export is `C`.

| Register | Look up | Purpose |
|---|---|---|
| `registerHalogenComponent(name, load)` | `registeredComponent` | Field, column, entry, filter, layout, widget or render hook |
| `registerHalogenPage(name, load)` | `registeredPage` | Application page |
| `registerHalogenElement(name, tag, load)` | `registeredElement` | [Custom element](element-contract.md) with a module that defines its tag |
| `registerHalogenIcon(name, iconNode)` | `registeredIcon` | An `IconNode` array of SVG tags paired with their attributes |
| `registerHalogenEditorExtensions(name, load)` | `registeredEditorExtensions` | A rich editor plugin's extension list |

Components, pages and elements share one namespace. Registration throws an error naming the conflict. Choose a name outside the built-in components, columns and filters. Use your own prefix in place of `Halogen/`. If another module registered the name, remove the duplicate or rename the component in both its declaration and registration. Icons and editor extensions each have a separate namespace.

`loadAssetModules(urls)` imports each URL once and records failures. `defineHalogenElement(name)` resolves to the tag after its module defines it, or to `undefined` on failure. Use `describeMissing` for the translated message a user sees when a component can't load.

## Functions for your components

| Root exports | Purpose |
|---|---|
| `translator`, `Translator`, `MessageKey`, `localeName` | Translate with the [page's messages](#the-pages-messages), substitute values, select plurals and display a locale's own name |
| `iconNode(name)` | Read the [drawing](icons.md#drawings) that a response brought for a Lucide name, or `undefined` |
| [`formatNumber`, `formatDate`](#numbers-and-dates) | Write a number, an amount of money or a date as the panel's columns do |
| `limitWords`, `splitList` | Limit text at a word boundary or split it into trimmed items |
| `initials` | Read the first letters of a name's first two words, for an avatar without a picture |
| [`colorClass`](#color-classes), `isColor`, `chartColor` | Select classes by color role, check a schema color or color a chart mark |
| `cspNonce` | Read the request nonce for scripts and styles created in the browser |
| `pageAddress()`, `resolveUrl(url)` | Read the page's address, and resolve a URL against it, in the browser and while a server renders the page |
| `isSafeUrl(url)` | Check that a URL resolves to `http:`, `https:`, `mailto:` or `tel:` |
| `isPanelUrl(url, panelPath)` | Check that a URL leads to a page of the panel at `panelPath`, which an Inertia visit can open |
| `pathOf(url)` | Read a URL's path and query without its origin |
| `openDatabaseNotifications` | Open the notification drawer on panels that provide it |
| `RECORDS_CHANGED`, `COLLABORATION_UPDATED` | Identify the events of a [record's writes](broadcasts.md) and of a shared document |
| `HALOGEN_CHANGE`, `HALOGEN_LAYOUT`, `layoutSlot` | Identify custom element events and name a child slot |

### The page's messages

`translator(props)` returns the `t` of a page. It reads `props.panel`, whose `locale` picks the plurals and whose `catalogUrl` names the [module of messages](catalog.md#the-catalogs-module). In React, `useTranslator()` gives you the same function.

```ts {title="resources/js/halogen/confirm-sale.ts"}
import { translator, type SharedProps } from '@halogenhq/core';

export function confirmSale(props: SharedProps): boolean {
    return window.confirm(translator(props)('actions.modal.confirmation'));
}
```

The renderer has loaded the module before your component renders, so `t` answers at once. These functions are for a renderer, and for a test of your component:

| Function | Use |
|---|---|
| `loadCatalog(url)` | Loads the messages at a `catalogUrl` once. Resolves when `translator` can read them, and rejects when the module fails to load. |
| `registerCatalog(url, messages)` | Gives the messages at a URL without a server |
| `directionOf(t)` | The direction that the messages are written in, `ltr` or `rtl` |

### Numbers and dates

Both functions take the value and one options object, and return `null` for a value they can't read. To match the panel's columns, pass the shared props `panel.formattingLocale` as `locale` and `panel.timezone` as `timeZone`.

```ts {title="resources/js/halogen/order-summary.ts"}
import { formatDate, formatNumber, type Panel } from '@halogenhq/core';

export function orderSummary(total: string, placedAt: string, panel: Panel) {
    const locale = panel.formattingLocale;
    return {
        total: formatNumber(total, { locale, currency: 'USD' }),
        placed: formatDate(placedAt, { format: 'dateTime', locale, timeZone: panel.timezone }),
    };
}
```

| Function | Options | Returns |
|---|---|---|
| `formatNumber(value, options)` | `locale`, and the schema's optional `currency`, `decimalPlaces`, `divideBy` and `compact` | The text. A decimal string keeps every digit. |
| `formatDate(value, options)` | `format` (`date`, `dateTime`, `time` or `since`), and optional `locale`, `timeZone`, `dateStyle`, `timeStyle` and `now` | `text`, `machine` for a `<time>`'s `datetime`, and `full` for its title |

Without `locale` and `timeZone`, `formatDate` follows the browser. A calendar date such as `2026-03-04` and a wall time such as `2026-03-04T09:30:00` show the day and time they name in every time zone.

### Color classes

`colorClass(color, role)` returns the classes that draw a schema color in one role. It takes a built-in color or a `custom:<name>` that the panel registers.

| Role | Draws |
|---|---|
| `text`, `solidText` | Text in the readable tone, or an icon in the solid |
| `subtle`, `tint` | The subtle fill with its text, or the fill alone |
| `surface` | A tinted surface with its boundary and text, such as a banner's |
| `solid`, `outline` | A filled or an outlined control with its hover |
| `pressed`, `checked`, `unchecked` | A toggle or a switch in that state |
| `chart` | The CSS color of a chart mark rather than a class |

The classes read the [`--tone` variables](design-tokens.md#color-tones) of the element, so give an element one color. `tokens.css` sets them for the built-in colors and the panel's stylesheet for the registered ones.

## Browser storage and drafts

Use `userStorageKey(name, owner, path)` to scope a preference to a user, tenant and path. Pass the page's shared props as `owner`. Use `storageOwnerKey(owner)` when the stored object carries its own owner.

| Root export | Behavior |
|---|---|
| `writeJson(key, value)` | Stores the JSON representation of the value, including quotes around a string |
| `readJson<T>(key)` | Parses the stored JSON. Missing, inaccessible or malformed data returns `null`. The type argument doesn't validate the shape. |
| `writeJson(key, text, 'text')`, `readJson(key, 'text')` | Keep a query string, identifier or flag as plain text, including leading zeros |
| `removeStorage(key)` | Removes one value |
| `forgetUserStorage()` | Clears the `halogen:` keys on logout except `SINGLE_KEYS`, the browser's single-key shortcut preference |

Storage can refuse a write. Keep the current value in your component so it lasts through the visit.

Drafts use Inertia's remembered history state. Pass `formDraftKey(slug, key?)` as the form session's `draftKey`, and it remembers the unsaved values half a second after the last change, before a visit and when the page becomes hidden. Read them with `restoreDraft`, which checks the record version, and forget them with `rememberDraft(key, fields, null, version)`. Import `discussionDraftKey(url)` from `@halogenhq/core/discussions` for a discussion's draft.

## The renderer's kit

Use `isObject` to narrow a JSON value to an object, excluding lists and `null`. `sameJson` compares serialized values, so property order matters. `isBlankText`, `trim` and `trimEnd` follow Unicode's `White_Space` property.

`formatPattern` applies a text mask. `parseMoney` reads a mask's fixed separators and `formatMoney` groups the digits at its precision. Keep exact digit strings intact when passing values between them. Converting `9007199254740993` to a JavaScript number loses the last digit.

The root also exports component guards, `placement`, `unreachable`, `fieldState`, form and record helpers, navigation, cache tags and table layouts. Use `readLayout` to check a saved layout against its columns and `writeJson` to store it.

`fieldOptions(optionsUrl, path)` gives a custom field its `options`, for the field at `path` in the form's schema, such as `speakers.topics` in a repeater's items, under the form's `optionsUrl`. `search(text)` sends `GET {optionsUrl}/fields/{path}/options?search={text}`, without `search` for empty text, and `labels(values)` sends `?values[]=` for each value, or nothing for none. Keep one object for each URL and path, so that the field's component or element receives the same one on every render.

`watchSlowVisits(onSlow, delay?)` calls `onSlow(true)` after a visit to another path takes 300 milliseconds or the delay you supply. It calls `onSlow(false)` when the visit finishes and follows a superseding visit. It skips prefetches, partial reloads, async visits, instant visits and writes. Call the returned function to stop listening.

## Feature entries

Import these subpaths from `@halogenhq/core` with the feature that needs them.

| Entry | Purpose |
|---|---|
| `./form-session` | Run a form's values, validation, live updates, drafts, autosave, conflicts and save with `createFormSession` |
| `./realtime` | Connect a panel that broadcasts with `createRealtime`, follow who has a record open with `createRecordPresence`, and merge what others save into its form with `createLiveRecord` |
| `./grid` | Turn a schema's responsive columns and spans into grid classes with `gridColumns`, `tracks` and `gridItem`, and lay out choices with `choiceLayout` |
| `./date-time` | Convert a date and time picker's value between the wire and the panel's time zone with `partsOf` and `wireOf`, and list its `steppedTimes` |
| `./number-input` | Read plain digits with `readNumber(text)` or localized input with `readNumber(text, locale, currency?)`. Display values with `numberInputText` and `currencyAffix`. |
| `./upload`, `./image` | Queue [uploads](uploads.md) and prepare images |
| `./rich-content`, `./collaboration` | Handle mentions, custom blocks, Markdown images and shared documents |
| `./database-notifications` | Run the notifications' drawer with `createDatabaseNotifications` |
| `./discussions` | Read threads, mentions, unread state and draft keys |
| `./multi-factor-authentication` | Check `isPasskeySupported`, run a passkey's ceremony with `createPasskey` or `getPasskey`, and draw an authenticator app's set-up with `qrCode` |
| `./chart` | Write a bucket's label with `formatBucket(label, { interval, locale, timeZone })` and a comparison with `comparisonChange(comparison, { locale })`, and find empty charts and partial buckets |
| `./filters`, `./date-filter`, `./query-builder` | Render filter forms, resolve date ranges with `dateRange` and build rules |
| `./import` | Read a file's header for column mapping |
| `./table` | Run a list's query with `createListSession`, its selection with `createSelection` and its summaries with `createAllSummaries`, and read its sorts, groups, pages, saved views, summaries and lazy columns |
| `./action-run`, `./action-link` | Run actions with `createActionRun` and `postRun`, tell what opens a modal, read what it shows of its record with `createActionModal`, and read the action that an address names |
| `./sortable`, `./stepper`, `./rows` | Reorder items, navigate wizard steps and move focus between rows |
| `./heading`, `./record-modal`, `./page-cards` | Resolve a resource heading, build modal URLs and group page cards |
| `./tenant-menu` | Search tenants |

For example, `uploadFile` takes an object with `panelPath`, the contract's [`UploadTarget`](uploads.md#what-an-upload-is-for) as `target`, `field`, `file` and optional `signal` and `onProgress`. It waits for writes to finish and returns the token to submit with the form.

`createPasskey` and `getPasskey` take the server's options and return the credential as a JSON string, or `null` when the user cancels or the device refuses. `qrCode(text)` returns the code's `size` in modules and the `path` of its dark ones, for an SVG whose view box is `0 0 size size`.

## CSS and catalog entries

| Entry | Contents |
|---|---|
| `@halogenhq/core/tokens.css` | Light, dark, density and motion variables, and each built-in color's tone |
| `@halogenhq/core/preset.css` | Tailwind mappings, variants and pattern CSS |
| `@halogenhq/core/fonts.css` | Font stylesheets |
| `@halogenhq/core/plugin.css` | Plugin utilities and patterns without preflight or token values |
| `@halogenhq/core/lang/en.json` | English messages |

The preset's `rich-content` utility styles the HTML of a rich editor or of rendered Markdown: its headings, lists, quotes, code, links, images, tables and columns. Sanitize the HTML before you show it.

The package marks only CSS files as side effects. Bundlers can drop unused script exports. The panel's import map covers selected runtime entries. Follow the generated build configuration to externalize those entries in an asset module.

## See also

- How-to · [Draw custom components](custom-components.md)
- How-to · [Implement a renderer](write-a-renderer.md)
- Reference · [React exports](javascript-react.md)
- Reference · [Element contract](element-contract.md)
- Testing · [Frontend conformance](frontend-conformance.md)
