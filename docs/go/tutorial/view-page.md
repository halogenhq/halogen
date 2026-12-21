---
title: Show an order
description: Give the team a read-only order summary and a list of the lines to pack, with editing under the same order.
type: tutorial
related:
  - resources/pages
  - infolists
  - tutorial/dashboard
prerequisites:
  - tutorial/actions
---

Open an order from its row to check the customer, total and shipment time. The **Items** tab will show which products to pack.

![Shop's orders list with a menu for each order.](../../../art/orders-light.webp)

## Before you start

Finish [Ship orders with an action](actions.md). Keep the row and bulk shipping actions. Make the following changes inside `Orders` in `admin/order_pages.go`.

## An infolist presents the order

Import `halogenhq.dev/halogen/entries`, `halogenhq.dev/halogen/form` and `halogenhq.dev/halogen/schema`. Insert the [infolist](../../infolists/index.md) after `orders := OrderList()`.

::include[../../../go/examples/shop/docs/tutorial/admin/order_pages.go#tutorial/view-page/1]{meta='title="admin/order_pages.go"'}

The customer entry reads the related name. The status badge uses the list's labels and colours. An open order with no shipment time shows **Not shipped**.

## The list links to the View page

Replace the `RecordActions` call. Leave `ToolbarActions` in place.

::include[../../../go/examples/shop/docs/tutorial/admin/order_pages.go#tutorial/view-page/2]{meta='title="admin/order_pages.go"'}

Choose **View** in a row's menu. Both roles can open the [View page](../../resources/pages.md#view-page) because the order policy allows both to update it and supplies no separate View ability.

## Items have a policy and resource

Keep the `OrderItem` model from the orders chapter. Add these functions to the policy file so both roles can maintain lines even though only an admin can delete an entire order.

::include[../../../go/examples/shop/policies/policies.go#tutorial/view-page/3]{meta='title="policies/policies.go"'}

Give each test line its own order and product.

::include[../../../go/examples/shop/database/factories/order_item.go#tutorial/view-page/3]{meta='title="database/factories/order_item.go"'}

Create the resource in package `admin`. Its own form asks for an order and a product. `WithoutNavigation` keeps it out of the sidebar.

::include[../../../go/examples/shop/admin/order_items.go#tutorial/view-page/4]{meta='title="admin/order_items.go"'}

## The record page includes its lines

Add a [relation manager](../../resources/relation-managers.md) for `Order.Items`. In this form the open order supplies the parent, so Sam only chooses the product, quantity and unit price.

::include[../../../go/examples/shop/admin/items.go#tutorial/view-page/5]{meta='title="admin/items.go"'}

In `Orders`, register the manager before `return orders`.

::include[../../../go/examples/shop/docs/tutorial/admin/order_pages.go#tutorial/view-page/6]{meta='title="admin/order_pages.go"'}

In `Panel`, replace the registration for orders and customers with the following call. Keep the catalog registration.

::include[../../../go/examples/shop/docs/tutorial/admin/panel.go#tutorial/view-page/7]{meta='title="admin/panel.go"'}

Run `go test ./admin`. Open an order's **View** page and check the quantities on **Items**. Open **Edit** for the same order and add a line. Return to **View** and check that it appears there.

Shop records the total separately. When you change a line, adjust the total on the order yourself.

## What you built

- A View action alongside Edit and Delete.
- A read-only summary of the order and shipment.
- A relation manager for the current order's lines.

## Next

[Build the shop's dashboard](dashboard.md)
