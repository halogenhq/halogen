---
title: Replace a write
description: Replace model writes for a resource or one built-in action while keeping authorization, validation, hooks and events.
type: how-to
related:
  - concepts/writes
  - resources/lifecycle-hooks
  - actions/built-in-actions
  - resources/record-stores
prerequisites:
  - concepts/writes
---

Implement the write itself when an order needs a store-assigned number or deletion must retain a customer row. Halogen still runs the surrounding [write checks](../concepts/writes.md). For work before or after the operation, use [hooks](lifecycle-hooks.md).

## Replace creation

`OrderResource::create_record` consumes validated `FormData<Order>` and returns the order saved by `create!`. The form collects the customer, total, destination and placement time. The helper supplies the number.

::include[../../../rust/examples/shop/docs/resources-data/src/replacing_writes.rs#resources/replacing-writes/1]{meta='title="src/admin/resources/orders.rs"'}

Your function must supply every required column. The boot check leaves that responsibility to `create_record`.

The helper adds one to the last order's number. Two concurrent requests can read the same number. Use a database sequence or another atomic allocator for concurrent orders.

## Replace saving or deletion

Implement only the operations you need. Each function can be async.

| Function | Arguments in order | Return type for a model `M` |
|---|---|---|
| `create_record` | Form data, user | `laravel::Result<M>` |
| `save_record` | Stored record, form data, user | `laravel::Result<M>` |
| `delete_record` | Record, user | `laravel::Result<()>` |

This `delete_record` uses `update!` to replace the name and email and clear the phone. The row remains available to orders that reference it.

::include[../../../rust/examples/shop/docs/resources-data/src/replacing_writes.rs#resources/replacing-writes/2]{meta='title="src/admin/resources/customers.rs"'}

Other columns, including addresses, remain intact. Review every stored field before using this pattern for personal data removal.

Resource replacements apply to pages, modals and built-in actions. Imports use the create and save replacements. With `delete_record`, you decide whether to remove the row or move it to trash.

## Retain the surrounding guarantees

Halogen checks access, locks and versions before calling your function. Validation, mutations and before hooks still run where applicable. A stale save never reaches your function.

After success, Halogen synchronizes relationships, advances an explicit version counter, dispatches events and runs after hooks. Required transactions cover your code too. Defer external effects until commit if they depend on success.

For column-owned records, the data includes the current tenant key. Returning another tenant's record produces `403`.

## Replace one action's write

To change only the row menu's **Delete** operation, pass `Self::erase` to `DeleteAction::delete_with`. This version keeps the standard **Edit** action.

::include[../../../rust/examples/shop/docs/resources-data/src/replacing_writes.rs#resources/replacing-writes/3]{meta='title="src/admin/resources/customers.rs"'}

The callbacks take the same arguments as their resource counterparts. Other placements and import rows keep their resource behavior.

Use `create_with` for manager creation and attach the returned record to its owner. Use `save_with` for manager or simple edit modals. An Edit action that opens a page rejects it at boot. Managers can also define replacements for the whole manager.

## Respect other resource kinds

[Nested resources](nested-resources.md) supply the parent key and reject `create_record`. A [record store](record-stores.md) handles writes itself and rejects model write replacements.

Test a successful replacement and one that returns an error. Check the stored data after rollback.

## See also

- Reference: [Built-in actions](../actions/built-in-actions.md)
- Explanation: [The schema and its renderers](../concepts/schema-and-renderers.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
