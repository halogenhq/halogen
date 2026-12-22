---
title: Introduction
description: Choose a target, authorize a record action and put it on a resource with a confirmation and a result.
type: explanation
related:
  - actions/placing-actions
  - actions/modals
  - actions/reference
  - getting-started/how-it-works
  - test-and-deploy/test-actions
prerequisites:
  - users-and-access/authorization
filament: Action
api:
  rust: halogen::action::Action
  go: halogenhq.dev/halogen/action.Record
---

An action lets the team perform a task such as cancelling an order. Choose what the handler needs before deciding where to show the trigger.

| Target | Declaration | Typical trigger |
|---|---|---|
| One order | :rust[`Action`]:go[`action.Record`] | Row or record header |
| Each selected order | :rust[`BulkAction`]:go[`action.Bulk`] | Selection bar |
| All allowed orders together | :rust[`BulkCollectionAction`]:go[`action.BulkCollection`] | Selection bar |
| A resource without a record | :rust[`ResourceAction`]:go[`action.Resource`] | List header or toolbar |
| A page or dashboard | :rust[`PageAction`]:go[`action.Page`] | Page header |
| The signed-in user | :rust[`PanelAction`]:go[`action.Panel`] | User menu |
| Unsaved values | :rust[`FormAction`]:go[`action.Form`] | [Form or field](../forms/field-basics.md) |

A [URL action](placing-actions.md#url-actions) opens a destination. A client action changes form state in the browser. Neither runs a server handler.

## Write an action

Start with a registered orders resource. [Generate a record action](../reference/commands.md#makehalogen-action) and its test.

:::rust
```shell
laravel make:halogen-action CancelOrder --resource OrderResource
```
:::

:::go
```shell
laravel make:halogen-action CancelOrder --model Order
```

Use `--dir` to choose a package directory other than `admin`.
:::

Add `--input` for modal fields or `--bulk` for a selection. For a page header, replace :rust[`--resource OrderResource`]:go[`--model Order`] with `--page Reports`.

::include[../../rust/examples/shop/docs/actions/src/index.rs#actions/index/write-an-action-2]{meta='title="src/admin/actions/cancel_order.rs" preview="A Cancel order confirmation for order 10265 with a warning icon, a line on what cancelling does, and a red Cancel order button beside Cancel."'}

::include[../../go/examples/shop/docs/actions/index/admin/cancel_order.go#actions/index/write-an-action-2]{meta='title="admin/cancel_order.go"'}

:rust[`definition`]:go[`Definition`] limits **Cancel order** to open orders. The empty input type :rust[`()`]:go[`struct{}`] leaves the confirmation free of fields. :rust[`authorize`]:go[`Authorize`] checks the [order policy](../users-and-access/authorization.md). :rust[`handle`]:go[`Handle`] saves the status and returns a toast with the order number.

:::rust
Export `CancelOrder` from `crate::admin::actions`. Put `record_actions` in the resource implementation, where you can use `Actions<Self>`.
:::

:::go
Pass `action.NewRecordAction(CancelOrder{})` to the orders resource's `RecordActions`.
:::

Keep **Edit** and **Delete** in the menu when replacing the default actions.

::include[../../rust/examples/shop/docs/actions/src/index.rs#actions/index/write-an-action-3]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/actions/index/admin/orders.go#actions/index/write-an-action-3]{meta='title="admin/orders.go"'}

### Check a request [#what-a-run-checks]

A direct request goes through the same checks as a click. The server looks up the order by its number within the resource scope. A missing order returns `404`. A hidden, disabled or denied action returns `403`.

The server checks password confirmation and rate limits before validating input. Invalid fields return `422`. With write transactions enabled, the server locks the row and checks access again before the handler runs. Propagate errors to roll back the write.

### Call a service [#call-a-service]

A payment request can hold a database lock for seconds. A rollback can't reverse the charge. Set :rust[`without_database_transactions`]:go[`WithoutDatabaseTransactions`] on the action and wrap only the local writes that belong together in :rust[`laravel::db::transaction`]:go[`db.Transaction`]. The handler then runs without the surrounding transaction. Keep the transaction for atomic bulk actions. Form actions and resource actions without a record have no transaction to opt out of.

### Share an action between resources

:::rust
Bind the action to any `ModelResource` with the same model and user. Each resource lists the action separately.
:::

:::go
Each resource for the same model and user can list the same action. The panel checks both types at boot.
:::

::include[../../rust/examples/shop/docs/actions/src/index.rs#actions/index/write-an-action-4]{meta='title="src/admin/actions/cancel_order.rs"'}

::include[../../go/examples/shop/docs/actions/index/several/cancel_order.go#actions/index/write-an-action-4]{meta='title="admin/cancel_order.go"'}

### Check the result

Shop's [action test](../test-and-deploy/test-actions.md) runs shipping as a staff member. It uses the order number as the route key and checks the success toast.

::include[../../rust/examples/shop/docs/actions/tests/samples/index.rs#actions/index/write-an-action-5]{meta='title="tests/mark_as_shipped_action.rs"'}

::include[../../go/examples/shop/docs/actions/index/tests/mark_as_shipped_test.go#actions/index/write-an-action-5]{meta='title="tests/mark_as_shipped_test.go"'}

## Why actions are types [#why-actions-are-types]

As in Filament, a named action can appear in several places. A single type keeps its policy, input and handler together. Moving cancellation from a row to a header keeps the same access check. :rust[The compiler checks that the action implements the resource's trait and that callers supply its input type.]:go[The method types tie the handler to its input. The panel checks that each action fits its placement before serving requests.] An [explicit ID](reference.md) can keep the URL stable through a type rename.

## Guides

- [Placing actions](placing-actions.md) covers menus, links and page headers. Use [key bindings](../panels/command-palette.md#key-bindings) for shortcuts.
- [Modals and confirmation](modals.md) covers input, review and identity checks.
- [Results](results.md) covers downloads, optimistic updates and Undo.
- [Bulk actions](bulk-actions.md) covers selections and partial failures.
- [Queued actions and rate limits](queued-actions.md) covers long runs and repeated requests.

## Reference

The [action reference](reference.md) lists built-in actions, their abilities and the writes you can replace.
