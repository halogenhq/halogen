---
title: Customers and Orders
description: Give the team a list of orders to work through and a page for each order.
type: tutorial
related:
  - tutorial/catalog
  - tutorial/actions-and-dashboard
  - tables/tabs-and-saved-views
  - resources/managing-relationships
---

## Introduction

In the [last chapter](catalog.md) you gave Shop its catalog. In this one Sam gets what he works with all day: the customers, their orders and what to pack for each one.

![The orders list of Shop, with customers, items, totals and a tab for each status.](../../art/orders-light.webp)

## Customers

### Creating the model

Create a migration for the customers:

```sh
laravel make:migration create_customers_table
```

Each customer needs a unique email. The phone number is optional:

::include[../../rust/examples/shop/database/migrations/0001_01_01_000003_create_customers_table.rs#getting-started/tutorial-orders/customers-1]{meta='title="database/migrations/0001_01_01_000003_create_customers_table.rs"'}

::include[../../go/examples/shop/database/migrations/migrations.go#getting-started/tutorial-orders/customers-1]{meta='title="database/migrations/create_customers_table.go"'}

:::rust
Then add the model, its policy and its factory. Both roles may edit a customer, and only an admin may delete one:
:::

:::go
Then add the model:
:::

::include[../../rust/examples/shop/docs/getting-started/src/tutorial_orders.rs#getting-started/tutorial-orders/customers-2]{meta='title="src/models/customer.rs"'}

::include[../../go/examples/shop/docs/getting-started/tutorial-orders/customers/models/customer.go#getting-started/tutorial-orders/customers-2]{meta='title="models/customer.go"'}

:::go
Add a factory for it:
:::

::include[../../go/examples/shop/database/factories/customer.go#getting-started/tutorial-orders/customers-2]{meta='title="database/factories/customer.go"'}

:::go
Both roles may edit a customer, and only an admin may delete one:
:::

::include[../../go/examples/shop/policies/policies.go#getting-started/tutorial-orders/customers-2]{meta='title="policies/policies.go"'}

:::rust
Declare `mod customer;` in `src/models/mod.rs` and export its three types. Then run the migration:
:::

:::go
Then run the migration:
:::

```sh
laravel migrate
```

### Creating the resource

The list shows the email under the name, which helps when two customers have the same name:

::include[../../rust/examples/shop/docs/getting-started/src/tutorial_orders.rs#getting-started/tutorial-orders/customers-3]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/getting-started/tutorial/admin/customers.go#getting-started/tutorial-orders/customers-3]{meta='title="admin/customers.go"'}

:::rust
Declare `mod customers;` in `src/admin/resources/mod.rs` and export `CustomerResource`. Then add a **Sales** group to the panel and register the resource:
:::

:::go
Add a **Sales** group to the panel, above the line that adds **Catalog**, and register the resource:
:::

::include[../../rust/examples/shop/docs/getting-started/src/tutorial_orders.rs#getting-started/tutorial-orders/customers-4]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/getting-started/tutorial/admin/chapters_test.go#getting-started/tutorial-orders/customers-4]{meta='title="admin/panel.go"'}

The panel also turns off the seconds in every date and time field. You will use one for the orders.

Sign in as Sam, open **Customers** and add one. Try to add another with the same email, and the form tells you that it is taken.

## Orders

An order belongs to a customer and has a line for each product they bought. Each line keeps the price that the customer paid, so a later price change doesn't touch old orders.

### Creating the tables

Create both migrations, the orders first:

```sh
laravel make:migration create_orders_table
laravel make:migration create_order_items_table
```

This is the orders table:

::include[../../rust/examples/shop/database/migrations/0001_01_01_000006_create_orders_table.rs#getting-started/tutorial-orders/1]{meta='title="database/migrations/0001_01_01_000006_create_orders_table.rs"'}

::include[../../go/examples/shop/database/migrations/migrations.go#getting-started/tutorial-orders/1]{meta='title="database/migrations/create_orders_table.go"'}

And this one holds the lines:

::include[../../rust/examples/shop/database/migrations/0001_01_01_000007_create_order_items_table.rs#getting-started/tutorial-orders/2]{meta='title="database/migrations/0001_01_01_000007_create_order_items_table.rs"'}

::include[../../go/examples/shop/database/migrations/migrations.go#getting-started/tutorial-orders/2]{meta='title="database/migrations/create_order_items_table.go"'}

### Writing the models

An order goes through five statuses. It is open while it is pending or processing, and you will use :rust[`is_open`]:go[`IsOpen`] in the next chapter to decide what may ship:

::include[../../rust/examples/shop/docs/getting-started/src/tutorial_orders.rs#getting-started/tutorial-orders/3]{meta='title="src/models/order.rs"'}

::include[../../go/examples/shop/docs/getting-started/tutorial-orders/orders/models/order.go#getting-started/tutorial-orders/3]{meta='title="models/order.go"'}

:::go
The whole team may take and change orders, and only an admin may delete one:
:::

::include[../../go/examples/shop/policies/policies.go#getting-started/tutorial-orders/3]{meta='title="policies/policies.go"'}

:::go
The factory makes an order for your tests:
:::

::include[../../go/examples/shop/database/factories/order.go#getting-started/tutorial-orders/3]{meta='title="database/factories/order.go"'}

:::rust
Declare `mod order;` in `src/models/mod.rs` and export `Order`, `OrderItem`, `OrderStatus`, `OrderPolicy` and `OrderFactory`.

The customer needs to know its orders, so that the list can count them. Replace the customer file with this one, which adds the relationship:
:::

:::go
The customer needs to know its orders, so that the list can count them. Add these fields to `Customer`:
:::

::include[../../rust/examples/shop/docs/getting-started/src/tutorial_orders.rs#getting-started/tutorial-orders/4]{meta='title="src/models/customer.rs"'}

::include[../../go/examples/shop/models/customer.go#getting-started/tutorial-orders/4]{meta='title="models/customer.go"'}

:::rust
Do the same for the product. Replace only the struct, and keep the enum, the policy and the factory in the file. Import `HasMany` from `laravel::model` and `OrderItem` from `crate::models`:
:::

:::go
Do the same for `Product`:
:::

::include[../../rust/examples/shop/docs/getting-started/src/tutorial_orders.rs#getting-started/tutorial-orders/5]{meta='title="src/models/product.rs"'}

::include[../../go/examples/shop/models/catalog.go#getting-started/tutorial-orders/5]{meta='title="models/catalog.go"'}

### Filling the store with sales

:::rust
Copy [sales.rs](https://github.com/halogenhq/halogen/blob/main/rust/examples/shop/database/seeders/sales.rs) to `database/seeders/`. It creates 60 customers and 320 orders. Add `mod sales;` and `pub use sales::sales;` to the seeders module, and replace the default seeder. The `ago` function goes beside it:
:::

:::go
Copy [sales.go](https://github.com/halogenhq/halogen/blob/main/go/examples/shop/database/seeders/sales.go) to `database/seeders/`. It creates 60 customers and 320 orders. Then replace the `database` seeder:
:::

::include[../../rust/examples/shop/docs/getting-started/tests/samples/tutorial_orders.rs#getting-started/tutorial-orders/6]{meta='title="database/seeders/mod.rs"'}

::include[../../go/examples/shop/database/seeders/seeders.go#getting-started/tutorial-orders/6]{meta='title="database/seeders/seeders.go"'}

Create everything again. This drops every table, so check that `DATABASE_URL` still points to your tutorial database. The customers you added by hand are deleted too:

```sh
laravel migrate:fresh --seed
```

### Creating the order resource

Sam works through the orders by status, so the list has a [tab](../tables/tabs-and-saved-views.md) for each one. The first tabs also count how many orders wait:

::include[../../rust/examples/shop/docs/getting-started/src/tutorial_orders.rs#getting-started/tutorial-orders/7]{meta='title="src/admin/resources/orders.rs" preview="An orders list with a tab for each status, customers with the country the order ships to, items, totals and dates."'}

::include[../../go/examples/shop/docs/getting-started/tutorial/admin/orders.go#getting-started/tutorial-orders/7]{meta='title="admin/orders.go"'}

In the form, a [relationship select](../forms/relationship-select.md) finds a customer by name and saves its ID. In the list, **Items** counts the lines of an order and not the units. One line with three pairs of headphones counts as one.

Next, show how many orders each customer has placed:

::include[../../rust/examples/shop/docs/getting-started/src/tutorial_orders.rs#getting-started/tutorial-orders/8]{meta='title="src/admin/resources/customers.rs" preview="A customer list with the country, a count of the orders and the date each customer joined."'}

::include[../../go/examples/shop/docs/getting-started/tutorial/admin/customers.go#getting-started/tutorial-orders/8]{meta='title="admin/customers.go"'}

:::go
`Customers` builds on `Contacts`, so keep both in the file.
:::

:::rust
Declare `mod orders;` in `src/admin/resources/mod.rs`, export `OrderResource` and register it in the panel:
:::

:::go
In the panel, register the two in place of `panel.Resources(Contacts())`:
:::

::include[../../rust/examples/shop/docs/getting-started/src/tutorial_orders.rs#getting-started/tutorial-orders/9]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/getting-started/tutorial/admin/chapters_test.go#getting-started/tutorial-orders/9]{meta='title="admin/panel.go"'}

Open **Orders** and choose **Pending**. The tab is part of the address, so Sam may bookmark it. Go back to **All** and search for `10320`, or for the name of a customer.

## The order page [#view-page]

Sam reads an order far more often than he changes it. So far, the list only offers him Edit. In this section you add a page that shows the order and what to pack.

### Showing the order

Every order already has a View page, which shows its form without letting anyone type. Whoever may edit an order may open it, unless you add a :rust[`view`]:go[`View`] rule to the policy. An [infolist](../infolists/index.md) lets you choose what the page shows instead:

::include[../../rust/examples/shop/docs/getting-started/src/tutorial_orders.rs#getting-started/tutorial-orders/view-page-1]{meta='title="src/admin/resources/orders.rs" preview="An order page with the number, customer, total and notes, with a pending status that is not shipped."'}

::include[../../go/examples/shop/docs/getting-started/tutorial/admin/order_pages.go#getting-started/tutorial-orders/view-page-1]{meta='title="admin/order_pages.go"'}

:::rust
Add the method to `OrderResource`, and import `Infolist` and `TextEntry` from `halogen::entries`.
:::

:::go
Put this in a new file, inside `func Orders() *Resource[models.Order]`. It starts with `orders := OrderList()` and ends with `return orders`. The other calls in this section go between them. The file imports `action`, `entries`, `form` and `schema` from Halogen, and your `models`.
:::

Then add **View** to the menu of each row:

::include[../../rust/examples/shop/docs/getting-started/src/tutorial_orders.rs#getting-started/tutorial-orders/view-page-2]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/getting-started/tutorial-orders/admin/orders.go#getting-started/tutorial-orders/view-page-2]{meta='title="admin/order_pages.go"'}

:::rust
Import `Actions`, `ActionGroup`, `ViewAction`, `EditAction` and `DeleteAction` from `halogen::action`.
:::

### Showing the items

The items of an order are records too, so they need a policy and a resource. Sam may remove a line even though he can't delete the order:

::include[../../rust/examples/shop/docs/getting-started/src/tutorial_orders.rs#getting-started/tutorial-orders/view-page-3]{meta='title="src/models/order.rs"'}

::include[../../go/examples/shop/policies/policies.go#getting-started/tutorial-orders/view-page-3]{meta='title="policies/policies.go"'}

:::rust
The model is already in the file, so add only the policy and the factory. Export both from `src/models/mod.rs`.
:::

:::go
Add a factory for the items as well:
:::

::include[../../go/examples/shop/database/factories/order_item.go#getting-started/tutorial-orders/view-page-3]{meta='title="database/factories/order_item.go"'}

Nobody looks for an item outside its order, so :rust[`navigation = false`]:go[`WithoutNavigation`] keeps this resource out of the sidebar:

::include[../../rust/examples/shop/src/admin/resources/order_items.rs#getting-started/tutorial-orders/view-page-4]{meta='title="src/admin/resources/order_items.rs"'}

::include[../../go/examples/shop/admin/order_items.go#getting-started/tutorial-orders/view-page-4]{meta='title="admin/order_items.go"'}

A [relation manager](../resources/managing-relationships.md) shows the items of one order under its page:

::include[../../rust/examples/shop/src/admin/relation_managers/items.rs#getting-started/tutorial-orders/view-page-5]{meta='title="src/admin/relation_managers/items.rs"'}

::include[../../go/examples/shop/admin/items.go#getting-started/tutorial-orders/view-page-5]{meta='title="admin/items.go"'}

:::rust
Declare `mod items;` and `pub use items::ItemsRelationManager;` in `src/admin/relation_managers/mod.rs`. Add `pub mod relation_managers;` to `src/admin/mod.rs`. In `src/admin/resources/mod.rs`, declare `mod order_items;` and export `OrderItemResource`.

Then add the `relation_managers` method to your order resource. This sample leaves out the rest of the resource, so keep your own form, table and infolist:
:::

:::go
Then add it to the orders:
:::

::include[../../rust/examples/shop/docs/getting-started/src/tutorial_orders.rs#getting-started/tutorial-orders/view-page-6]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/getting-started/tutorial/admin/order_pages.go#getting-started/tutorial-orders/view-page-6]{meta='title="admin/order_pages.go"'}

:::rust
Finally, register the items in the panel:
:::

:::go
Finally, change the registration in the panel. `Orders()` takes the place of `OrderList()`, and the items join it:
:::

::include[../../rust/examples/shop/docs/getting-started/src/tutorial_orders.rs#getting-started/tutorial-orders/view-page-7]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/getting-started/tutorial/admin/panel.go#getting-started/tutorial-orders/view-page-7]{meta='title="admin/panel.go"'}

Open a pending order. You see **Not shipped** beside it and its lines under **Items**. Choose **Edit**, add a line and look at the order again.

The total didn't change, because Shop stores it separately. You would change it in the form.

## Next steps

Sam can find every order and see what to pack. Next, give him [a button to ship them](actions-and-dashboard.md).
