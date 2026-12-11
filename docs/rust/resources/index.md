---
title: Resources
description: Declare a model’s list, forms and View page in Rust, with typed columns, policy checks and scoped reads.
type: explanation
related:
  - resources/create-a-resource
  - resources/definition
  - resources/authorization
  - testing/resources
prerequisites:
  - concepts/schema-and-renderers
filament: Resource
---

A resource gives records a list, creation and editing forms, and a read-only View page. Its declaration connects [the schema and renderer](../concepts/schema-and-renderers.md) to typed columns, policies and record queries.

Choose a model resource for database records or a record store for another data source. Choose full pages for substantial forms and simple-resource modals for short, repeated edits.

```mermaid
flowchart LR
    Model[Model and typed columns] --> Resource[Resource]
    Resource --> List[List]
    Resource --> Form[Create and Edit]
    Resource --> View[View]
```

## Record workflow

Declare the form and table together:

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

Register `CustomerResource` on the panel. The model's route key identifies records; Shop uses customer IDs, product slugs and order numbers. Fields, columns and entries select the attributes sent to the browser. Unused model columns stay on the server.

Create and Edit share `form`; List uses `table`; View uses an `infolist` or a read-only rendering of the form. Policies authorize operations, while query scopes determine which records can be reached.

## Why it works this way

The resource keeps the record workflow in one declaration, as Filament's resource does. Typed column builders make invalid model/component combinations compiler errors. The versioned schema lets the renderer draw the same workflow without model-specific client pages. Writes repeat policy checks and validation on the server.

## Guides

- [Define and register a resource](create-a-resource.md).
- Customize [List](list-page.md), [Create](create-page.md), [Edit](edit-page.md) and [View](view-page.md).
- [Authorize operations](authorization.md) and [scope records](scoping.md).
- [Set labels, URLs and navigation](labels-and-urls.md).
- [Manage records in modals](simple-resources.md).
- [Manage related records](relation-managers.md), [add record pages](record-pages.md) or [nest a resource](nested-resources.md).
- [Enable global search](global-search.md) and [place widgets](widgets.md).
- [Run write hooks](lifecycle-hooks.md), [replace writes](replacing-writes.md) and [handle concurrent edits](stale-saves.md).
- [Delete, trash and restore](soft-deletes.md).
- [Export](exports.md) and [import records](imports.md).
- [Offer another view](lenses.md) or [use other data](record-stores.md).
- [Link to pages and actions](linking.md) and [keep activity history](activity-log.md).

## Reference

- [Resource definition](definition.md): arguments, functions and capability traits.

[Test resource pages and writes](../testing/resources.md) checks the workflow from the user's perspective.


## See also

- How-to: [Build a page from fields, tables and widgets](../pages/schema-pages.md)
- Explanation: [What the compiler and boot check catch](../concepts/type-safety.md)
- Testing: [Smoke-test every resource](../testing/smoke-tests.md)
