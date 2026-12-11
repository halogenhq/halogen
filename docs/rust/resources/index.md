---
title: Resources
description: Declare a model’s list, forms and View page in Rust, with typed columns, policy checks and scoped reads.
type: explanation
related:
  - resources/create-a-resource
  - resources/authorization
  - forms
  - tables
prerequisites:
  - concepts/schema-and-renderers
filament: Resource
---

A resource gives a model a place in the panel: a searchable list, forms for creating and editing records, and a View page. Declare its fields, columns and actions in Rust. Halogen builds the routes and page data, then sends [the schema](../concepts/schema-and-renderers.md) to the renderer.

```mermaid
flowchart LR
    Model[Model and typed columns] --> Resource[Resource]
    Resource --> List[List]
    Resource --> Form[Create and Edit]
    Resource --> View[View]
```

## A resource in one block

This customer resource defines the form and list together:

```rust,standalone_crate {title="src/admin/resources/customers.rs" preview="A Customers list with a New customer button, a search field and sortable Name, Country and Orders columns over two customers."}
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

The macro declares `CustomerResource`. Register it with `.resource::<CustomerResource>()` on the panel. At `/admin`, its routes are `/admin/customers`, `/admin/customers/create`, `/admin/customers/{key}/edit` and `/admin/customers/{key}`.

## The model and its typed columns

A resource's model is a Laravel for Rust `#[model]` struct. Builders bind to its column constants, such as `Customer::name`, and to its relations, such as `Customer::orders`, with no other declaration. Their types constrain the components: a toggle can't bind to a text column, and a customer's form can't bind to a product's column.

Records use the model's route key in URLs. Shop's orders use `number`, so an order opens at `/admin/orders/10263/edit`. A key that can't be parsed answers `404`.

## Where the pages come from

`form` supplies the [fields](../forms/index.md) for Create and Edit. `table` supplies the list's [columns](../tables/index.md), filters and tabs. The View page shows the form read-only unless `infolist` supplies [entries](../infolists/index.md). The resource's action functions place [actions](../actions/index.md) in rows, toolbars and headers.

Page data contains the attributes those components need. Unused model columns stay on the server.

## Guarded on every read and write

The resource calls its policy for each operation. [Authorize a resource](authorization.md) describes the abilities; [Scope the records a user sees](scoping.md) limits which records can reach them.

A save validates the writable fields before applying model setters. Hooks surround the write, and record events carry its outcome. [The life of a write](../concepts/writes.md) explains that sequence.

## Guides

- [Create a resource](create-a-resource.md)
- [Customize the List page](list-page.md)
- [Customize the Create and Edit pages](edit-page.md)
- [Add a View page](view-page.md)
- [Authorize a resource](authorization.md)
- [Scope the records a user sees](scoping.md)
- [Set labels, URLs and navigation](labels-and-urls.md)
- [Manage records in modals](simple-resources.md)
- [Manage related records](relation-managers.md)
- [Add pages under a record](record-pages.md)
- [Nest a resource under its parent](nested-resources.md)
- [Show records as a tree](../forms/tree-selects.md)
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

- [`#[halogen::resource]`](definition.md): arguments, functions and generated helpers.
