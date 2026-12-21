---
title: Connect customers, products and orders
description: Link orders to customers and products, load the sales seed and give the team a tab for each order status.
type: tutorial
related:
  - tables/saved-views
  - forms/validation
  - tutorial/actions
prerequisites:
  - tutorial/customers
---

Find an order by customer name, see how many lines to pack and open the **Pending** tab to plan the next shipment.

![Shop's orders list with status tabs, customer names, line counts and totals.](../../../art/orders-light.webp)

## Before you start

Finish [Manage customers](customers.md). Keep `Contacts`, both catalog resources and the status helpers. The sales seed uses the products you created in the catalog chapter.

## Orders and items have storage

Generate the migrations in dependency order.

```shell
laravel make:migration create_orders_table
laravel make:migration create_order_items_table
```

Keep each generated filename, registration and imports for `context` and `go.laravel.com/schema`. Replace the two functions.

::include[../../../go/examples/shop/database/migrations/migrations.go#tutorial/orders/1]{meta='title="database/migrations/create_orders_table.go"'}

::include[../../../go/examples/shop/database/migrations/migrations.go#tutorial/orders/2]{meta='title="database/migrations/create_order_items_table.go"'}

The order number is unique. Each line stores the unit price at purchase, so a catalog price change leaves past sales intact. Deleting an order also deletes its lines.

## The relation graph has typed models

Add the status, order and item declarations in package `models`. The number identifies the order in URLs. `IsOpen` groups Pending and Processing for the shipping action.

::include[../../../go/examples/shop/docs/tutorial/orders/models/order.go#tutorial/orders/3]{meta='title="models/order.go"'}

Inside `Customer`, add the orders and the field that receives their count.

::include[../../../go/examples/shop/models/customer.go#tutorial/orders/4]{meta='title="models/customer.go"'}

Inside `Product`, add the lines that refer to it.

::include[../../../go/examples/shop/models/catalog.go#tutorial/orders/5]{meta='title="models/catalog.go"'}

Add the order abilities beside the customer abilities and give tests a factory that creates the required customer.

::include[../../../go/examples/shop/policies/policies.go#tutorial/orders/3]{meta='title="policies/policies.go"'}

::include[../../../go/examples/shop/database/factories/order.go#tutorial/orders/3]{meta='title="database/factories/order.go"'}

Run `go build ./...`. The order form and table will use the same `Customer` relation, and `ItemsCount` will hold the number of lines, independent of the quantity on each line.

## Seeded sales populate the workflow

Copy [Shop's sales seeder](https://github.com/halogenhq/halogen/blob/main/go/examples/shop/database/seeders/sales.go) to `database/seeders/` and adjust the model import. It uses the catalog seeder's `slug` function. Replace `database` so sales run last.

::include[../../../go/examples/shop/database/seeders/seeders.go#tutorial/orders/6]{meta='title="database/seeders/seeders.go"'}

:::warning
This reset deletes the contacts and other changes you made by hand. Use only the disposable development database.
:::

```shell
laravel migrate:fresh --seed
```

You have sixty customers and 320 orders spanning six months. Each order has one to three lines.

## The panel shows customer choices and status tabs

Create the list in package `admin`. The searchable select displays customer names and writes `customer_id`. The table uses the related name for search and sorting.

::include[../../../go/examples/shop/docs/tutorial/admin/orders.go#tutorial/orders/7]{meta='title="admin/orders.go"'}

Keep `Contacts` and add this function to the same customer resource file. It reuses the form and policy and replaces the table with one that counts orders.

::include[../../../go/examples/shop/docs/tutorial/admin/customers.go#tutorial/orders/8]{meta='title="admin/customers.go"'}

In `Panel`, replace `panel.Resources(Contacts())` with this registration. Keep the groups and both catalog resources.

::include[../../../go/examples/shop/docs/tutorial/admin/chapters_test.go#tutorial/orders/9]{meta='title="admin/panel.go"'}

Run `go test ./admin` and open **Orders**. The most recent orders appear first. **Pending** and **Processing** have counts. Select a [status tab](../../tables/saved-views.md#tabs) and inspect the query string.

Return to **All**, search for `10320` and note the customer's name. Search for that name, then open Edit and try the customer search. In **Customers**, sort by **Orders** to see who orders most often.

## What you built

- Orders with a customer, a total and individual product lines.
- A repeatable sales history.
- A count of orders per customer and lines per order.
- A searchable order list with status tabs.

## Next

[Ship orders with an action](actions.md)
