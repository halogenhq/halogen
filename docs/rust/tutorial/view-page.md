---
title: Show an order
description: Add a read-only order infolist and an items relation manager, with an item resource and policy.
type: tutorial
related:
  - resources/pages
  - resources/relation-managers
  - infolists/text-entry
  - tutorial/dashboard
prerequisites:
  - tutorial/actions
---

Let the team open an order to read the customer's details and check the lines. They'll use **View** to inspect the order and **Edit** to correct a quantity or price.

![Orders list where the team opens the row menu.](../../../art/orders-light.webp)

## Before you start

Complete [Ship orders with an action](actions.md). Keep the order editor, table and both shipping actions throughout this chapter.

## An infolist presents the order

The example places `infolist` in a resource with a one-field form and table. Bring `Infolist` and `TextEntry` into your orders module from `halogen::entries`. Copy the `infolist` method into your existing `OrderResource`.

::include[../../../rust/examples/shop/docs/tutorial/src/view_page.rs#tutorial/view-page/1]{meta='title="src/admin/resources/orders.rs"'}

The [infolist](../../infolists/index.md) reads the customer name through `Order::customer`. The status badge uses the same labels and colours as the table. A missing shipment time displays **Not shipped**.

## The list links to the View page

Import `ViewAction` from `halogen::action`. Replace `record_actions` to put **View** first in the menu and keep the shipping button beside it.

::include[../../../rust/examples/shop/src/admin/resources/orders.rs#tutorial/view-page/2]{meta='title="src/admin/resources/orders.rs"'}

Open **View** on a pending order. Look for the order number, total and shipment placeholder. Both roles can view it because the [View page](../../resources/pages.md#view-page) uses the update check when the policy has no separate view rule.

## Items have a policy and resource

In `src/models/order.rs`, keep the existing `OrderItem` declaration shown below and add its policy and factory. Use the local `Order` and merge the other imports. The factory makes a one-unit line with a generated unit price.

::include[../../../rust/examples/shop/docs/tutorial/src/view_page.rs#tutorial/view-page/3]{meta='title="src/models/order.rs"'}

Export `OrderItemPolicy` and `OrderItemFactory` beside `OrderItem`. Define an item resource with searchable order and product choices. Set `navigation = false` to keep the sidebar focused on orders.

::include[../../../rust/examples/shop/src/admin/resources/order_items.rs#tutorial/view-page/4]{meta='title="src/admin/resources/order_items.rs"'}

Declare the `order_items` module and export `OrderItemResource` from `src/admin/resources/mod.rs`. Run `cargo check`. The item policy lets staff delete a line even though only an admin can delete an order.

## The record page includes its lines

Declare `pub mod relation_managers;` in `src/admin/mod.rs`. In `src/admin/relation_managers/mod.rs`, declare `mod items;` and `pub use items::ItemsRelationManager;`.

Bind the [relation manager](../../resources/relation-managers.md) to `Order::items`. The current order supplies the parent key, so the form asks only for product, quantity and price.

::include[../../../rust/examples/shop/src/admin/relation_managers/items.rs#tutorial/view-page/5]{meta='title="src/admin/relation_managers/items.rs"'}

This compact resource shows where to register the manager. Add the `RelationManagers` and `ItemsRelationManager` imports and the `relation_managers` method to your full resource. Keep the infolist and actions.

::include[../../../rust/examples/shop/docs/tutorial/src/view_page.rs#tutorial/view-page/6]{meta='title="src/admin/resources/orders.rs"'}

Keep your module declarations and register `OrderItemResource` in `panel()` after the other resources.

::include[../../../rust/examples/shop/docs/tutorial/src/view_page.rs#tutorial/view-page/7]{meta='title="src/admin/mod.rs"'}

Open **View** and check the products, quantities and unit prices under **Items**. Switch to **Edit** and add a line. It belongs to the order you're editing.

Shop stores the order total separately. Changing lines doesn't recalculate it. Adjust the total yourself in this exercise. For a store that calculates totals, put that calculation and the line changes in the same transaction.

## What you built

- A read-only order summary with shipment details.
- A **View** command in the row menu.
- An item resource with its own policy and factory.
- An **Items** table that takes its parent from the open order.

## Next

[Build the shop's dashboard](dashboard.md)
