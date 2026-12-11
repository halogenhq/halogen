---
title: Declarations, the schema and the renderer
description: Understand what the server declares, what crosses the wire and when your application needs frontend code.
type: explanation
related:
  - shared/schema
  - extending/renderer-integration
  - concepts/authorization
  - getting-started/compatibility
---

A declaration describes the controls and operations a page offers. The schema carries that description to a renderer, which draws it in the browser. Keeping those responsibilities distinct lets you extend presentation without moving authorization into frontend code.

## Declarations produce descriptions

Builders accept Laravel for Rust's typed columns and produce schema values. This form binds a product's SKU and category:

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


The browser receives field names, labels and options such as `maxLength`. Model attribute names retain their column spelling, so `category_id` remains snake_case. Translated labels are resolved for the request before serialization.

Closures, policies and hooks remain server code. Their answers can enter page props; their implementations do not. Expressions supplied through `visible_when` are data that both the browser and server evaluate.

## One contract for both editions

The hand-written JSON Schema files under `contract/v1` define the wire. They cover the UI schema, pages, shared props, records, errors, query strings, uploads and broadcasts. Rust's serde types in `halogen-schema` implement that contract. Core's TypeScript types are generated from the contract, with no backend language as their source.

`v: 1` identifies the schema version independently of a package release. Additions within a schema version must preserve existing payloads; incompatible wire changes require another version. The renderer declares the version its bundle understands, and panel boot rejects a mismatch.

The frozen corpus lives in `conformance/corpus`. Builder parity checks that declarations reproduce its cases. Renderer conformance checks that the browser draws them. Presence cases separately protect the difference between an absent prop, a `null` prop and a supplied value.

## Schema and request values

| Payload | Purpose |
|---|---|
| Resource schema | Slug, labels, form, table, infolist and action definitions |
| Record data | Projected attributes and identifying values |
| Request state | Query, abilities, headings, counts and widget results |
| Shared props | Panel shell, user, navigation and translations |
| Flash | Feedback from the operation leading to the page |

A partial response can omit a prop without clearing its value. Rust represents a prop allowing both absence and null as `Option<Option<T>>` with serde's double-option handling. Collapsing the two states would change Inertia reuse behaviour.

Record projection follows what the page declares. A column on a model doesn't automatically expose its value. Field authorization narrows values further. Opting out of projection requires reviewing the model's complete serialized output.

## Embedded rendering and extensions

The panel chooses `halogen_react::React` with `Panel::renderer`. The `halogen-react` crate embeds the built assets from `@halogenhq/react`; a deployed panel serves them from its binary. Ordinary Rust resource changes require neither a Node server nor a frontend build.

Frontend work is appropriate for a custom component, custom page, custom element, theme or asset module. Its build belongs to your extension. The server still declares props and checks access. Use the [renderer integration guide](../extending/renderer-integration.md) for the server half and the shared frontend guides for browser implementation.

In this repository, `packages/react/dist/panel` is the renderer build output and `rust/halogen-react/dist` is its CI-managed crate copy. The framework-free catalog lives at `packages/core/lang/en.json`, with a CI copy carried by the Rust crate.

## Reuse and the reason for the boundary

The visible resource schema supplies the content hash for an Inertia `once` prop. Changes to labels or field access change that hash. Reusing a description avoids sending it repeatedly, while every request still checks access.

## Why it works this way

A neutral contract lets different backends and renderers agree on observable behaviour. It also makes projection testable without a browser. A renderer must implement that contract and its conformance suite; choosing another renderer is more work than replacing a stylesheet.

PHP Filament's Blade and Livewire drawing sits closer to server components. Halogen uses a serialized boundary so presentation can vary independently of typed declarations. Its initial schema has a transfer cost, which browser reuse reduces on subsequent visits.

## See also

- How-to: [Build an asset module](../extending/asset-modules.md)
- How-to: [Control field access](../forms/field-authorization.md)
- Reference: [The schema](../../shared/schema.md)
- Testing: [Snapshot schemas](../testing/resources.md)
