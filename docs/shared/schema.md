---
title: "Schema structure, identifiers and versioning"
description: The JSON schema, naming rules, extension points and version guarantees shared by every backend, renderer and plugin.
type: reference
related:
  - shared/pages
  - shared/records
  - shared/renderer-contract
  - shared/support-policy
---

The schema describes the components a panel displays. The [contract](https://github.com/halogenhq/halogen/blob/main/contract/README.md) also describes page props, records and the protocols around them. Both editions emit the same JSON, and every renderer reads it.

## Structure

`contract/v1/` contains JSON Schema 2020-12 documents. File-relative references resolve offline, and the documents have no `$id`. `schema.schema.json` defines resources, forms, tables, infolists, actions, widgets and expressions; the other files define the context of each page.

A form contains tagged components. This is a complete form value, rather than a whole Inertia page:

```json
{
  "columns": { "default": 1 },
  "components": [
    { "component": "TextInput", "name": "name", "label": "Name", "required": false }
  ]
}
```

| Definition | Carries |
|---|---|
| `Resource` | Version, slug, labels, form, table, infolist and page presentation |
| `Page` | Version, title, form and header actions of a schema page |
| `Form`, `Infolist` | Fields or entries arranged by layout components |
| `Table` | Columns, filters, sorting, grouping and actions |
| `Component`, `Column` | Tagged unions selected by `component` |
| `ActionItem` | An action or an action group |
| `Widget` | A stats, chart, table or custom widget's declaration |
| `Expr` | Data that describes a condition, evaluated on both sides |

The contract specifies each built-in's required properties. A renderer follows the tag's definition rather than inferring options from another built-in.

## Property names and presence

Schema and page-prop names are camelCase. Record attributes keep their column names. Paginator metadata and query strings keep their documented snake_case spelling.

An optional field can be omitted. A nullable field can contain `null`. Neither implies the other. For an optional nullable prop such as a list's `recordModal`, these fragments differ:

```json
[
  {},
  { "recordModal": null }
]
```

The first fragment supplies no replacement for the prop. The second explicitly supplies no modal. Deferred, optional, once and partial props depend on that distinction. A required nullable field, such as `query.search`, still appears.

Integers on the wire fit within `-9007199254740991` through `9007199254740991`. Counts have their own nonnegative bounds. Larger record keys travel as strings; see [Records](records.md).

## Identifiers

IDs are lowercase ASCII letters and digits separated by single dashes. Resource slugs, action IDs, widget names, page slugs and cluster slugs share this grammar. An invalid ID, or one that repeats within its scope, is refused before the panel serves a request.

The naming rule splits declared names into words. A capital starts a word after a lowercase letter or a digit. A run of capitals stays together until its last capital begins a lowercase word. Digits join the word before them.

| Declared name | ID | Resource slug |
|---|---|---|
| `OrderItem` | `order-item` | `order-items` |
| `HttpLog`, `HTTPLog` | `http-log` | `http-logs` |
| `Category` | `category` | `categories` |
| `Person` | `person` | `people` |
| `Report2024` | `report2024` | `report2024s` |

A resource pluralizes its last word by the contract's English plural rules. Uncountable words, `staff` and `media` among them, keep their spelling. A declared ID or label replaces the derived one. Language package paths never enter an ID.

Keys derived from labels follow the same word splitting but keep letters outside ASCII. A tab labelled **Open orders** has the key `open-orders`; **Bài viết** has the key `bài-viết`. Changing such a label changes its key. These keys identify parts of a page, not URL slugs.

## Extension points

Objects are closed unless the contract opens them. Unknown properties on a built-in are refused. `OpenComponent` and `OpenColumn` accept component names that aren't built-ins. A custom field's, column's or entry's `props`, a custom page's `props`, record attributes, filter props, stat values, option-form records, a rich editor's preview config and a render hook's computed values carry the application's data.

A custom component's own `.schema.json` describes its props. An open extension point doesn't relax the built-in definition around it. The Inertia page envelope also allows Inertia's protocol metadata beside its component, props and URL.

## Versioning

The schema version is `v: 1` on resources and schema pages. It is independent of the product's package version and of the documentation line: `0.x` selects the release documentation and `main` the development documentation.

Optional additions and additional built-ins stay within v1. A removed or renamed property, a property that becomes required, a narrowed type or a changed meaning needs a new schema major. A breaking contract starts in `contract/v2/`, and the v1 corpus stays frozen.

A backend writes one version, its own. A renderer reads its own version and the one before it, N-1, so that a renderer of version N still draws the pages of a backend that writes N-1 while the two upgrade. The [frontend conformance suite](frontend-conformance.md) proves it, by rendering the frozen corpus of each version that the renderer reads.

A plugin reads one version only. Its bundle is prebuilt against one release of `@halogenhq/core`, and it receives what the backend writes, so a bundle built for N-1 would read a version N that nothing tested it against. A plugin's declared schema version, and the version that each of its asset modules lists, therefore equal the backend's.

Boot checks compare the renderer's, each plugin's and each asset module's declared schema version with the backend's, and refuse a panel where one differs. The corpus, the presence cases, builder parity and renderer conformance test complementary parts of the same agreement. The TypeScript wire types are generated into `@halogenhq/core` from the contract.

## See also

- Explanation: [Declarations and renderers](../rust/concepts/schema-and-renderers.md)
- How-to: [Implement a renderer](write-a-renderer.md)
- Reference: [What plugins and themes rely on](../rust/getting-started/compatibility.md#what-plugins-and-themes-rely-on)
- Testing: [Frontend conformance](frontend-conformance.md)
