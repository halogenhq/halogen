---
title: "@halogenhq/core"
description: Core's entries, the wire types it generates from the contract, the props of custom components, the registry, and the browser logic a renderer starts.
type: reference
related:
  - shared/javascript-react
  - shared/asset-module-contract
  - shared/write-a-renderer
  - shared/element-contract
---

`@halogenhq/core` holds the contract's types and the browser rules that every renderer shares, with no UI framework. Each entry lists its exports by name, and importing one registers no listener: the renderer starts the two that the rules read, as [Requests and the page shown](#requests-and-the-page-shown) describes. Import framework bindings from the renderer's package and registrations from the [registry entry](#registry-entry).

## Contract and component types

The wire types are generated from `contract/v1/*.schema.json`, never from a server language, and the package root exports every one of them: `Resource`, `Form`, `Table`, `Expr`, `ResourceRecord`, `SharedProps`, `Flash` and each page's props among them. `Component` is any component a form holds, a built-in or one that a plugin or your asset module renders. Narrow it with `isBuiltin` before you switch on `component`, since the untyped fallback keeps the built-ins' props from narrowing. `VERSION` names the schema's version and `LUCIDE_VERSION` the release of its icons.

| Type | Shape supplied to application code |
|---|---|
| `CustomFieldProps<P, V>` | Schema as `component`, `value`, `onChange`, optional `onBlur`, `id`, optional `ariaDescribedBy` and `error`, `disabled` |
| `CustomColumnProps<P, V>` | `column`, `value`, `record` |
| `CustomEntryProps<P, V>` | `component`, `value` |
| `CustomFilterProps<P>` | `filter`, `value`, `onChange`, `labelId` |
| `CustomLayoutProps<P, S>` | `component`, `slots` |
| `CustomWidgetProps<P>` | `widget`, `data` |
| `RenderHookProps<P>` | `props` |
| `CustomPageProps<P>` | Shared props plus `title`, `props`, `headerActions`, optional nullable `maxContentWidth` |
| `FieldProps<C>` | The field callback and accessibility contract with schema type `C` |
| `LayoutProps<Node>` | What a page passes its persistent layout: `title`, optional `heading`, `description`, `breadcrumbs`, `actions`, `headerFilters` and nullable `maxContentWidth` |
| `WithOnceProps<P, K>` | Page props `P` whose once props `K`, kept from the visit that sent them, are present |
| `BreadcrumbItem` | `title` and optional `href` |

The generic `P` replaces the open custom props with the props' type that json-schema-to-typescript generates from your component's `.schema.json`. It doesn't change the enclosing wire object.

The generic `V` is the type of the value that a field writes and a column or an entry shows, the server's value that the same `.schema.json` describes under `$defs`, generated with `--unreachableDefinitions`. `value` is `V | null`, `null` for a record that holds none, and a field's `onChange` takes `V | null`. Without `V`, a field's value is any value a form submits and a column's or an entry's is `unknown`.

## Inertia's page types

Core declares nothing on Inertia's types. Code of yours that reads Inertia's page, such as a custom page that calls the adapter's `usePage`, types its shared props, flash data and layout props by declaring Inertia's `InertiaConfig` once in a declaration file of your application:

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

`SharedProps` joins `PageProps` because a generated interface has no index signature, and Inertia types every page's props as the shared ones. The renderer keeps a declaration of its own for its sources, which its package doesn't ship.

## Requests and the page shown

Two functions of the package root start the listeners that core's rules read. A renderer calls both before its adapter's `createInertiaApp`, since the first page fires Inertia's `navigate` event as the app starts, and calls them again in its test setup:

```ts {title="vitest.setup.ts"}
import { followPage, trackRequests } from '@halogenhq/core';

trackRequests();
followPage();
```

| Function | What it follows | What reads it |
|---|---|---|
| `trackRequests()` | Inertia's visits through the router's `start` and `finish` events, and every request of its `http` client | `isWriting`, `isRequesting`, `subscribeToRequests`, `afterWrites` and `afterRequests`, so a background request waits for a save and a save for every other request of the session |
| `followPage()` | The shared props of each page that Inertia's `navigate` event shows | `toastTranslator`, `toastPanelPath` and `toastPlacement`, since the toaster renders beside the page rather than inside it |

Each returns the function that stops its listeners. A second call before that returns the first call's stop and registers nothing, so the app and the test setup may both call it. Without `trackRequests`, nothing is ever in flight and every write goes at once; without `followPage`, a toast is worded in the catalog's keys and its actions don't know the panel's path.

## Registry entry

Import these from `@halogenhq/core/registry`:

| Export | Signature or purpose |
|---|---|
| `registerHalogenComponent` | `(name, load)` for a field, column, entry, filter, layout, widget or hook |
| `registerHalogenPage` | `(name, load)` for an application page outside `Halogen/` |
| `registerHalogenElement` | `(name, tag, load)` for any custom-element kind |
| `registerHalogenIcon` | `(name, iconNode)` for a custom SVG icon |
| `registerHalogenEditorExtensions` | `(name, load)` for a rich-editor extension list |
| `Loader<C>` | `() => Promise<{ default: C }>` |
| `IconNode` | Array of SVG tag names paired with string or numeric attributes |
| `loadAssetModules` | Imports each entry URL once, reporting failed entries |
| `registeredComponent`, `registeredPage`, `registeredElement` | Look up registered loaders or element information |
| `defineHalogenElement` | Resolves a loaded element's tag, or undefined after failure |
| `registeredIcon`, `registeredEditorExtensions` | Look up icon nodes or editor loaders |
| `describeMissing` | Translated explanation for unregistered or failed components |

Component, page and element names share a namespace. Icons and editor extensions each have separate duplicate checks.

## Functions for your components

The package root groups what your components and a plugin's read:

| Exports | Purpose |
|---|---|
| `translator`, `Translator`, `MessageKey`, `localeName` | The page's catalog with plurals and substitution, and a locale's name in its own language, such as "Tiếng Việt" for `vi` |
| `formatNumber` | A number or an amount of money in the panel's formatting locale, or `null` for a value that isn't a number |
| `formatDate` | A timestamp, a calendar date or a wall time in the locale and time zone you pass, the page's `panel.formattingLocale` and `panel.timezone` as the columns show it, as text, machine value and full text, or `null` |
| `limitWords`, `splitList` | The first words of a text as the locale segments them, and a text's items between separators |
| `colorClass`, `isColor`, `chartColor` | A schema colour's classes in one of its roles, whether a value is a schema colour, and a chart mark's colour |
| `userStorageKey`, `storageOwnerKey`, `readStorage`, `writeStorage`, `removeStorage`, `forgetUserStorage` | What the browser keeps per user and tenant under `halogen:`, which the user's logout forgets |
| `cspNonce` | The request's nonce for the scripts and styles that the browser creates |
| `isSafeUrl` | Whether a URL opens with `http:`, `https:`, `mailto:` or `tel:` |
| `openDatabaseNotifications` | Opens the drawer of the user's notifications as the bell does; a panel without database notifications has no drawer |
| `RECORDS_CHANGED`, `NOTIFICATION`, `COLLABORATION_UPDATED`, `FIELD_FOCUS` | Typed realtime event names |
| `HALOGEN_CHANGE`, `HALOGEN_LAYOUT`, `layoutSlot` | Custom-element event names, and the slot of a layout element's child |

## The renderer's kit

The rest of the package root is what a renderer runs, each a rule that every renderer shares: the component guards (`isBuiltin`, `isLayout`, `isEntry`, `isContent`, `isCustomField`, `isCustomEntry`, `isCustomLayout`, `isPresented`), a built-in's place in its parent's grid (`placement`) and the exhaustive `unreachable` at the end of a switch, the field states (`fieldState`), the form store and its decoding, the writes in flight and the session lock's retry (`retryingLockedSession`), the optimistic record patches, the toasts' queue and their undo, drafts, the navigation's place and active items, records' keys, titles and URLs, the table's column layout, cache tags, and the errors' toasts. Use the installed declarations for their exact signatures.

`watchSlowVisits(onSlow, delay?)` listens to Inertia's `start` and `finish` events, calls `onSlow(true)` once a visit to another page has run for `delay` milliseconds, 300 unless you pass one, and `onSlow(false)` as it finishes, and follows the visit that supersedes another. A prefetch, a partial reload, an async visit, an instant visit and a write never count. It returns the function that stops listening, which an effect's cleanup calls.

## Feature entries

Feature code lives in separate entries, so the shell loads a control's logic with the control:

| Entry | Holds |
|---|---|
| `./upload` | A file field's uploads and their queue |
| `./image` | What the browser does to an image before a file field uploads it |
| `./rich-content` | The editors' mentions, custom blocks and Markdown images |
| `./discussions` | A page's discussion, its threads, mentions and unread messages |
| `./collaboration` | How a collaborative field's document syncs |
| `./chart` | A chart widget's buckets and comparisons |
| `./filters` | A table's filters and their form |
| `./date-filter` | A date filter's presets and the ends of its range, `dateRange` among them |
| `./query-builder` | The rules of a table's query builder |
| `./import` | How an import's dialog reads a file's header row |
| `./table` | A list's sort, groups, search, pages, selection, query string, saved views, summaries and lazy columns |
| `./sortable` | How a list field's items are reordered |
| `./stepper` | A wizard's row of steps |
| `./rows` | How the keyboard moves along a table's rows |
| `./heading` | A resource page's heading as its resource sets it |
| `./record-modal` | The URLs that open a simple resource's modal on its list |
| `./page-cards` | The cards of a page's form or infolist |
| `./tenant-menu` | The search of the tenant menu |
| `./number-input` | How a number input reads and shows a number in the page's locale |

For example, `uploadFile` from `./upload` takes the panel's path, the upload's target, the field's path, the file, an abort signal and an optional progress callback. It sends the file through Inertia's `http` client once no save is in flight and returns the opaque token. Follow [Upload requests](uploads.md) rather than building storage paths.

## CSS and catalog entries

| Entry | Provides |
|---|---|
| `@halogenhq/core/tokens.css` | Light, dark, density and motion variables |
| `@halogenhq/core/preset.css` | Tailwind mappings, variants and pattern CSS |
| `@halogenhq/core/fonts.css` | Font stylesheets |
| `@halogenhq/core/plugin.css` | Halogen's utilities, variants and patterns for a plugin's stylesheet, without preflight or token values |
| `@halogenhq/core/lang/en.json` | English message catalog |

The package's `sideEffects` lists its CSS files alone, so a bundler drops every script export that nothing imports. An asset-module build externalizes the runtime entries listed by the panel's import map. A package export existing on disk doesn't put its subpath in that map; follow the renderer's generated build configuration.

## See also

- How-to: [Draw custom components](custom-components.md)
- How-to: [Implement a renderer](write-a-renderer.md)
- Reference: [React exports](javascript-react.md)
- Reference: [Element contract](element-contract.md)
- Testing: [Frontend conformance](frontend-conformance.md)
