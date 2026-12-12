---
title: Ship orders with an action
description: Ship open orders from a row or selection, show the status immediately and report which orders the policy skipped.
type: tutorial
related:
  - actions/write-an-action
  - tutorial/view-page
  - tutorial/tests
prerequisites:
  - tutorial/orders
---

Give Sam a **Mark as shipped** action on an order and on a selection. If a selection includes an order that has already arrived, only the open order should ship.

![Shop's order rows with the shipping action beside the row menu.](../../../art/orders-light.webp)

## Before you start

Finish [Connect customers, products and orders](orders.md). Keep `OrderList` and the status enum. Sign in as Sam and find an order under **Pending**.

## A policy decides whether an order can ship

Add a shipping ability to the policy file. It reads the order's current status each time the [action](../actions/write-an-action.md) asks for permission.

::include[../../../go/examples/shop/policies/policies.go#tutorial/actions/1]{meta='title="policies/policies.go"'}

Both roles can ship Pending and Processing orders. The ability refuses Shipped, Delivered and Cancelled orders, even on a direct request.

## The typed action records the shipment

In package `admin`, give the action an empty input type because Sam has nothing else to enter.

::include[../../../go/examples/shop/docs/tutorial/admin/mark_as_shipped.go#tutorial/actions/2]{meta='title="admin/mark_as_shipped.go"'}

`Optimistic` applies the status patch to the row while the request runs. The server sets the shipment time and saves both values. A refusal rolls back the optimistic change. A successful run on order 10320 shows **Order #10320 shipped.**

## Open orders offer the action

Create a file alongside the order list. Start with `OrderList()` so the form, columns and tabs stay in place.

::include[../../../go/examples/shop/docs/tutorial/actions/admin/orders.go#tutorial/actions/3]{meta='title="admin/order_pages.go"'}

In `Panel`, replace `OrderList()` with `Orders()`, keeping `Customers()`. Run `go test ./admin`. Choose **Mark as shipped** on your pending order, then find the same number under **Shipped**.

## A selection has per-record results

Add the bulk action to the single-record action file. Both actions call the same policy, use the same row patch and write through `ship`.

::include[../../../go/examples/shop/docs/tutorial/admin/mark_as_shipped.go#tutorial/actions/4]{meta='title="admin/mark_as_shipped.go"'}

Insert the toolbar registration before `return orders` in `Orders`.

::include[../../../go/examples/shop/docs/tutorial/admin/order_pages.go#tutorial/actions/5]{meta='title="admin/order_pages.go"'}

On **All**, select one pending and one delivered order. Run **Mark as shipped**. The server checks each order, ships the open one and leaves the delivered one alone. The selection clears and the warning reads **Mark as shipped: done for 1, skipped 1.**

The [request tests](tests.md) will check both stored statuses as well as the warning.

## What you built

- A shipping rule shared by both team roles.
- A row action with immediate feedback and a server timestamp.
- A bulk action that reports skipped orders.

## Next

[Show an order](view-page.md)
