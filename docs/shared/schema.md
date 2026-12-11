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

The schema describes the components a panel displays. The [contract](https://github.com/halogenhq/halogen/blob/main/contract/README.md) also defines page props, records and their surrounding protocols. Both editions emit the same JSON for renderers to read.

## Structure

`contract/v1/` holds JSON Schema 2020-12 documents with file-relative references that resolve offline and no `$id`. `schema.schema.json` defines resources, forms, tables, infolists, actions, widgets and expressions. The other files define page context and protocols.

A form contains tagged components. This value is a complete form, separate from the Inertia page that carries it:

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
| `Expr` | A condition evaluated in the browser and on the server |

Each built-in has its own required properties. Renderers follow the tag's contract definition without inferring options from other built-ins.

## Property names and presence

Schema and page-prop names are camelCase. Record attributes keep their column names. Paginator metadata and query strings keep their documented snake_case spelling.

Optional fields may be absent; nullable fields may contain `null`. These are independent choices. For the optional nullable `recordModal` prop of a list, these fragments mean different things:

```json
[
  {},
  { "recordModal": null }
]
```

The first fragment supplies no replacement for the prop. The second explicitly supplies no modal. Deferred, optional, once and partial props depend on that distinction. Required nullable fields, such as `query.search`, must still appear.

Wire integers fit within `-9007199254740991` through `9007199254740991`; counts also have nonnegative bounds. Larger record keys travel as strings, as the [records reference](records.md) describes.

## Identifiers

Resource slugs, action IDs, widget names, page slugs and cluster slugs use lowercase ASCII letters and digits separated by single dashes. Invalid IDs and IDs repeated within their scope are refused before the panel serves a request.

The naming rule splits declared names into words. A capital after a lowercase letter or digit starts a word. A run of capitals stays together until its last capital begins a lowercase word. Digits join the preceding word.

| Declared name | ID | Resource slug |
|---|---|---|
| `OrderItem` | `order-item` | `order-items` |
| `HttpLog`, `HTTPLog` | `http-log` | `http-logs` |
| `Category` | `category` | `categories` |
| `Person` | `person` | `people` |
| `Report2024` | `report2024` | `report2024s` |

Resource slugs pluralize the last word using the contract's English rules. Uncountable words, including `staff` and `media`, retain their spelling. Declared IDs and labels replace derived ones. Language package paths never enter an ID.

Label-derived keys use the same word splitting while keeping letters outside ASCII. **Open orders** gives a tab the key `open-orders`; **Bài viết** gives it `bài-viết`. Changing the label changes its key. These keys identify page parts rather than URL slugs.

## Extension points

Objects are closed unless the contract opens them. Built-ins reject unknown properties. `OpenComponent` and `OpenColumn` accept component names outside the built-ins.

Application data can appear in custom field, column, entry and page `props`; record attributes; filter props; stat values; option-form records; rich editor preview config; and computed render hook values. A custom component's `.schema.json` defines its own props. These extension points don't relax the surrounding built-in definition. The Inertia page envelope also accepts Inertia's protocol metadata beside its component, props and URL.

## Versioning

Resources and schema pages carry `v: 1`. This schema version is independent of product package versions and documentation lines. `0.x` selects release documentation; `main` selects development documentation.

Optional additions and additional built-ins stay within v1. Removing or renaming a property, making it required, narrowing its type or changing its meaning requires another schema major. A breaking contract starts in `contract/v2/`, while the v1 corpus stays frozen.

A backend writes its own version. A renderer reads its own version and the preceding version, N-1. This lets a version N renderer draw pages from an N-1 backend during an upgrade. The [frontend conformance suite](frontend-conformance.md) checks every supported version's frozen corpus.

Plugins read one version. A prebuilt bundle uses one release of `@halogenhq/core` and consumes the backend's output. A bundle built for N-1 has no tested support for version N. Its declared schema version and each asset module's version must therefore equal the backend's.

Boot checks compare the renderer's, each plugin's and each asset module's declared schema version with the backend's. A mismatch prevents the panel from booting. The corpus, presence cases, builder parity and renderer conformance check separate parts of this agreement. The TypeScript wire types in `@halogenhq/core` are generated from the contract.

## See also

- Explanation: [Declarations and renderers](../rust/concepts/schema-and-renderers.md)
- How-to: [Implement a renderer](write-a-renderer.md)
- Reference: [What plugins and themes rely on](support-policy.md#what-plugins-and-themes-rely-on)
- Testing: [Frontend conformance](frontend-conformance.md)
