---
title: Ship orders with an action
description: Add typed shipping operations with order-state authorization, an optimistic row update and per-record bulk outcomes.
type: tutorial
related:
  - actions
  - actions/bulk-actions
  - actions/results
  - test-and-deploy/test-actions
prerequisites:
  - tutorial/orders
---

Give the team a **Mark as shipped** button on each open order. Add the same operation to the selection toolbar so staff can ship several orders together.

![The orders list where the team chooses orders to ship.](../../../art/orders-light.webp)

## Before you start

Finish [Connect customers, products and orders](orders.md). You'll use `OrderStatus::is_open`, the shipment timestamp and the orders list.

## A policy decides whether an order can ship

Add `ship` to `OrderPolicy` in the order module. The example shows the whole policy. Keep your existing models and factory, and use the local `Order` type in place of importing it again.

::include[../../../rust/examples/shop/docs/tutorial/src/actions.rs#tutorial/actions/1]{meta='title="src/models/order.rs"'}

Both roles may ship a pending or processing order. For any other status the ability returns **Only a pending or processing order ships.** The [action](../../actions/index.md#write-an-action) asks this question again when the user runs it.

## The typed action records the shipment

Declare `pub mod actions;` in `src/admin/mod.rs`. In `src/admin/actions/mod.rs`, declare `mod mark_as_shipped;` and re-export `MarkAsShipped`. Implement `Action<OrderResource>` in the action file.

::include[../../../rust/examples/shop/docs/tutorial/src/actions.rs#tutorial/actions/2]{meta='title="src/admin/actions/mark_as_shipped.rs"'}

`Input = ()` means the user has nothing to fill in. `authorize` calls `OrderPolicy::ship`. The handler passes the mutable order to `ship`, which writes the status and server time together. For order 10263, success produces **Order #10263 shipped.**

The [optimistic patch](../../actions/results.md#optimistic) changes only the displayed status while the request runs. The response supplies the saved state. A refusal rolls back the preview.

## Open orders offer the action

Import `MarkAsShipped` from `crate::admin::actions` and `Actions`, `ActionGroup`, `EditAction` and `DeleteAction` from `halogen::action`. Add `record_actions` to `OrderResource` alongside `form` and `table`.

::include[../../../rust/examples/shop/docs/tutorial/src/actions.rs#tutorial/actions/3]{meta='title="src/admin/resources/orders.rs"'}

Choose **Mark as shipped** on a pending row. The shipping button sits outside the menu that holds **Edit** and **Delete**. Check the toast, then find the order under **Shipped**.

## A selection has per-record results

Replace the action file with both implementations. `BulkAction<OrderResource>` borrows the input and returns `laravel::Result<()>` for each order. Halogen combines those outcomes into one report.

::include[../../../rust/examples/shop/docs/tutorial/src/actions.rs#tutorial/actions/4]{meta='title="src/admin/actions/mark_as_shipped.rs"'}

Re-export `MarkSelectedAsShipped` beside `MarkAsShipped`. Import it in the orders resource along with `BulkActions` and `DeleteBulkAction` from `halogen::action`. Add `toolbar_actions` beside `record_actions`.

::include[../../../rust/examples/shop/src/admin/resources/orders.rs#tutorial/actions/5]{meta='title="src/admin/resources/orders.rs"'}

On **All**, select one pending and one delivered order. Choose **Mark as shipped** in the toolbar. Both actions use the same policy, so the delivered order stays delivered. Check the shipped and skipped counts in the toast. The selection clears on completion.

The [tests](tests.md) check the response and read back the saved orders.

## What you built

- A shipping ability shared by both actions.
- A row action that records the shipment time and confirms the order number.
- An immediate status change while the server handles the request.
- A bulk operation that skips orders the policy refuses.

## Next

[Show an order](view-page.md)
