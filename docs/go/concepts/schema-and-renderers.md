---
title: Declarations, the schema and the renderer
description: Understand what the server declares, what crosses the wire and when your application needs frontend code.
type: explanation
related:
  - shared/schema
  - extending/asset-modules
  - concepts/type-safety
  - getting-started/compatibility
---

A product form starts with a Go declaration. The server describes the controls, resolves their labels in the reader's language and sends the schema and values as Inertia props. The renderer draws the form. The server checks permissions and validates each submission.

## Declarations produce descriptions

Builders take pointers to the fields of a Laravel Go model and produce schema values. This form binds a product's SKU and category:

::include[../../../go/examples/shop/docs/concepts/schema-and-renderers/admin/products.go#concepts/schema-and-renderers/1]{meta='title="admin/products.go"'}

The browser receives field names, labels and options such as `maxLength`. A field's name is its column's, so `category_id` stays snake_case whatever the Go field is called. Labels from a catalog are resolved in the request's locale before serialization. An icon travels as its name and its [drawing](../../shared/catalog.md#drawings), so the browser needs no request to show it.

Functions, policies and hooks remain server code. Their answers can enter page props; their code doesn't. Expressions passed to `VisibleWhen` are data that both the browser and the server evaluate.

## One contract for every language

The hand-written JSON Schema files under `contract/v1` define the wire. They cover the UI schema, pages, shared props, records, errors, query strings, uploads and broadcasts. Go's types in `halogenhq.dev/halogen/schema` implement that contract on `encoding/json/v2`; their tests validate every frozen case against a copy of the contract that the package embeds, and read each one into its type and back. Core's TypeScript types are generated from the contract, with no backend language as their source.

`v: 1` identifies the schema version independently of a module release. Additions within a schema version must preserve existing payloads; incompatible wire changes require another version. The renderer reports the version its bundle draws through its `Schema` method. The panel's `Register` refuses a renderer built for another version, naming the renderer, the version it was built for and this Halogen's, so the application doesn't start.

The frozen corpus lives in `conformance/corpus`. Builder parity checks that Go's declarations reproduce its cases, as Rust's do. Renderer conformance checks that the browser draws them. Presence cases separately protect the difference between an absent prop, a `null` prop and a supplied value.

## Schema and request values

| Payload | Purpose |
|---|---|
| Resource schema | Slug, labels, form, table, infolist and action definitions |
| Record data | Projected attributes and identifying values |
| Request state | Query, abilities, headings, counts and widget results |
| Shared props | Panel shell, user, navigation and the URL of the locale's messages |
| Flash | Feedback from the operation leading to the page |

A partial response can omit a prop without clearing its value. Go keeps a prop that allows both absence and `null` in `schema.Nullable[T]`, whose zero value is absent and which writes `null` only when it holds null. Collapsing the two states would change how Inertia reuses props.

Record projection follows what the page declares. A list's row holds its route key, its record title attribute and the table's columns, and an edit or View page's record its route key, its title attribute and the fields of its form or infolist. A field of the model that no page names never reaches the browser. Field authorization narrows values further: a field with `VisibleFor` leaves itself and its value out for a user whom the ability refuses, and a field with `EditableFor` shows that user its value read-only and never writes it.

## Embedded rendering and extensions

The panel names its renderer with `Renderer(react.New())`, and registers it. The `halogenhq.dev/halogen/react` package embeds the built assets of `@halogenhq/react` with `//go:embed`, so a deployed panel serves them from its binary, under `/vendor/halogen-react/`. Ordinary Go resource changes need neither a Node server nor a frontend build.

Frontend work is appropriate for a custom component, custom page, custom element, theme or asset module. Its build belongs to your extension, which the panel loads with `AssetModules` and `Theme`. The server still declares props and checks access. The shared guides cover the browser half, starting with [Draw custom fields, columns, entries and hook content](../../extending/custom-components.md#draw).

CI copies the renderer bundle from `packages/react/dist/panel` to `go/react/dist`. It also copies Lucide's drawings and both [interface catalogs](../../panels/languages.md) into the backend package. English and Vietnamese come from `packages/core/lang`. The server merges any application overrides before the browser loads the messages.

## Reuse and the reason for the boundary

The visible resource schema supplies the content hash for an Inertia `once` prop, keyed `halogen.schema.<slug>.<hash>`. Changes to labels or field access change that hash. Reusing a description avoids sending it repeatedly, while every request still checks access.

## Why it works this way

A neutral contract lets different backends and renderers agree on observable behaviour. Halogen for Laravel Rust and Halogen for Laravel Go emit the same schema, and one renderer draws both. It also makes projection testable without a browser. A renderer must implement that contract and its conformance suite; choosing another renderer is more work than replacing a stylesheet.

PHP Filament's Blade and Livewire drawing sits closer to server components. Halogen uses a serialized boundary so presentation can vary independently of typed declarations. Its initial schema has a transfer cost, which browser reuse reduces on subsequent visits.

## See also

- Reference: [Schema structure, identifiers and versioning](../../shared/schema.md)
- Reference: [Renderer requirements](../../shared/renderer-contract.md)
- Explanation: [Types, boot checks and request checks](type-safety.md)
- How-to: [Run and develop a panel](../getting-started/development.md)
