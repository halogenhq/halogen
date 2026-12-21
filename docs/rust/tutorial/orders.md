---
title: Connect customers, products and orders
description: Create order and item models, connect their relations and add customer choices, counts and status tabs.
type: tutorial
related:
  - forms/relationship-select
  - tables/saved-views
  - tables/text-column
  - tutorial/actions
prerequisites:
  - tutorial/customers
---

Let the team find an order by number or customer name. Each row shows the number of lines, the total and the order's progress. Status tabs separate the orders waiting for work.

![Order list with customer names, item counts, totals and tabs for each status.](../../../art/orders-light.webp)

## Before you start

Finish [Manage customers](customers.md). Keep the registered customer and catalog resources. The sales seed needs the products you created earlier.

## Orders and items have storage

Generate `create_orders_table` and `create_order_items_table` migrations in that order. Give each order a unique number and a customer. Index placement time both on its own and within a status.

::include[../../../rust/examples/shop/database/migrations/0001_01_01_000006_create_orders_table.rs#tutorial/orders/1]{meta='title="database/migrations/0001_01_01_000006_create_orders_table.rs"'}

Store the price paid on each item so a later catalog edit leaves the sale intact. Deleting the order deletes its lines.

::include[../../../rust/examples/shop/database/migrations/0001_01_01_000007_create_order_items_table.rs#tutorial/orders/2]{meta='title="database/migrations/0001_01_01_000007_create_order_items_table.rs"'}

## The relation graph has typed models

Define both models in `src/models/order.rs`. Use the number as the order's route key. `OrderStatus::is_open` groups pending and processing orders for the [shipping rule](actions.md).

::include[../../../rust/examples/shop/docs/tutorial/src/orders.rs#tutorial/orders/3]{meta='title="src/models/order.rs"'}

Export `Order`, `OrderItem`, `OrderStatus`, `OrderPolicy` and `OrderFactory` from the models module. The factory creates a customer for each order and leaves the initial status to the database.

Use this customer module to add `Customer::orders`. It includes the contact policy and factory from the last chapter.

::include[../../../rust/examples/shop/docs/tutorial/src/orders.rs#tutorial/orders/4]{meta='title="src/models/customer.rs"'}

In the product module, add `HasMany` and `OrderItem` to your imports. Keep the enum, policy and factory. The model below imports `ProductStatus` for a separate module. Use the local enum where you've already defined it.

::include[../../../rust/examples/shop/docs/tutorial/src/orders.rs#tutorial/orders/5]{meta='title="src/models/product.rs"'}

Run `cargo check`. You can follow `Customer::orders` to an order, `Order::items` to its lines and `OrderItem::product` to the catalog.

## Seeded sales populate the workflow

Copy [Shop's sales seeder](https://github.com/halogenhq/halogen/blob/main/rust/examples/shop/database/seeders/sales.rs) into `database/seeders/`. Declare `mod sales;` and `pub use sales::sales;`. Define `ago` beside the default seeder so `sales.rs` can import it from its parent module.

::include[../../../rust/examples/shop/docs/tutorial/tests/samples/orders.rs#tutorial/orders/6]{meta='title="database/seeders/mod.rs"'}

:::warning
Run `laravel migrate:fresh --seed` only on Shop's disposable database. It drops all tables, including contacts you entered in the panel.
:::

The seed creates sixty customers and 320 orders over six months. Each line points to a product, which is why `catalog` runs before `sales`.

## The panel shows customer choices and status tabs

In `OrderResource`, use a [relationship select](../../forms/relationship-select.md) to search customer names and store `Order::customer_id`. Build the [tabs](../../tables/saved-views.md#tabs) from status filters and show counts on the two open statuses.

::include[../../../rust/examples/shop/docs/tutorial/src/orders.rs#tutorial/orders/7]{meta='title="src/admin/resources/orders.rs"'}

The customer resource determines which choices the user can reach. The server checks the submitted key too. The list shows a customer's name above the shipping country. **Items** counts lines, so a line with three units counts once.

Use the reverse relation in `CustomerResource`. Keep the contact form and add a sortable `TextColumn::count(Customer::orders)` to the table.

::include[../../../rust/examples/shop/docs/tutorial/src/orders.rs#tutorial/orders/8]{meta='title="src/admin/resources/customers.rs"'}

Declare the orders module and export `OrderResource` from `src/admin/resources/mod.rs`. Keep the panel's module declarations and register orders alongside customers.

::include[../../../rust/examples/shop/docs/tutorial/src/orders.rs#tutorial/orders/9]{meta='title="src/admin/mod.rs"'}

Open **Orders**. The most recent orders appear first. Choose **Pending** and check the tab in the URL. Return to **All**, search for a customer and sort by name. Open **Edit** to try the customer search.

Open **Customers** and sort by **Orders**. The server supplies the count without sending every related order to the browser.

## What you built

- Orders and items linked to customers and products.
- Sales data for the list and dashboard.
- A searchable customer choice and counts on both lists.
- Status tabs with badges for work awaiting shipment.

## Next

[Ship orders with an action](actions.md)
