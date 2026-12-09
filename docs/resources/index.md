---
title: Resources
description: A resource puts a model in the panel, with a list, create, edit and View pages that its policy guards on every read and write.
type: concept
related:
  - resources/create-a-resource
  - resources/authorization
  - forms
  - tables
prerequisites:
  - core-concepts/schema
filament: Resource
---

A resource puts one model in the panel. Shop's team works with orders, customers, products and categories, and each of them is a resource: a list to find records in, pages to create and edit them, and a View page to read one. You declare a resource in Rust, as an `impl` block under `#[halogen::resource]`, and Halogen writes the routes, the handlers, the policy checks and the pages' data from it. You write no frontend code for it.

## A resource in one block

This shortened customer resource declares a form and a searchable list:

```rust,standalone_crate {title="src/admin/resources/customers.rs"}
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Customer, CustomerPolicy};

#[halogen::resource(
    model = Customer,
    policy = CustomerPolicy,
    record_title_attribute = Customer::name
)]
impl CustomerResource {
    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            TextInput::new(Customer::name).required().max_length(255),
            TextInput::new(Customer::email).email().required().unique(),
            TextInput::new(Customer::country).required().max_length(100),
        ))
    }

    fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns((
            TextColumn::new(Customer::name).sortable().searchable(),
            TextColumn::new(Customer::country).sortable(),
            TextColumn::count(Customer::orders).label("Orders").sortable(),
        ))
    }
}
# fn main() {}
```

The macro declares `pub struct CustomerResource`, and `.resource::<CustomerResource>()` on the panel registers it. The panel then serves `/admin/customers`, `/admin/customers/create`, `/admin/customers/{key}/edit` and `/admin/customers/{key}`.

## The model and its typed columns

A resource is over a model, and its builders take the model's columns as typed values: `Customer::name`, never the string `"name"`. `halogen::columns!(Customer);`, one line under the model, generates them. A column's Rust type decides which fields and table columns bind to it, so a toggle on a `String` column, or a field of another model, fails to compile.

The panel finds a record by the model's route key. Shop's orders use `#[model(route_key = "number")]`, so an order's edit page is `/admin/orders/10263/edit`. A key that doesn't parse as the route key's type answers `404`.

## Where the pages come from

The block's functions are named after what they declare, and each returns a builder:

- `form` gives the [fields](../forms/index.md) of the create and edit pages;
- `table` gives the list's [columns](../tables/index.md), filters, search and tabs;
- `infolist`, when you declare it, gives the [entries](../infolists/index.md) of the View page, which otherwise shows the form read-only;
- `record_actions`, `toolbar_actions` and the header functions list the [actions](../actions/index.md) on each page.

Together they make [the schema](../core-concepts/schema.md), which the panel sends to the renderer. Each page receives only the values it shows, so a column that no field, entry or table column names stays on the server.

## Guarded on every read and write

`policy` names the model's policy, and the resource calls it before every read and write: `view_any` for the list, `create`, `update` for the edit page, `delete`. A missing method is a compile error. A scope narrows which records reach the policy at all. [Authorize a resource](authorization.md) and [Scope the records a user sees](scoping.md) cover both.

Writes go through the model's setters, one per field the user may change, after the form's rules pass. Hooks run around them, and every write dispatches an event. [The life of a write](../core-concepts/writes.md) follows one from the click to the toast.

## Guides

- [Create a resource](create-a-resource.md)
- [Customize the List page](list-page.md)
- [Customize the Create and Edit pages](create-and-edit-pages.md)
- [Add a View page](view-page.md)
- [Authorize a resource](authorization.md)
- [Scope the records a user sees](scoping.md)
- [Set labels, URLs and navigation](labels-and-urls.md)
- [Manage records in modals](simple-resources.md)
- [Manage related records](relation-managers.md)
- [Add pages under a record](record-pages.md)
- [Nest a resource under its parent](nested-resources.md)
- [Show records as a tree](trees.md)
- [Make records findable from global search](global-search.md)
- [Add widgets to a resource's pages](widgets.md)
- [Run code before and after a write](lifecycle-hooks.md)
- [Replace a write](replacing-writes.md)
- [Handle concurrent edits](stale-saves.md)
- [Delete, trash and restore records](soft-deletes.md)
- [Export records](exports.md)
- [Import records](imports.md)
- [Offer other views of a resource](lenses.md)
- [Build a resource over other data](record-stores.md)
- [Link to a resource's pages](linking.md)

## Reference

- [`#[halogen::resource]`](resource-attribute.md): every argument and function a resource takes, with its default.
