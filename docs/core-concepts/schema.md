---
title: The schema
description: The versioned JSON that a panel's Rust builders produce and its renderer draws, what it holds, what it never holds, and the promise its version keeps.
type: concept
related:
  - core-concepts/frontend
  - core-concepts/authorization
  - reference/schema
  - project/versions
  - extending/renderer-contract
---

Every page of a panel reaches the browser as data, not HTML. Your Rust builders describe the page, Halogen turns the description into JSON, and the renderer draws it. That JSON is the schema. Knowing what goes into it, and what never does, tells you what a user's browser can learn and what a renderer or a plugin may rely on.

## From builders to JSON

A form, a table, an infolist, a widget or an action is a typed Rust value. When a page is requested, Halogen builds it for the user who asked, and serializes it with the types of the `halogen-schema` crate. Two fields of a product's form:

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

become this part of the page's props:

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

Keys are camelCase, with Filament's names where Filament has the concept (`maxLength`, `searchable`). A field's `name` is its column's name, as a record's attributes keep their column names.

## What a page receives

Each page is an Inertia page component, named by its kind: `Halogen/Resources/Index` for a list, `Halogen/Resources/Edit` for an edit page, `Halogen/Dashboard`, `Halogen/Auth/Login`. Its props are Rust types too, so every page's props have one definition:

- **Shared props**, on every page: the panel with its brand, sidebar and user menu, the logged-in user as a typed `PanelUser`, the messages of the request's locale and the bell's unread count. The toasts that the last request flashed come with them.
- **The resource**, on its pages: its labels, slug, form, table and infolist, worded in the request's locale. It carries the schema's version as `v`. Beside it, the page carries its heading and breadcrumbs.
- **The data**: the page of records, or the one record, with what the user may do with each, the list's query, the tab counts, the widgets' data.

The types are generated into TypeScript in `@halogenhq/core`, so a renderer that misses a page or reads a renamed key fails to compile. Halogen's test helpers read every page a test receives into its Rust type, so a key renamed on the server fails a test too.

## What the schema never holds

The schema is built for one user on one request. What that user may not read stays on the server:

- **Columns the resource doesn't show.** `#[halogen::resource]` generates a struct for each resource with the route key, the record's title and the columns its table or form shows, and the pages receive their records as that struct. A column with no field or table column has no place in it, so a `Customer`'s columns that no page shows can't reach the browser by mistake. `PasswordHash` values and the model's `#[serde(skip)]` fields never enter it.
- **Fields hidden from the user.** A field behind `visible_to` is left out of the form, and its value out of the record, for a user the policy method refuses. A field the user may see but not change arrives read-only, and the server ignores what it would send.
- **Policies and closures.** A policy method, a hook, a scope or a closure such as `icon_using` runs on the server, and only its answer is sent: which rows offer Delete, which icon a row shows. A condition that hides a field as the user types, such as `visible_when(field(Order::status).eq(..))`, is the one kind of logic that travels, as data: the browser evaluates it while the user edits, and the server evaluates it again on the values it receives.
- **Options the user may not pick.** A relationship select's options come from the related resource's scoped query, on request, so a user sees only the categories they may view. A key outside those options fails validation.

`without_projection` makes a resource send records whole, as the model serializes them. Use it only for a model whose JSON holds nothing secret.

## The browser keeps what doesn't change

A resource's schema is the same from one visit to the next for the same user and locale. The panel sends it as an Inertia `once` prop, under a key that hashes the schema the user may see. The list, create and edit pages share it, so moving between them sends it once. When a deployment or a change of role changes what the user may see, the key changes and the browser takes the schema again.

The browser keeps every page in its history, props included. The panel encrypts that history and drops the key at logout, so records shown before logout can't be restored from the history after it.

## The version promise

The schema carries a version of its own, `v`, which is `1`. It changes only when the JSON's shape breaks, and only a major release of Halogen may do that.

- **Within a version,** a release only adds keys that a payload may leave out. JSON that an older release produced still renders.
- **The renderer matches the panel.** A renderer names the schema version its bundle draws. A panel refuses to boot with a renderer built for another version, so `halogen` and `halogen-react` of different schema versions never serve a page together.
- **The renderer reads the version before its own,** so a plugin whose components emit the previous version's JSON still renders.
- **CI holds it.** The builders generate a corpus of every built-in component, layout, column, filter and action in each of its states, into `packages/conformance/corpus/v1`, with a checksum file. Every renderer draws the whole corpus in its tests, and a change to a corpus file without its checksum fails, so every change to the contract is reviewed.
- **Renames from 1.0 on** keep the old key readable for one minor release, by the server and the renderer, and the [upgrade guide](../project/upgrade/index.md) lists them.

The write events that your listeners receive, `RecordCreated`, `RecordUpdated`, `RecordDeleted`, `ActionRan` and `BulkActionRan`, are part of the same contract.

## Why it works this way

**Data, not markup.** Filament renders Blade views on the server and Livewire keeps them in step. A schema separates what the panel holds from how it is drawn, which makes three things possible: the same description drives the pages, the [MCP server and the HTTP API](three-doors.md); a second frontend stack can draw it as a [renderer](frontend.md); and tests assert on what a user receives rather than on HTML.

**Typed on both sides.** Rust types generate the TypeScript, so the wire has one definition. A misspelled key is a compile error in Rust or TypeScript, never a blank field in production.

**Built per user, not filtered in the browser.** A browser can be inspected, so hiding a field with CSS or a client-side check protects nothing. The schema leaves out what the user may not see before it is serialized.

The cost is weight: a page's props describe its form and table as well as its data. The `once` prop keeps that cost to the first visit of each resource.

## See also

- Concept: [Renderers and the frontend](frontend.md)
- How-to: [Control who sees and changes a field](../forms/field-authorization.md)
- Reference: [Schema](../reference/schema.md)
- Reference: [Version support](../project/versions.md)
