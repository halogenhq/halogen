---
title: "Schema structure, identifiers and versioning"
description: Read a panel's JSON schema, derive identifiers and check which schema changes a renderer or plugin can accept.
type: reference
related:
  - shared/pages
  - shared/records
  - shared/renderer-contract
  - shared/support-policy
---

Every language uses the same [wire contract](https://github.com/halogenhq/halogen/blob/main/contract/README.md) for the components a renderer draws, the [page props](pages.md) that carry them and the [records](records.md) they display.

## Structure

| Definition | What the renderer reads |
|---|---|
| `Resource` | Schema version, slug, labels, form, table, infolist and page presentation |
| `Page` | Schema version, slug, title, form and header actions for a schema page |
| `Form`, `Infolist` | Fields or entries arranged by layout components |
| `Table` | Columns, filters, sorting, grouping and actions |
| `Component`, `Column`, `Filter` | A tagged union whose `component` property selects the definition |
| `ActionItem` | An action or a group of actions |
| `Widget` | A stats overview, chart, table or custom widget |
| `Expr` | A [condition](expressions.md) the browser and server both evaluate |

You'll find these definitions in `contract/v1/schema.schema.json`. The other files in `contract/v1/` describe the page context and related protocols. All use JSON Schema 2020-12 and omit `$id`. Each `$ref` resolves relative to its file, so you can load the contract offline.

This is a complete one-column form. The Inertia page that carries it can supply a record separately.

```json
{
  "columns": { "default": 1 },
  "components": [
    { "component": "TextInput", "name": "name", "label": "Name", "required": false }
  ]
}
```

Read `component` first. Here, `TextInput` determines which properties the field requires and which options it accepts. Each built-in has its own definition. A table's filter reads the same way: a `SelectFilter` carries its `options` and `multiple`, and a `QueryFilter` its `form` or its `toggle`.

```json
{ "component": "SelectFilter", "name": "status", "label": "Status", "options": { "pending": "Pending", "shipped": "Shipped" }, "multiple": true }
```

## Property names and presence

Schema properties and page props use camelCase. Record attributes keep their column names. Paginator metadata and [query string keys](query.md) use snake_case. For example, the URL uses `per_page` and the page returns `query.perPage`.

An optional property can be absent. A nullable property can hold `null`. The list's `recordModal` prop permits both, so these two fragments of a partial response have different effects.

```json
[
  {},
  { "recordModal": null }
]
```

The first leaves the modal prop untouched. The second clears it. Preserve that distinction when you handle [deferred, optional and once props or partial reloads](pages.md#loading-modes). A required nullable property such as `query.search` must appear even when its value is `null`.

Integers range from `-9007199254740991` to `9007199254740991`, inclusive. Counts can't be negative. Send larger [record keys](records.md) as strings.

## Identifiers

Resource slugs, action IDs, widget names and page and cluster slugs use lowercase ASCII letters and digits with single dashes between words. At boot, the panel rejects invalid identifiers and duplicates within the same scope.

Halogen starts with the declared name and leaves out package and module paths. Characters outside letters and digits separate words. A capital after a lowercase letter or digit starts a word. Consecutive capitals stay together unless the last one begins a word with lowercase letters. Digits stay with the preceding word.

| Declared name | ID | Resource slug |
|---|---|---|
| `OrderItem` | `order-item` | `order-items` |
| `HttpLog`, `HTTPLog` | `http-log` | `http-logs` |
| `Category` | `category` | `categories` |
| `Person` | `person` | `people` |
| `Report2024` | `report2024` | `report2024s` |

For a resource slug, Halogen pluralizes the last word using the contract's English rules. Uncountable words such as `staff` and `media` keep their spelling. You can override a derived ID or label by declaring it explicitly.

Keys derived from labels identify parts of a page. They follow the same word boundaries and retain non-ASCII letters. A tab labelled **Open orders** gets the key `open-orders`. **Bài viết** gives `bài-viết`. Changing the label changes the key.

## Extension points

Contract objects are closed unless their definition allows extra properties. A built-in component, column or filter rejects unknown properties. `OpenComponent`, `OpenColumn` and `OpenFilter` accept registered names outside the reserved built-ins, with the props every component, column or filter has and props of their own beside them.

You define the `props` of a [custom field, entry, layout, column or filter](../extending/custom-components.md#draw) in its `.schema.json` file. [Custom pages](../panels/pages.md#draw-a-custom-page) also supply their own props. These extensions leave the surrounding built-in's requirements intact.

The contract also accepts application data in record attributes, stat values, option form records, rich editor block preview configuration and computed render hook values. Inertia can include protocol metadata alongside `component`, `props` and `url` in the page object.

## Versioning

Every resource and schema page carries `v: 1`. This integer identifies the schema independently of the package release and the [documentation line](support-policy.md#documentation-lines). The `0.x` docs cover the latest release and `main` covers development.

**Before 1.0**, a minor release can rename or remove properties within v1 without overlap. Matching `v` values alone don't guarantee compatibility. Use packages from the same release and check its upgrade guide. For example, [the 0.3 guide](../rust/upgrade/0-3.md#schema-flags) maps a repeater's `"addable": false` to `"withoutAdding": true`. Both forms use schema version 1.

**At 1.0**, the v1 corpus freezes. From then on, optional properties, additional built-ins and values in open sets can extend the same schema version. Removing or renaming a property, making it required, narrowing its type or changing its meaning requires the next schema version. That change ships in a major product release with its own contract directory, such as `contract/v2/`. Existing v1 cases and checksums stay intact.

| Participant | Schema versions |
|---|---|
| Backend | Writes its own version. |
| Renderer | Reads its own version, N, and the preceding version, N-1. The [frontend conformance suite](frontend-conformance.md) checks the corpus for each supported version. |
| Plugin | Reads only its declared version. Its prebuilt bundle uses one release of `@halogenhq/core`. A bundle built for N-1 hasn't been tested against N output. |

A renderer built for N can draw pages from an N-1 backend during an upgrade. At boot, the panel checks the versions declared by the [renderer](renderer-contract.md#schema-version), each [plugin](support-policy.md#why-a-plugins-schema-version-must-equal-halogens) and each [asset module](asset-module-contract.md#declared-manifests). Plugin modules must declare a version. An application's own module can omit it. Any declared version that differs from the backend's prevents the panel from booting.

The contract supplies the generated TypeScript types in `@halogenhq/core`. Presence cases check omission, `null` and supplied values. Builder parity checks each declaration against the schema corpus, and renderer conformance checks what each case draws.

## See also

- [Declarations and renderers](../rust/concepts/schema-and-renderers.md) (explanation)
- [Implement a renderer](write-a-renderer.md) (how-to)
- [What plugins and themes rely on](support-policy.md#what-plugins-and-themes-rely-on) (reference)
- [Frontend conformance](frontend-conformance.md) (testing)
