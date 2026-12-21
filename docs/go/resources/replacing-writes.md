---
title: Replace a write
description: Write a resource's records through your own functions, for the resource or one built-in action, inside its authorization, validation, hooks and events.
type: how-to
related:
  - concepts/writes
  - resources/lifecycle-hooks
  - actions/reference
  - resources/record-stores
prerequisites:
  - concepts/writes
---

Write the record yourself when an order needs a number that the store assigns, or a delete must keep the customer's row. Halogen still runs the [write's checks](../concepts/writes.md) around it. For work before or after the operation, use [hooks](lifecycle-hooks.md).

## Replace creation

`CreateRecordFunc` takes the order that the form's valid values fill, and returns the order that it created. The form collects the customer, the total, the destination and the placement time, and `nextNumber` supplies the number before `model.Create` saves it.

::include[../../../go/examples/shop/docs/resources/replacing-writes/admin/orders.go#resources/replacing-writes/1]{meta='title="admin/orders.go"'}

Your function sets every column that the model requires and the form leaves out, so the boot check of the required columns leaves them to it. The create page goes to the record that the function returns.

`nextNumber` adds one to the last order's number, so two requests at once can read the same number. Take a database sequence or another atomic allocator for orders that arrive together.

## Replace saving or deletion

Each replacement is a setter of `*halogen.Resource` that takes a function, which you set only for the operations you replace.

| Setter | Arguments after the context | Returns |
|---|---|---|
| `CreateRecordFunc` | The record that the form fills | `(*M, error)` |
| `SaveRecordFunc` | The record as it is stored, and the form's columns as `db.Values` | `error` |
| `DeleteRecordFunc` | The record | `error` |

`SaveRecordFunc` receives the columns by name, as `model.Update` takes them and as `MutateBeforeSave` changed them. It saves them and reads them back into the record.

This `DeleteRecordFunc` replaces the name and the email with `model.Update` and clears the phone. The row stays for the orders that reference it.

::include[../../../go/examples/shop/docs/resources/replacing-writes/admin/customers.go#resources/replacing-writes/2]{meta='title="admin/customers.go"'}

The other columns, the addresses among them, stay as they are. Review every stored field before you take this pattern to erase personal data.

A resource's replacements apply to its pages, its modals, its editable cells and its built-in actions, the bulk Delete included. Import rows take the create and save replacements. With `DeleteRecordFunc`, you decide whether the row goes, stays or moves to the trash.

## Retain the surrounding guarantees

Halogen checks the access, the form's lock and the version before it calls your function. Validation, the mutation hooks and the before hooks still run, and a stale save never reaches your function.

After it succeeds, Halogen advances the resource's `Version` column when your function doesn't, runs the after hooks and dispatches the events. A transaction that the write needs covers your code too, so defer the external effects that depend on success until the commit.

For records that a column ties to a tenant, the record that your function receives holds the current tenant's key. A created record of another tenant, or a save that leaves the record to one, is a `403`.

## Replace one action's write

To change the row menu's **Delete** alone, pass `erase` to the built-in action's `DeleteFunc`. This version keeps the standard **Edit** beside it in the menu.

::include[../../../go/examples/shop/docs/resources/replacing-writes/erase/customers.go#resources/replacing-writes/3]{meta='title="admin/customers.go"'}

The function takes the same arguments as the resource's replacement, and the boot refuses one over another model. A record's Delete runs the first Delete by its name: the rows', then the edit and View pages' headers'. The headers' **Delete** therefore erases too, as do the deletes of the [MCP server](../../integrations/mcp-server.md) and the [HTTP API](../../integrations/http-api.md), while the bulk Delete and the import rows keep the resource's write.

`action.NewCreateAction().CreateFunc` replaces a relation manager's create, which relates the returned record to its owner. `action.NewEditAction().SaveFunc` replaces the save of a manager's or a simple resource's edit modal, and the boot refuses it on an Edit action that opens a page. A relation manager replaces its own writes with its `CreateRecordFunc`, `SaveRecordFunc` and `DeleteRecordFunc`.

## Respect other resource kinds

A [nested resource](nested-resources.md) sets the parent's key on the record before `CreateRecordFunc` receives it. A [record store](record-stores.md) writes through its store, and `StoreResource` has no replacement.

Test a replacement that succeeds and one that returns an error, and check the stored data after the rollback.

## See also

- Reference: [Built-in actions](../../actions/reference.md#built-in-actions)
- How-to: [Run code around a write](lifecycle-hooks.md)
- Explanation: [The life of a write](../concepts/writes.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
