---
title: The schema
description: The JSON contract between Rust builders and a renderer, including page data, record projection, browser reuse and schema versions.
type: explanation
related:
  - concepts/schema-and-renderers
  - concepts/authorization
  - shared/schema
  - getting-started/compatibility
  - extending/renderer-integration
---

The schema describes what a panel page contains: fields, table columns, actions, layouts and their options. Rust builds that description and a renderer draws it. Understanding this boundary helps you control what reaches a user's browser and what custom components can depend on.

## Builders and their serialized values

A builder produces a typed value that Halogen serializes through `halogen-schema`. For example, these fields describe a product's SKU and category:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::{Form, Select, TextInput};

use crate::models::{Category, Product};

fn form(form: Form<Product>) -> Form<Product> {
    form.components((
        TextInput::new(Product::sku).label("SKU").required().max_length(32),
        Select::relationship(Product::category_id, Category::name)
            .label("Category")
            .searchable()
            .required(),
    ))
}
# fn main() {}
```

The form includes the following JSON keys; other default field properties are omitted from this illustration:

```json
{
  "columns": { "default": 1, "md": 2 },
  "components": [
    {
      "component": "TextInput",
      "maxLength": 32,
      "name": "sku",
      "label": "SKU",
      "required": true
    },
    {
      "component": "Select",
      "relationship": { "titleAttribute": "name" },
      "name": "category_id",
      "label": "Category",
      "required": true,
      "searchable": true
    }
  ]
}
```

Schema keys use camelCase. Field names and record attributes retain the model's column names, so `maxLength` and `category_id` can appear together. Labels are resolved in the request's locale before the schema is sent.

## Schema and page data

The schema is part of an Inertia response's props. The page's component name, such as `Halogen/Resources/Index` or `Halogen/Resources/Edit`, identifies the screen to draw. Its props contain three kinds of information:

| Kind | Contents |
|---|---|
| Shared state | Panel branding and navigation, the panel user, translations and notification state |
| Resource description | Labels, slug, form, table, infolist and schema version `v` |
| Request data | Records, permitted operations, query state, heading, counts and widget results |

Flash data carries feedback such as toasts from the preceding write. Rust defines the schema and page-prop types; generated TypeScript in `@halogenhq/core` gives the renderer the same definitions. The renderer's page map must cover every built-in page name. Test helpers decode page props into their Rust types.

## The data boundary

Record projection limits the attributes sent to a page. A list projects its table values; record pages project the values their form or infolist uses, together with identifying information. Declaring a model column alone does not expose it. Password values and fields excluded from model serialization stay out of the ordinary projection.

Field authorization narrows that projection for the requesting user. `visible_for` removes a denied field and its value; `editable_for` can leave a field visible but read-only. The server also ignores unauthorized input during a save. [`without_projection`](../forms/field-authorization.md) opts into sending whole model records and therefore requires reviewing everything the model serializes.

Policies, hooks and display closures execute on the server. The browser receives their results, such as an action's availability or a cell's icon. Declarative conditions such as `visible_when` are serialized as expressions so the form can react to typing; the server evaluates them again when validating input.

Relationship options are fetched through the related resource's scope and authorization. They are request data rather than an unrestricted copy of the related table. A submitted key outside the permitted choices fails validation.

## Reuse in the browser

Halogen hashes the visible resource schema to form the key of an Inertia `once` prop. The browser can reuse that value across the resource's list, create and record pages. A change to the visible schema, including translated labels or field access, produces a different key.

Reuse avoids transferring the description on every visit; it does not preserve an authorization decision on the server. Each request still applies its checks. Page props can also enter browser history, which the panel encrypts by default and clears at logout.

## The version promise

The schema version is `1`, carried as `v` on resources and schema pages. It identifies the JSON contract separately from a package release. Within a schema version, additions must be optional in payloads; a breaking shape change requires a major Halogen release.

The renderer declares the schema version it supports. A mismatch fails the panel's boot check. The contract also requires rendering the preceding schema version when one exists. From 1.0, renamed keys remain readable for one minor release, with migration instructions in the [upgrade guide](../upgrade/index.md).

The generated conformance corpus covers built-in components and their states. Renderers run that corpus, and checksums guard its frozen contents. The write events and their field-change payloads belong to the contract too. [Schema reference](../../shared/schema.md) and [Version support](../getting-started/compatibility.md) describe the definitions and release policy.

## Why it works this way

Separating description from drawing lets a renderer implement the browser UI without changing resource declarations. Filament's Blade and Livewire rendering ties that work to its server views; Halogen's data boundary also supports [other clients](three-doors.md) and tests of the values a user receives.

Generating TypeScript from Rust keeps wire definitions together. Building the visible schema on the server keeps withheld values out of browser inspection. The trade-off is a larger initial description, which the `once` prop lets subsequent visits reuse.

## See also

- Concept: [Renderers and the frontend](schema-and-renderers.md)
- How-to: [Control who sees and changes a field](../forms/field-authorization.md)
- Reference: [Schema](../../shared/schema.md)
- Reference: [Version support](../getting-started/compatibility.md)
- Reference: [The renderer contract](../extending/renderer-integration.md)
