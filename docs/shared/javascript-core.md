---
title: "@halogenhq/core"
description: Public core entries, generated wire types, custom-component props, registry functions and framework-free browser logic.
type: reference
related:
  - shared/javascript-react
  - shared/asset-module-contract
  - shared/element-contract
---

`@halogenhq/core` supplies the contract types and browser rules shared by renderers. Import framework bindings from the renderer package and registrations from core's separate registry entry.

## Contract and component types

Wire types are generated from `contract/v1/*.schema.json`, not inferred from a server language. Import `Resource`, `Form`, `Table`, `Expr`, `ResourceRecord`, `SharedProps` and each page's props from the package root. `VERSION` identifies the schema; `LUCIDE_VERSION` identifies its icon release.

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
| `BreadcrumbItem` | `title` and optional `href` |

The generic `P` replaces the open custom props with the props' type that json-schema-to-typescript generates from your component's `.schema.json`. It doesn't change the enclosing wire object.

The generic `V` is the type of the value that a field writes and a column or an entry shows, the server's value that the same `.schema.json` describes under `$defs`, generated with `--unreachableDefinitions`. `value` is `V | null`, `null` for a record that holds none, and a field's `onChange` takes `V | null`. Without `V`, a field's value is any value a form submits and a column's or an entry's is `unknown`.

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

## Browser logic

| Exports | Purpose |
|---|---|
| `evaluate`, `fieldState`, `resolveFields` | Expression semantics and settled field exclusions |
| `translator`, `Translator`, `MessageKey`, `Replacements` | Catalog selection, plurals and substitution |
| `formatNumber` | Number or money formatting using the panel formatting locale |
| `formatDate` | Date formatting returning text, machine value and full text, or null |
| `cspNonce` | Request nonce for browser-created scripts and styles |
| `watchSlowVisits`, `awaitsAnotherPage`, `SLOW_VISIT_DELAY` | Reports a visit to another page that runs past 300 milliseconds until it finishes, for the layout's skeleton; a prefetch, a partial reload, an async visit, an instant visit and a write never count |
| `RECORDS_CHANGED`, `NOTIFICATION`, `COLLABORATION_UPDATED`, `FIELD_FOCUS`, `CARET_AWARENESS` | Typed realtime event names |
| `HALOGEN_CHANGE`, `HALOGEN_LAYOUT` | Custom-element event names |

`watchSlowVisits(onSlow, delay?)` listens to Inertia's `start` and `finish` events, calls `onSlow(true)` once the visit has run for `delay` milliseconds and `onSlow(false)` as it finishes, and follows the visit that supersedes another. It returns the function that stops listening, which an effect's cleanup calls.

The root also exports form stores, field decoding, record and navigation helpers, user storage, table-layout state, write coordination, toast queues, undo, safe URLs and color maps. Use the installed declarations for their exact signatures.

## Feature entries

Feature code lives in separate entries so the shell doesn't load every control. The public entries are `./image`, `./upload`, `./rich-content`, `./discussions`, `./chart`, `./filters`, `./date-filter`, `./query-builder`, `./import`, `./sortable`, `./stepper`, `./rows`, `./table`, `./heading`, `./record-modal`, `./page-cards`, `./tenant-menu`, `./number-input` and `./collaboration`.

For example, `uploadFile` from `./upload` accepts panel path, upload target, field path, file, abort signal and optional progress callback. It uses the shared HTTP client and returns the opaque token. Follow [Upload requests](uploads.md) rather than constructing storage paths.

## CSS and catalog entries

| Entry | Provides |
|---|---|
| `@halogenhq/core/tokens.css` | Light, dark, density and motion variables |
| `@halogenhq/core/preset.css` | Tailwind mappings, variants and pattern CSS |
| `@halogenhq/core/fonts.css` | Font stylesheets |
| `@halogenhq/core/lang/en.json` | English message catalog |

An asset-module build externalizes the runtime entries listed by the panel import map. A package export existing on disk doesn't imply that its subpath is in that map; follow the renderer's generated build configuration.

## See also

- How-to: [Draw custom components](custom-components.md)
- Reference: [React exports](javascript-react.md)
- Reference: [Element contract](element-contract.md)
- Testing: [Frontend conformance](frontend-conformance.md)
