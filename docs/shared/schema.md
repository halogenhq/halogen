---
title: "Schema structure, identifiers and versioning"
description: The JSON schema, naming rules, extension points and version guarantees shared by every backend and renderer.
type: reference
related:
  - shared/pages
  - shared/records
  - shared/renderer-contract
  - shared/support-policy
---

The schema describes the components a panel displays. The [contract](https://github.com/halogenhq/halogen/blob/main/contract/README.md) also describes page props, records and the protocols around them. Both editions emit the same JSON; every renderer reads it.

## Structure

`contract/v1/` contains JSON Schema 2020-12 documents. File-relative references resolve offline; the documents have no `$id`. `schema.schema.json` defines resources, forms, tables, infolists, actions, widgets and expressions. The other files define their page context.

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
| `Widget` | Stats, chart, table or custom widget declaration |
| `Expr` | Data describing a condition evaluated on both sides |

The contract specifies each built-in's required properties. A renderer must follow the tag's definition rather than infer options from another built-in.

## Property names and presence

Schema and page-prop names are camelCase. Record attributes keep their column names. Paginator metadata and query strings keep their documented snake_case spelling.

An optional field can be omitted. A nullable field can contain `null`. Neither implies the other. For an optional nullable prop such as a list's `recordModal`, these fragments differ:

```json
[
  {},
  { "recordModal": null }
]
```

The first fragment supplies no replacement for the prop. The second explicitly supplies no modal. Deferred, optional, once and partial props depend on preserving that distinction. A required nullable field, such as `query.search`, must still appear.

Integers crossing the wire fit within `-9007199254740991` through `9007199254740991`. Counts have their own nonnegative bounds. Larger record keys use strings; see [Records](records.md).

## Identifiers

IDs are lowercase ASCII letters and digits separated by single dashes. Resource slugs, action IDs, widget names, page slugs and cluster slugs share this grammar. An invalid ID or a duplicate within its scope is rejected before requests are served.

The naming rule splits declared names into words. A capital starts a word after a lowercase letter or digit. A capital run stays together until its final capital begins a lowercase word. Digits join the preceding word.

| Declared name | ID | Resource slug |
|---|---|---|
| `OrderItem` | `order-item` | `order-items` |
| `HttpLog`, `HTTPLog` | `http-log` | `http-logs` |
| `Category` | `category` | `categories` |
| `Person` | `person` | `people` |
| `Report2024` | `report2024` | `report2024s` |

A resource pluralizes its final word using the contract's English plural rules. Uncountable words, including `staff` and `media`, retain their spelling. Explicit IDs and labels replace derived ones. Language package paths never enter an ID.

Keys derived from labels follow the same word splitting but retain non-ASCII letters. A tab labelled **Open orders** has key `open-orders`; **Bài viết** has key `bài-viết`. Changing such a label changes its key. These keys identify page parts rather than URL slugs.

## Extension points

Objects are closed unless the contract explicitly opens them. Unknown properties on a built-in are rejected. `OpenComponent` and `OpenColumn` accept non-built-in component names. Custom field, column and entry `props`, custom-page `props`, record attributes, filter props, stat values, option-form records, rich-editor preview config and computed render-hook values carry application data.

A custom component's own `.schema.json` describes its props. An open extension point doesn't relax the surrounding built-in definition. The Inertia page envelope also permits Inertia's protocol metadata beside its component, props and URL.

## Versioning

The schema version is `v: 1` on resources and schema pages. It is independent of the product's package version and the documentation line. `0.x` selects release documentation; `main` selects development documentation.

Optional additions and additional built-ins stay within v1. Removed or renamed properties, required additions, narrowed types and changed meanings require a schema major. A breaking contract starts in `contract/v2/`; the v1 corpus remains frozen. Renderers accept the preceding schema major as well as the one they implement.

Boot checks compare the renderer's and asset modules' declared schema versions with the backend's. The corpus, presence cases, builder parity and renderer conformance test complementary parts of the same agreement. TypeScript wire types are generated into `@halogenhq/core` from the contract.

## See also

- Explanation: [Declarations and renderers](../rust/concepts/schema-and-renderers.md)
- How-to: [Implement a renderer](write-a-renderer.md)
- Testing: [Frontend conformance](frontend-conformance.md)
