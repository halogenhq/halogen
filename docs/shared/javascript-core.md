---
title: "@halogenhq/core"
description: Find the shared JavaScript types and functions for custom components, asset modules, browser storage and renderer startup.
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
| `@halogenhq/core` | Wire types, component props, formatting, storage and the renderer's shared functions |
| [`@halogenhq/core/registry`](#registry-entry) | To register or look up components in an [asset module](asset-module-contract.md) |
| [Feature entries](#feature-entries) | The logic a particular page or control uses |
| [CSS and catalog entries](#css-and-catalog-entries) | Styles, fonts and English messages |

## Contract and component types

The package root exports the types generated from `contract/v1/*.schema.json`. These include `Resource`, `Form`, `Table`, `Expr`, `ResourceRecord`, `SharedProps`, `Flash` and the props of each [page](pages.md). `VERSION` identifies the schema version and `LUCIDE_VERSION` identifies the icon release.

A form's `Component` can come from an application or plugin. Call `isBuiltin(component)` before switching on `component.component` to narrow the type to the built-ins. Use `isBuiltinColumn(column)` for the same check on a table column.

| Type | What your code receives |
|---|---|
| `FieldProps<C>` | Schema as `component`, `value`, `onChange`, `id`, `disabled` and optional `onBlur`, `ariaDescribedBy` and `error` |
| `CustomFieldProps<P, V>` | Field props with a typed schema, value and change callback |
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

## Requests and the page shown

Importing core registers no listeners. In a renderer, call both functions before `createInertiaApp` so the first `navigate` event reaches core. Call them in your test setup too.

```ts {title="vitest.setup.ts"}
import { followPage, trackRequests } from '@halogenhq/core';

trackRequests();
followPage();
```

| Function | Events and consumers |
|---|---|
| `trackRequests()` | Tracks router visits from `start` to `finish` and requests through Inertia's `http` client. Supplies `isWriting`, `isRequesting`, `subscribeToRequests`, `afterWrites` and `afterRequests`. |
| `followPage()` | Reads the shared props on `navigate` for `toastTranslator`, `toastPanelPath` and `toastPlacement`. |

Each function returns a callback that stops its listeners. Calling it again while the listeners are active returns the same callback. Without tracking, writes have no pending requests to wait for. Without page props, the toaster lacks the panel path and displays catalog keys.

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
| `translator`, `Translator`, `MessageKey`, `localeName` | Translate with the [catalog](catalog.md), substitute values, select plurals and display a locale's own name |
| `formatNumber` | Format a number or amount in the panel's formatting locale, returning `null` for invalid input |
| `formatDate` | Format a timestamp, calendar date or wall time as text, machine value and full text, or return `null` for invalid input |
| `limitWords`, `splitList` | Limit text at a word boundary or split it into trimmed items |
| `colorClass`, `isColor`, `chartColor` | Select classes by colour role, check a schema colour or colour a chart mark |
| `cspNonce` | Read the request nonce for scripts and styles created in the browser |
| `isSafeUrl` | Check that a URL resolves to `http:`, `https:`, `mailto:` or `tel:` |
| `openDatabaseNotifications` | Open the notification drawer on panels that provide it |
| `RECORDS_CHANGED`, `NOTIFICATION`, `COLLABORATION_UPDATED`, `FIELD_FOCUS` | Identify realtime events |
| `HALOGEN_CHANGE`, `HALOGEN_LAYOUT`, `layoutSlot` | Identify custom element events and name a child slot |

Pass `panel.formattingLocale` and `panel.timezone` to the date formatter to match the panel's columns.

## Browser storage and drafts

Use `userStorageKey(name, owner, path)` to scope a preference to a user, tenant and path. Pass the page's shared props as `owner`. Use `storageOwnerKey(owner)` when the stored object carries its own owner.

| Root export | Behaviour |
|---|---|
| `writeJson(key, value)` | Stores the JSON representation of the value, including quotes around a string |
| `readJson<T>(key)` | Parses the stored JSON. Missing, inaccessible or malformed data returns `null`. The type argument doesn't validate the shape. |
| `writeJson(key, text, 'text')`, `readJson(key, 'text')` | Keep a query string, identifier or flag as plain text, including leading zeros |
| `removeStorage(key)` | Removes one value |
| `forgetUserStorage()` | Clears the `halogen:` keys on logout except `SINGLE_KEYS`, the browser's single-key shortcut preference |

Storage can refuse a write. Keep the current value in your component so it lasts through the visit.

Drafts use Inertia's remembered history state. Use `formDraftKey(slug, key?)` with `rememberDraft` and `restoreDraft`. Restoration checks the record version. Import `discussionDraftKey(url)` from `@halogenhq/core/discussions` for a discussion's draft.

## The renderer's kit

Use `isObject` to narrow a JSON value to an object, excluding lists and `null`. `sameJson` compares serialized values, so property order matters. `isBlankText`, `trim` and `trimEnd` follow Unicode's `White_Space` property.

`formatPattern` applies a text mask. `parseMoney` reads a mask's fixed separators and `formatMoney` groups the digits at its precision. Keep exact digit strings intact when passing values between them. Converting `9007199254740993` to a JavaScript number loses the last digit.

The root also exports component guards, `placement`, `unreachable`, `fieldState`, form and record helpers, navigation, cache tags and table layouts. Use `readLayout` to check a saved layout against its columns and `writeJson` to store it. `retryingLockedSession` handles session lock retries.

`watchSlowVisits(onSlow, delay?)` calls `onSlow(true)` after a visit to another path takes 300 milliseconds or the delay you supply. It calls `onSlow(false)` when the visit finishes and follows a superseding visit. It skips prefetches, partial reloads, async visits, instant visits and writes. Call the returned function to stop listening.

## Feature entries

Import these subpaths from `@halogenhq/core` with the feature that needs them.

| Entry | Purpose |
|---|---|
| `./upload`, `./image` | Queue [uploads](uploads.md) and prepare images |
| `./rich-content`, `./collaboration` | Handle mentions, custom blocks, Markdown images and shared documents |
| `./discussions` | Read threads, mentions, unread state and draft keys |
| `./chart` | Calculate buckets and comparisons |
| `./filters`, `./date-filter`, `./query-builder` | Render filter forms, resolve date ranges with `dateRange` and build rules |
| `./import` | Read a file's header for column mapping |
| `./table` | Manage sorting, grouping, searches, pages, selection, queries, saved views, summaries and lazy columns |
| `./sortable`, `./stepper`, `./rows` | Reorder items, navigate wizard steps and move focus between rows |
| `./heading`, `./record-modal`, `./page-cards` | Resolve a resource heading, build modal URLs and group page cards |
| `./tenant-menu` | Search tenants |
| `./number-input` | Read plain digits with `readNumber(text)` or localized input with `readNumber(text, locale, currency?)`. Display values with `numberInputText` and `currencyAffix`. |

For example, `uploadFile` takes an object with `panelPath`, `target`, `field`, `file` and optional `signal` and `onProgress`. It waits for writes to finish and returns the token to submit with the form.

## CSS and catalog entries

| Entry | Contents |
|---|---|
| `@halogenhq/core/tokens.css` | Light, dark, density and motion variables |
| `@halogenhq/core/preset.css` | Tailwind mappings, variants and pattern CSS |
| `@halogenhq/core/fonts.css` | Font stylesheets |
| `@halogenhq/core/plugin.css` | Plugin utilities and patterns without preflight or token values |
| `@halogenhq/core/lang/en.json` | English messages |

The package marks only CSS files as side effects. Bundlers can drop unused script exports. The panel's import map covers selected runtime entries. Follow the generated build configuration to externalize those entries in an asset module.

## See also

- How-to · [Draw custom components](custom-components.md)
- How-to · [Implement a renderer](write-a-renderer.md)
- Reference · [React exports](javascript-react.md)
- Reference · [Element contract](element-contract.md)
- Testing · [Frontend conformance](frontend-conformance.md)
