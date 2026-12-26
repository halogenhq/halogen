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

In the [last chapter](catalog.md) you gave Shop its catalog. In this one you add what Sam works with all day: the customers, their orders and what to pack for each one.

![The orders list of Shop, with customers, items, totals and a tab for each status.](../../art/orders-light.webp)

## Customers

### Creating the model

:rust[Create a migration for the customers:]:go[Create a migration for the customers:]:php[Create the model, with its migration, factory and policy:]

:::rust
```sh
laravel make:migration create_customers_table
```
:::

:::go
```sh
laravel make:migration create_customers_table
```
:::

:::php
```sh
php artisan make:model Customer --migration --factory --policy
```
:::

Each customer needs a unique email. The phone number is optional:

::include[../../rust/examples/shop/database/migrations/0001_01_01_000003_create_customers_table.rs#getting-started/tutorial-orders/customers-1]{meta='title="database/migrations/0001_01_01_000003_create_customers_table.rs"'}

::include[../../go/examples/shop/database/migrations/create_customers_table.go#getting-started/tutorial-orders/customers-1]{meta='title="database/migrations/create_customers_table.go"'}

::include[../../php/examples/shop/docs/database/tutorial/create_customers_table.php#getting-started/tutorial-orders/customers-1]{meta='title="database/migrations/create_customers_table.php"'}

:::rust
Then add the model, its policy and its factory. Both roles may edit a customer, and only an admin may delete one:
:::

:::go
Then add the model:
:::

:::php
Then add the factory to the model:
:::

::include[../../rust/examples/shop/docs/getting-started/src/tutorial_orders.rs#getting-started/tutorial-orders/customers-2]{meta='title="src/models/customer.rs"'}

::include[../../go/examples/shop/docs/getting-started/tutorial-orders/customers/models/customer.go#getting-started/tutorial-orders/customers-2]{meta='title="models/customer.go"'}

::include[../../php/examples/shop/docs/app/Tutorial/Customers/Customer.php#getting-started/tutorial-orders/customers-2]{meta='title="app/Models/Customer.php"'}

:::go
Add a factory for it:
:::

:::php
Fill in the factory:
:::

::include[../../go/examples/shop/database/factories/customer.go#getting-started/tutorial-orders/customers-2]{meta='title="database/factories/customer.go"'}

::include[../../php/examples/shop/docs/database/factories/CustomerFactory.php#getting-started/tutorial-orders/customers-2]{meta='title="database/factories/CustomerFactory.php"'}

:::go
Both roles may edit a customer, and only an admin may delete one:
:::

::include[../../go/examples/shop/policies/policies.go#getting-started/tutorial-orders/customers-2]{meta='title="policies/policies.go"'}

:::php
Both roles may edit a customer, and only an admin may delete one:
:::

::include[../../php/examples/shop/docs/app/Tutorial/Customers/CustomerPolicy.php#getting-started/tutorial-orders/customers-2]{meta='title="app/Policies/CustomerPolicy.php"'}

:::rust
Declare `mod customer;` in `src/models/mod.rs` and export its three types. Then run the migration:
:::

:::go
Then run the migration:
:::

:::php
Then run the migration:
:::

:::rust
```sh
laravel migrate
```
:::

:::go
```sh
laravel migrate
```
:::

:::php
```sh
php artisan migrate
```
:::

### Creating the resource

The list shows the email under the name, which helps when two customers have the same name:

:::php
```sh
php artisan make:halogen-resource Customer
```
:::

::include[../../rust/examples/shop/docs/getting-started/src/tutorial_orders.rs#getting-started/tutorial-orders/customers-3]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/getting-started/tutorial/admin/customers.go#getting-started/tutorial-orders/customers-3]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/app/Tutorial/Customers/CustomerResource.php#getting-started/tutorial-orders/customers-3]{meta='title="app/Admin/CustomerResource.php"'}

:::rust
Declare `mod customers;` in `src/admin/resources/mod.rs` and export `CustomerResource`. Then add a **Sales** group to the panel and register the resource:
:::

:::go
Add a **Sales** group to the panel, above the line that adds **Catalog**, and register the resource:
:::

:::php
Add a **Sales** group to the panel, above **Catalog**, and register the resource. This is the whole file:
:::

::include[../../rust/examples/shop/docs/getting-started/src/tutorial_orders.rs#getting-started/tutorial-orders/customers-4]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/getting-started/tutorial/admin/chapters_test.go#getting-started/tutorial-orders/customers-4]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Tutorial/Customers/AdminPanelProvider.php#getting-started/tutorial-orders/customers-4]{meta='title="app/Providers/AdminPanelProvider.php"'}

The panel also turns off the seconds in every date and time field. You will use one for the orders.

Sign in as Sam, open **Customers** and add one. Try to add another with the same email, and the form tells you that it is taken.

## Orders

An order belongs to a customer and has a line for each product they bought. Each line keeps the price that the customer paid, so a later price change doesn't touch old orders.

### Creating the tables

:rust[Create both migrations, the orders first:]:go[Create both migrations, the orders first:]:php[Create both models, the orders first:]

:::rust
```sh
laravel make:migration create_orders_table
laravel make:migration create_order_items_table
```
:::

:::go
```sh
laravel make:migration create_orders_table
laravel make:migration create_order_items_table
```
:::

:::php
```sh
php artisan make:model Order --migration --factory --policy
php artisan make:model OrderItem --migration --factory --policy
```
:::

:rust[This is the orders table:]:go[This is the orders table:]:php[This is the migration of the orders table:]

::include[../../rust/examples/shop/database/migrations/0001_01_01_000006_create_orders_table.rs#getting-started/tutorial-orders/1]{meta='title="database/migrations/0001_01_01_000006_create_orders_table.rs"'}

::include[../../go/examples/shop/database/migrations/migrations.go#getting-started/tutorial-orders/1]{meta='title="database/migrations/create_orders_table.go"'}

::include[../../php/examples/shop/docs/database/tutorial/create_orders_table.php#getting-started/tutorial-orders/1]{meta='title="database/migrations/create_orders_table.php"'}

And this one holds the lines:

::include[../../rust/examples/shop/database/migrations/0001_01_01_000007_create_order_items_table.rs#getting-started/tutorial-orders/2]{meta='title="database/migrations/0001_01_01_000007_create_order_items_table.rs"'}

::include[../../go/examples/shop/database/migrations/migrations.go#getting-started/tutorial-orders/2]{meta='title="database/migrations/create_order_items_table.go"'}

::include[../../php/examples/shop/docs/database/tutorial/create_order_items_table.php#getting-started/tutorial-orders/2]{meta='title="database/migrations/create_order_items_table.php"'}

### Writing the models

An order goes through five statuses. It is open while it is pending or processing, and you will use :rust[`is_open`]:go[`IsOpen`]:php[`isOpen`] in the next chapter to decide what may ship:rust[:]:go[:]:php[. Create the enum with `php artisan make:enum OrderStatus --string`:]

::include[../../rust/examples/shop/docs/getting-started/src/tutorial_orders.rs#getting-started/tutorial-orders/3]{meta='title="src/models/order.rs"'}

::include[../../go/examples/shop/docs/getting-started/tutorial-orders/orders/models/order.go#getting-started/tutorial-orders/3]{meta='title="models/order.go"'}

::include[../../php/examples/shop/app/Enums/OrderStatus.php#getting-started/tutorial-orders/3]{meta='title="app/Enums/OrderStatus.php"'}

:::php
The order casts its status to the enum, and uses its number in addresses:
:::

::include[../../php/examples/shop/docs/app/Tutorial/Orders/Order.php#getting-started/tutorial-orders/3]{meta='title="app/Models/Order.php"'}

:::php
A line belongs to an order and to a product:
:::

::include[../../php/examples/shop/docs/app/Tutorial/Orders/OrderItem.php#getting-started/tutorial-orders/3]{meta='title="app/Models/OrderItem.php"'}

:::go
The whole team may take and change orders, and only an admin may delete one:
:::

:::php
The whole team may take and change orders, and only an admin may delete one:
:::

::include[../../go/examples/shop/policies/policies.go#getting-started/tutorial-orders/3]{meta='title="policies/policies.go"'}

::include[../../php/examples/shop/docs/app/Tutorial/Orders/OrderPolicy.php#getting-started/tutorial-orders/3]{meta='title="app/Policies/OrderPolicy.php"'}

:::go
The factory makes an order for your tests:
:::

:::php
The factory makes an order for your tests:
:::

::include[../../go/examples/shop/database/factories/order.go#getting-started/tutorial-orders/3]{meta='title="database/factories/order.go"'}

::include[../../php/examples/shop/docs/database/factories/OrderFactory.php#getting-started/tutorial-orders/3]{meta='title="database/factories/OrderFactory.php"'}

:::rust
Declare `mod order;` in `src/models/mod.rs` and export `Order`, `OrderItem`, `OrderStatus`, `OrderPolicy` and `OrderFactory`.

The customer needs to know its orders, so that the list can count them. Replace the customer file with this one, which adds the relationship:
:::

:::go
The customer needs to know its orders, so that the list can count them. Add these fields to `Customer`:
:::

:::php
The customer needs to know its orders, so that the list can count them. Add the relationship to `Customer`:
:::

::include[../../rust/examples/shop/docs/getting-started/src/tutorial_orders.rs#getting-started/tutorial-orders/4]{meta='title="src/models/customer.rs"'}

::include[../../go/examples/shop/models/customer.go#getting-started/tutorial-orders/4]{meta='title="models/customer.go"'}

::include[../../php/examples/shop/docs/app/Tutorial/Orders/Customer.php#getting-started/tutorial-orders/4]{meta='title="app/Models/Customer.php"'}

:::rust
Do the same for the product. Replace only the struct, and keep the enum, the policy and the factory in the file. Import `HasMany` from `laravel::model` and `OrderItem` from `crate::models`:
:::

:::go
Do the same for `Product`:
:::

:::php
Do the same for `Product`, and import `HasMany` there:
:::

::include[../../rust/examples/shop/docs/getting-started/src/tutorial_orders.rs#getting-started/tutorial-orders/5]{meta='title="src/models/product.rs"'}

::include[../../go/examples/shop/models/catalog.go#getting-started/tutorial-orders/5]{meta='title="models/catalog.go"'}

::include[../../php/examples/shop/docs/app/Tutorial/Orders/Product.php#getting-started/tutorial-orders/5]{meta='title="app/Models/Product.php"'}

### Filling the store with sales

:::rust
Copy [sales.rs](https://github.com/halogenhq/halogen/blob/main/rust/examples/shop/database/seeders/sales.rs) to `database/seeders/`. It creates 60 customers and 320 orders. Add `mod sales;` and `pub use sales::sales;` to the seeders module, and replace the default seeder. The `ago` function goes beside it:
:::

:::go
Copy [sales.go](https://github.com/halogenhq/halogen/blob/main/go/examples/shop/database/seeders/sales.go) to `database/seeders/`. It creates 60 customers and 320 orders. Then replace the `database` seeder:
:::

:::php
Copy [SalesSeeder.php](https://github.com/halogenhq/halogen/blob/main/php/examples/shop/database/seeders/SalesSeeder.php) to `database/seeders/`. It creates 60 customers and 320 orders. Then call it after the catalog:
:::

::include[../../rust/examples/shop/docs/getting-started/tests/samples/tutorial_orders.rs#getting-started/tutorial-orders/6]{meta='title="database/seeders/mod.rs"'}

::include[../../go/examples/shop/database/seeders/seeders.go#getting-started/tutorial-orders/6]{meta='title="database/seeders/seeders.go"'}

::include[../../php/examples/shop/docs/app/Tutorial/Orders/DatabaseSeeder.php#getting-started/tutorial-orders/6]{meta='title="database/seeders/DatabaseSeeder.php"'}

Create everything again. This drops every table, so check that :rust[`DATABASE_URL` still points]:go[`DATABASE_URL` still points]:php[the `DB_` variables still point] to your tutorial database. The customers you added by hand are deleted too:

:::rust
```sh
laravel migrate:fresh --seed
```
:::

:::go
```sh
laravel migrate:fresh --seed
```
:::

:::php
```sh
php artisan migrate:fresh --seed
```
:::

### Creating the order resource

Sam works through the orders by status, so the list has a [tab](../tables/tabs-and-saved-views.md) for each one. The first tabs also count how many orders wait:

:::php
```sh
php artisan make:halogen-resource Order
```
:::

::include[../../rust/examples/shop/docs/getting-started/src/tutorial_orders.rs#getting-started/tutorial-orders/7]{meta='title="src/admin/resources/orders.rs" preview="An orders list with a tab for each status, customers with the country the order ships to, items, totals and dates."'}

::include[../../go/examples/shop/docs/getting-started/tutorial/admin/orders.go#getting-started/tutorial-orders/7]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Tutorial/Orders/OrderResource.php#getting-started/tutorial-orders/7]{meta='title="app/Admin/OrderResource.php"'}

In the form, a [relationship select](../forms/relationship-select.md) finds a customer by name and saves its ID. In the list, **Items** counts the lines of an order and not the units. One line with three pairs of headphones counts as one.

Next, show how many orders each customer has placed:rust[:]:go[:]:php[. Replace the `table` method of the customer resource:]

::include[../../rust/examples/shop/docs/getting-started/src/tutorial_orders.rs#getting-started/tutorial-orders/8]{meta='title="src/admin/resources/customers.rs" preview="A customer list with the country, a count of the orders and the date each customer joined."'}

::include[../../go/examples/shop/docs/getting-started/tutorial/admin/customers.go#getting-started/tutorial-orders/8]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/app/Tutorial/Orders/CustomerResource.php#getting-started/tutorial-orders/8]{meta='title="app/Admin/CustomerResource.php"'}

:::go
`Customers` builds on `Contacts`, so keep both in the file.
:::

:::rust
Declare `mod orders;` in `src/admin/resources/mod.rs`, export `OrderResource` and register it in the panel:
:::

:::go
In the panel, register the two in place of `panel.Resources(Contacts())`:
:::

:::php
Register the orders in the panel:
:::

::include[../../rust/examples/shop/docs/getting-started/src/tutorial_orders.rs#getting-started/tutorial-orders/9]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/getting-started/tutorial/admin/chapters_test.go#getting-started/tutorial-orders/9]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Tutorial/Orders/AdminPanelProvider.php#getting-started/tutorial-orders/9]{meta='title="app/Providers/AdminPanelProvider.php"'}

Open **Orders** and choose **Pending**. The tab is part of the address, so Sam may bookmark it. Go back to **All** and search for `10320`, or for the name of a customer.

## The order page [#view-page]

So far, the list only offers Edit. Sam mostly reads an order, so in this section you add a page that shows the order and what to pack.

### Showing the order

Every order already has a View page, which shows its form without letting anyone type. :rust[Whoever may edit an order may open it, unless you add a `view` rule to the policy.]:go[Whoever may edit an order may open it, unless you add a `View` rule to the policy.]:php[The `view` method of the policy decides who opens it.] An [infolist](../infolists/index.md) lets you choose what the page shows instead:

::include[../../rust/examples/shop/docs/getting-started/src/tutorial_orders.rs#getting-started/tutorial-orders/view-page-1]{meta='title="src/admin/resources/orders.rs" preview="An order page with the number, customer, total and notes, with a pending status that is not shipped."'}

::include[../../go/examples/shop/docs/getting-started/tutorial/admin/order_pages.go#getting-started/tutorial-orders/view-page-1]{meta='title="admin/order_pages.go"'}

::include[../../php/examples/shop/docs/app/Tutorial/OrderPages/OrderResource.php#getting-started/tutorial-orders/view-page-1]{meta='title="app/Admin/OrderResource.php"'}

:::rust
Add the method to `OrderResource`, and import `Infolist` and `TextEntry` from `halogen::entries`.
:::

:::go
Put this in a new file, inside `func Orders() *Resource[models.Order]`. It starts with `orders := OrderList()` and ends with `return orders`. The other calls in this section go between them. The file imports `action`, `entries`, `form` and `schema` from Halogen, and your `models`.
:::

:::php
Add the method to `OrderResource`, and import `Infolist` and `TextEntry` from `Halogen\Entries`.
:::

Then add **View** to the menu of each row:rust[:]:go[:]:php[. This call goes on the table, after `defaultSort`:]

::include[../../rust/examples/shop/docs/getting-started/src/tutorial_orders.rs#getting-started/tutorial-orders/view-page-2]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/getting-started/tutorial-orders/admin/orders.go#getting-started/tutorial-orders/view-page-2]{meta='title="admin/order_pages.go"'}

::include[../../php/examples/shop/docs/app/Tutorial/OrderPages/OrderResource.php#getting-started/tutorial-orders/view-page-2]{meta='title="app/Admin/OrderResource.php"'}

:::rust
Import `Actions`, `ActionGroup`, `ViewAction`, `EditAction` and `DeleteAction` from `halogen::action`.
:::

:::php
Import `ActionGroup`, `ViewAction`, `EditAction` and `DeleteAction` from `Halogen\Action`.
:::

### Showing the items

The items of an order are records too, so they need a policy and a resource. Sam may remove a line even though he can't delete the order:

::include[../../rust/examples/shop/docs/getting-started/src/tutorial_orders.rs#getting-started/tutorial-orders/view-page-3]{meta='title="src/models/order.rs"'}

::include[../../go/examples/shop/policies/policies.go#getting-started/tutorial-orders/view-page-3]{meta='title="policies/policies.go"'}

::include[../../php/examples/shop/docs/app/Tutorial/OrderPages/OrderItemPolicy.php#getting-started/tutorial-orders/view-page-3]{meta='title="app/Policies/OrderItemPolicy.php"'}

:::rust
The model is already in the file, so add only the policy and the factory. Export both from `src/models/mod.rs`.
:::

:::go
Add a factory for the items as well:
:::

:::php
Fill in the factory of the items as well:
:::

::include[../../go/examples/shop/database/factories/order_item.go#getting-started/tutorial-orders/view-page-3]{meta='title="database/factories/order_item.go"'}

::include[../../php/examples/shop/docs/database/factories/OrderItemFactory.php#getting-started/tutorial-orders/view-page-3]{meta='title="database/factories/OrderItemFactory.php"'}

Nobody looks for an item outside its order, so :rust[`navigation = false`]:go[`WithoutNavigation`]:php[`hasNavigation`] keeps this resource out of the sidebar:rust[:]:go[:]:php[. Create it with `php artisan make:halogen-resource OrderItem`:]

::include[../../rust/examples/shop/src/admin/resources/order_items.rs#getting-started/tutorial-orders/view-page-4]{meta='title="src/admin/resources/order_items.rs"'}

::include[../../go/examples/shop/admin/order_items.go#getting-started/tutorial-orders/view-page-4]{meta='title="admin/order_items.go"'}

::include[../../php/examples/shop/app/Admin/OrderItemResource.php#getting-started/tutorial-orders/view-page-4]{meta='title="app/Admin/OrderItemResource.php"'}

A [relation manager](../resources/managing-relationships.md) shows the items of one order under its page:

:::php
```sh
php artisan make:halogen-relation-manager Order items
```
:::

::include[../../rust/examples/shop/src/admin/relation_managers/items.rs#getting-started/tutorial-orders/view-page-5]{meta='title="src/admin/relation_managers/items.rs"'}

::include[../../go/examples/shop/admin/items.go#getting-started/tutorial-orders/view-page-5]{meta='title="admin/items.go"'}

::include[../../php/examples/shop/app/Admin/RelationManagers/OrderItems.php#getting-started/tutorial-orders/view-page-5]{meta='title="app/Admin/RelationManagers/OrderItems.php"'}

:::rust
Declare `mod items;` and `pub use items::ItemsRelationManager;` in `src/admin/relation_managers/mod.rs`. Add `pub mod relation_managers;` to `src/admin/mod.rs`. In `src/admin/resources/mod.rs`, declare `mod order_items;` and export `OrderItemResource`.

Then add the `relation_managers` method to your order resource. This sample leaves out the rest of the resource, so keep your own form, table and infolist:
:::

:::go
Then add it to the orders:
:::

:::php
Then add it to your order resource:
:::

::include[../../rust/examples/shop/docs/getting-started/src/tutorial_orders.rs#getting-started/tutorial-orders/view-page-6]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/getting-started/tutorial/admin/order_pages.go#getting-started/tutorial-orders/view-page-6]{meta='title="admin/order_pages.go"'}

::include[../../php/examples/shop/docs/app/Tutorial/OrderPages/OrderResource.php#getting-started/tutorial-orders/view-page-6]{meta='title="app/Admin/OrderResource.php"'}

:::rust
Finally, register the items in the panel:
:::

:::go
Finally, change the registration in the panel. `Orders()` takes the place of `OrderList()`, and the items join it:
:::

:::php
Finally, register the items in the panel:
:::

::include[../../rust/examples/shop/docs/getting-started/src/tutorial_orders.rs#getting-started/tutorial-orders/view-page-7]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/getting-started/tutorial/admin/panel.go#getting-started/tutorial-orders/view-page-7]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Tutorial/OrderPages/AdminPanelProvider.php#getting-started/tutorial-orders/view-page-7]{meta='title="app/Providers/AdminPanelProvider.php"'}

Open a pending order. You see **Not shipped** beside it and its lines under **Items**.

### Keeping the total up to date

Shop stores the total of an order in its own column. When Sam adds a line, the total has to follow. First, write a :rust[function]:go[function]:php[method] that adds up the items:

::include[../../rust/examples/shop/docs/getting-started/src/tutorial_orders.rs#getting-started/tutorial-orders/view-page-8]{meta='title="src/admin/relation_managers/items.rs"'}

::include[../../go/examples/shop/docs/getting-started/tutorial/admin/order_total.go#getting-started/tutorial-orders/view-page-8]{meta='title="admin/order_total.go"'}

::include[../../php/examples/shop/docs/app/Tutorial/OrderPages/OrderItems.php#getting-started/tutorial-orders/view-page-8]{meta='title="app/Admin/RelationManagers/OrderItems.php"'}

:::rust
Import `Decimal` from `laravel::numeric` for the sum, and `User` from `crate::models` for the next step.
:::

:::php
Import `Illuminate\Support\Facades\DB` for the sum, and `Illuminate\Database\Eloquent\Model` for the next step.
:::

Then call it from the [hooks](../resources/lifecycle-hooks.md) of the relation manager. They run after an item is stored or deleted, so the sum includes the change:

::include[../../rust/examples/shop/docs/getting-started/src/tutorial_orders.rs#getting-started/tutorial-orders/view-page-9]{meta='title="src/admin/relation_managers/items.rs"'}

::include[../../go/examples/shop/docs/getting-started/tutorial/admin/items_with_total.go#getting-started/tutorial-orders/view-page-9]{meta='title="admin/items.go"'}

::include[../../php/examples/shop/docs/app/Tutorial/OrderPages/OrderItems.php#getting-started/tutorial-orders/view-page-9]{meta='title="app/Admin/RelationManagers/OrderItems.php"'}

The items also have [a resource of their own](#showing-the-items). It isn't in the sidebar, but its pages answer at `/admin/order-items`, and it runs its own hooks. :rust[Export `update_total` from `src/admin/relation_managers/mod.rs`, and add the same three hooks to `OrderItemResource`.]:go[End the chain in `OrderItems` with the same three calls.]:php[Add the same three hooks to `OrderItemResource`. There they call `OrderItems::updateTotal($item)`.]

An item that moves to another order would leave the first one with an old total. An item never moves in Shop, so disable the order on the Edit page:

::include[../../rust/examples/shop/docs/getting-started/src/tutorial_orders.rs#getting-started/tutorial-orders/view-page-10]{meta='title="src/admin/resources/order_items.rs"'}

::include[../../go/examples/shop/docs/getting-started/tutorial/admin/items_with_total.go#getting-started/tutorial-orders/view-page-10]{meta='title="admin/order_items.go"'}

::include[../../php/examples/shop/docs/app/Tutorial/OrderPages/OrderItemResource.php#getting-started/tutorial-orders/view-page-10]{meta='title="app/Admin/OrderItemResource.php"'}

Choose **Edit** on an order, add a line and open the order again. The total includes it.

Your team can still type another total in the form. To prevent this, [disable the field on the Edit page](../forms/fields.md#preventing-changes).

## Next steps

Sam can find every order and see what to pack. Next, give him [a button to ship them](actions-and-dashboard.md).
