---
title: Declarations, the schema and the renderer
description: Understand what the server declares, what crosses the wire and when your application needs frontend code.
type: explanation
related:
  - shared/schema
  - extending/asset-modules
  - users-and-access/authorization
  - getting-started/compatibility
---

A product form starts with a Rust declaration. The server describes the controls, resolves their labels in the reader's language and sends the schema and values as Inertia props. The renderer draws the form. The server checks permissions and validates each submission.

## Declarations produce descriptions

This `form` function takes a `Form<Product>` and returns it with two required fields. Import `Category` as well as `Product` because the select reads its labels from a related model.

::include[../../../rust/examples/shop/docs/concepts/src/schema_and_renderers.rs#concepts/schema-and-renderers/1]{meta='title="src/admin/resources/products.rs"'}

`TextInput` binds the SKU to `Product::sku`. Its length limit appears as `maxLength` in the schema. `Select::relationship` binds the stored key to `Product::category_id` and displays `Category::name`. The user searches by name and submits a key.

The schema uses camel case for options. Record attributes keep their column spelling, so `category_id` retains its underscore. The server resolves translated labels in the request's locale. An icon travels as its name and its [drawing](../../shared/catalog.md#drawings), so the browser needs no request to show it.

A policy, closure or hook runs on the server. The browser can receive the result, such as a default value or permission to edit. An expression passed to `visible_when` travels as data. The browser can evaluate it as the user types and the server can evaluate it again on submission.

## One contract for every language

The [JSON contract](../../shared/schema.md) lives in `contract/v1`. Its files describe the UI schema, page and shared props, records, validation errors, queries, uploads and broadcasts. Rust's serde types in `halogen-schema` implement those definitions. Core generates its TypeScript types from the JSON Schema files.

The schema carries `v: 1` independently of a crate's release number. An addition within a version must leave existing payloads valid. An incompatible change requires another schema version. The panel checks the renderer's declared version at boot and rejects a mismatch.

The frozen examples in `conformance/corpus` serve both ends of a request. Builder tests check that each backend produces the expected description. [Renderer tests](../../shared/write-a-renderer.md#frontend-conformance) draw those same descriptions. Separate cases exercise absent, null and populated values.

## Schema and request values

A user can open two products with identical controls and different values. The page separates the reusable description from the data that belongs to this visit.

| Part | Examples |
|---|---|
| Resource schema | Slug, labels, form, table, infolist and action definitions |
| Record | Projected attributes and identifying values |
| Request state | Filters, abilities, headings, counts and widget results |
| Shared props | Panel shell, user, navigation and the URL of the locale's messages |
| Flash | Toasts or conflict details from the preceding operation |

By default Halogen projects the attributes the page needs. A column's presence on the model alone doesn't expose it. [Field authorization](../../users-and-access/authorization.md#field-authorization) can narrow the projection further. If you disable projection, review everything the model serializes.

On a partial reload, leaving a prop out can preserve its earlier value. Sending `null` can clear it. For props that allow both, Rust uses `Option<Option<T>>` with double-option deserialization. The outer option records presence and the inner one represents the nullable value.

## Embedded rendering and extensions

Select `halogen_react::React` with `.renderer::<halogen_react::React>()`. The crate embeds the bundle built by `@halogenhq/react`. Your deployed binary can serve the panel. Editing an ordinary Rust resource needs no Node server or frontend build.

Build browser assets when you provide a custom component, custom page, custom element, theme or asset module. Keep the prop declaration and access checks on the server. The [renderer integration guide](../../extending/asset-modules.md#renderer-integration) covers registration.

CI copies the renderer bundle from `packages/react/dist/panel` to `rust/halogen-react/dist`. It also copies Lucide's drawings and both [interface catalogs](../../panels/languages.md) into the backend package. English and Vietnamese come from `packages/core/lang`. The server merges any application overrides before the browser loads the messages.

## Reuse and the reason for the boundary

Halogen hashes the visible resource schema for an Inertia `once` prop. Opening another product can reuse the description. If a label changes or a policy removes a field, the visible schema changes and so does the hash.

Each request still checks access. A cached description can't authorize a save or grant access to a record.

## Why it works this way

Filament renders server components through Blade and Livewire. Halogen transfers a description that one renderer can draw for either backend. The first visit pays for that description. Reuse reduces the cost on later visits.

This separation also lets a server test inspect exactly which fields reached the page. To change the appearance of those fields, start with a theme. To supply a renderer, implement the full contract and run the conformance suite.

## See also

- **How-to** [Build an asset module](../../extending/asset-modules.md)
- **How-to** [Control field access](../../users-and-access/authorization.md#field-authorization)
- **Reference** [The schema](../../shared/schema.md)
- **Testing** [Compare role snapshots](../testing/authorization.md#keep-each-roles-view-in-a-snapshot)
