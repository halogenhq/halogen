---
title: Replace a write
description: Replace model writes for a resource or one built-in action while keeping authorization, validation, hooks and events.
type: how-to
related:
  - concepts/writes
  - resources/lifecycle-hooks
  - actions/reference
  - resources/record-stores
prerequisites:
  - concepts/writes
---

Write the record yourself when an order needs a number that the store assigns, or a delete must keep the customer's row. Halogen still runs the [write's checks](../concepts/writes.md) around your code. For work before or after the operation, use [hooks](lifecycle-hooks.md).

## Replace creation

`OrderResource::create_record` takes the validated `FormData<Order>` and returns the order that `create!` saved. The form collects the customer, the total, the destination and the placement time, and the helper supplies the number.

::include[../../../rust/examples/shop/docs/resources-data/src/replacing_writes.rs#resources/replacing-writes/1]{meta='title="src/admin/resources/orders.rs"'}

Your function supplies every column that the model requires, and the boot check leaves that to `create_record`.

The helper adds one to the last order's number, so two requests at once can read the same number. Take a database sequence or another atomic allocator for orders that arrive together.

## Replace saving or deletion

Each replacement is a hook of `ResourceHooks`, an `async fn` that you write only for the operations you replace.

| Hook | Arguments in order | Return type for a model `M` |
|---|---|---|
| `create_record` | Form data, user | `laravel::Result<M>` |
| `save_record` | Stored record, form data, user | `laravel::Result<M>` |
| `delete_record` | Record, user | `laravel::Result<()>` |

This `delete_record` replaces the name and the email with `update!` and clears the phone. The row stays for the orders that reference it.

::include[../../../rust/examples/shop/docs/resources-data/src/replacing_writes.rs#resources/replacing-writes/2]{meta='title="src/admin/resources/customers.rs"'}

The other columns, the addresses among them, keep their values. Review every stored field before you take this pattern to erase personal data.

A resource's replacements apply to its pages, its modals and its built-in actions. Imports take the create and save replacements. With `delete_record`, you decide whether the row goes or moves to the trash.

## Retain the surrounding guarantees

Halogen checks the access, the form's lock and the version before it calls your function. Validation, the mutation hooks and the before hooks still run, and a stale save never reaches your function.

After it succeeds, Halogen syncs relationships, advances an explicit version counter, runs the after hooks and dispatches the events. A transaction that the write needs covers your code too, so defer the external effects that depend on success until commit.

For records that a column ties to a tenant, the data holds the current tenant's key, and a record of another tenant returned is a `403`.

## Replace one action's write

To change the row menu's **Delete** alone, pass `Self::erase` to `DeleteAction::delete_with`. `erase` is a function of the resource in an `impl CustomerResource` of its own. This version keeps the standard **Edit** action.

::include[../../../rust/examples/shop/docs/resources-data/src/replacing_writes.rs#resources/replacing-writes/3]{meta='title="src/admin/resources/customers.rs"'}

The callbacks take the same arguments as the resource's replacements. A record's Delete runs the first Delete by its name: the rows', then the edit and View pages' headers'. The headers' **Delete** therefore erases too, as do the deletes of the [HTTP API](../../integrations/http-api.md) and the [MCP server](../../integrations/mcp-server.md). The bulk Delete and the import rows keep the resource's write.

`create_with` replaces a relation manager's create, which attaches the returned record to its owner. `save_with` replaces the save of a manager's or a simple resource's edit modal, and the boot check refuses it on an Edit action that opens a page. A manager replaces its own writes with the same hooks of `RelationManagerHooks`.

## Respect other resource kinds

A [nested resource](nested-resources.md) supplies the parent's key and refuses `create_record`. A [record store](record-stores.md) writes through its store, and `StoreHooks` has no replacement.

Test a replacement that succeeds and one that returns an error, and check the stored data after the rollback.

## See also

- Reference: [Built-in actions](../../actions/reference.md#built-in-actions)
- Explanation: [The schema and its renderers](../concepts/schema-and-renderers.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
