---
title: Resources
description: Declare a model’s list, forms and View page in Rust, with typed columns, policy checks and scoped reads.
type: explanation
related:
  - resources/create-a-resource
  - resources/definition
  - users-and-access/authorization
  - testing/resources
prerequisites:
  - concepts/schema-and-renderers
filament: Resource
---

Use a resource when users need to find a record, inspect it and make changes. For example, a customer service team can search by name, check an order count and correct an email address.

Start with a Laravel Rust model for database records. For data you fetch elsewhere, implement a [record store](record-stores.md). Choose full pages for a multi-step task or [list modals](simple-resources.md) for short edits.

```mermaid
flowchart LR
    Model[Model and typed columns] --> Resource[Resource]
    Resource --> List[List]
    Resource --> Form[Create and Edit]
    Resource --> View[View]
```

## Record workflow

In `CustomerResource`, the table shows the customer's name, country and order count. The form asks for the email address in place of the count. Both builders take columns from `Customer`.

::include[../../../rust/examples/shop/docs/resources/src/index.rs#resources/index/2]{meta='title="src/admin/resources/customers.rs" preview="A Customers list with a New customer button, a search field and sortable Name, Country and Orders columns over two customers."'}

[Register the resource](create-a-resource.md) to give it routes. The model's route key identifies each record. Shop uses an ID for a customer, a slug for a product and a number for an order.

List uses `table`. Create and Edit share `form`. View displays that form read-only unless you supply an [infolist](../../infolists/index.md).

## Why it works this way

As in Filament, you describe the workflow once per resource. Rust checks that a field accepts its column's type. Halogen sends the [schema](../concepts/schema-and-renderers.md) and the values the page needs to the renderer. You don't write a client page for each model.

A scope limits which records a user can reach. The policy decides what they can do with those records. The server checks access again when they save.

## Guides

- [Generate and register a resource](create-a-resource.md).
- Configure the [List](list-page.md), [Create](create-page.md), [Edit](edit-page.md) and [View](view-page.md) pages.
- [Authorize operations](../../users-and-access/authorization.md) and [scope queries](../../users-and-access/authorization.md#scoping).
- [Choose labels, paths and navigation](labels-and-urls.md).
- [Edit in modals](simple-resources.md).
- Show related records in [relation managers](relation-managers.md), [record pages](record-pages.md) or [nested resources](nested-resources.md).
- [Configure global search](global-search.md) and [add widgets](widgets.md).
- [Run hooks](lifecycle-hooks.md), [replace a write](replacing-writes.md) or [handle concurrent edits](stale-saves.md).
- [Restore or permanently delete records](soft-deletes.md).
- [Export](exports.md) and [import](imports.md) records.
- [Add a lens](lenses.md) or [connect a record store](record-stores.md).
- [Link to actions and pages](linking.md) and [log changes](activity-log.md).

## Reference

[Resource definition](definition.md) lists the macro arguments, methods and capability traits. Use [resource tests](../testing/resources.md) to check what each user can see and save.

## See also

- How-to: [Build a page from fields, tables and widgets](../../panels/pages.md#schema-pages)
- Explanation: [What the compiler and boot check catch](../concepts/type-safety.md)
- Testing: [Smoke-test every resource](../testing/smoke-tests.md)
