---
title: "Tutorial: customers and orders"
description: Find orders by customer, count purchases and give the team a packing list on each order.
type: tutorial
related:
  - getting-started/tutorial
  - getting-started/tutorial-actions
  - resources/relation-managers
  - infolists
---

Continue in [the catalog application](tutorial.md#roles). Sam needs to look up a caller, find their orders and check what to pack.

![The finished orders list with customer names, line counts, totals and status tabs.](../../art/orders-light.webp)

## Customers

```sh
laravel make:migration create_customers_table
```

Keep the generated filename:go[, registration and imports for `context` and `go.laravel.com/schema`]. Require a unique email and leave the phone optional.

::include[../../rust/examples/shop/database/migrations/0001_01_01_000003_create_customers_table.rs#getting-started/tutorial-orders/customers-1]{meta='title="database/migrations/0001_01_01_000003_create_customers_table.rs"'}

::include[../../go/examples/shop/database/migrations/migrations.go#getting-started/tutorial-orders/customers-1]{meta='title="database/migrations/create_customers_table.go"'}

Add the customer model, factory and policy. Both roles can edit a contact. Only Olivia can delete one.

::include[../../rust/examples/shop/docs/getting-started/src/tutorial_orders.rs#getting-started/tutorial-orders/customers-2]{meta='title="src/models/customer.rs"'}

::include[../../go/examples/shop/docs/getting-started/tutorial-orders/customers/models/customer.go#getting-started/tutorial-orders/customers-2]{meta='title="models/customer.go"'}

::include[../../go/examples/shop/database/factories/customer.go#getting-started/tutorial-orders/customers-2]{meta='title="database/factories/customer.go"'}

::include[../../go/examples/shop/policies/policies.go#getting-started/tutorial-orders/customers-2]{meta='title="policies/policies.go"'}

:::rust
Declare `mod customer;` in `src/models/mod.rs` and re-export `Customer`, `CustomerPolicy` and `CustomerFactory`.

```sh
laravel migrate
cargo check
```
:::

:::go
```sh
laravel migrate
go build ./...
```
:::

Show the email under the name to distinguish customers with the same name.

::include[../../rust/examples/shop/docs/getting-started/src/tutorial_orders.rs#getting-started/tutorial-orders/customers-3]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/getting-started/tutorial/admin/customers.go#getting-started/tutorial-orders/customers-3]{meta='title="admin/customers.go"'}

:::rust
Declare `mod customers;` and export `CustomerResource` in `src/admin/resources/mod.rs`. Keep the module declarations in `src/admin/mod.rs`. Add `Department::Sales` and register the resource.
:::

:::go
Insert the Sales group and `Contacts()` before the Catalog group in `Panel`.
:::

::include[../../rust/examples/shop/docs/getting-started/src/tutorial_orders.rs#getting-started/tutorial-orders/customers-4]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/getting-started/tutorial/admin/chapters_test.go#getting-started/tutorial-orders/customers-4]{meta='title="admin/panel.go"'}

:go[Run `go test ./admin`. ]Sign in as Sam. Under **Sales**, open **Customers**. Enter a name, email and country. Save, then try that email on another customer. Check the error. Search by name, add a phone number and sort by **Customer since**.

## Orders and their lines

Create the orders table before its lines. Store the price at purchase on each line so a later catalog change leaves the sale intact.

```sh
laravel make:migration create_orders_table
laravel make:migration create_order_items_table
```

:::go
Keep both registrations and the same imports as the customers migration.
:::

::include[../../rust/examples/shop/database/migrations/0001_01_01_000006_create_orders_table.rs#getting-started/tutorial-orders/1]{meta='title="database/migrations/0001_01_01_000006_create_orders_table.rs"'}

::include[../../go/examples/shop/database/migrations/migrations.go#getting-started/tutorial-orders/1]{meta='title="database/migrations/create_orders_table.go"'}

::include[../../rust/examples/shop/database/migrations/0001_01_01_000007_create_order_items_table.rs#getting-started/tutorial-orders/2]{meta='title="database/migrations/0001_01_01_000007_create_order_items_table.rs"'}

::include[../../go/examples/shop/database/migrations/migrations.go#getting-started/tutorial-orders/2]{meta='title="database/migrations/create_order_items_table.go"'}

Use the order number in URLs. :rust[`OrderStatus::is_open`]:go[`OrderStatus.IsOpen`] groups pending and processing orders for the shipping policy.

::include[../../rust/examples/shop/docs/getting-started/src/tutorial_orders.rs#getting-started/tutorial-orders/3]{meta='title="src/models/order.rs"'}

::include[../../go/examples/shop/docs/getting-started/tutorial-orders/orders/models/order.go#getting-started/tutorial-orders/3]{meta='title="models/order.go"'}

::include[../../go/examples/shop/policies/policies.go#getting-started/tutorial-orders/3]{meta='title="policies/policies.go"'}

::include[../../go/examples/shop/database/factories/order.go#getting-started/tutorial-orders/3]{meta='title="database/factories/order.go"'}

:rust[Declare `mod order;` and export `Order`, `OrderItem`, `OrderStatus`, `OrderPolicy` and `OrderFactory` in `src/models/mod.rs`. Replace the customer module to include its orders.]:go[Keep the order abilities in the policy file. Add the relationship and count fields inside `Customer`.]

::include[../../rust/examples/shop/docs/getting-started/src/tutorial_orders.rs#getting-started/tutorial-orders/4]{meta='title="src/models/customer.rs"'}

::include[../../go/examples/shop/models/customer.go#getting-started/tutorial-orders/4]{meta='title="models/customer.go"'}

:rust[In the product module, add `HasMany` and `OrderItem` to the imports. Use the local `ProductStatus`. Keep the enum, policy and factory.]:go[Add the reverse relationship inside `Product`.]

::include[../../rust/examples/shop/docs/getting-started/src/tutorial_orders.rs#getting-started/tutorial-orders/5]{meta='title="src/models/product.rs"'}

::include[../../go/examples/shop/models/catalog.go#getting-started/tutorial-orders/5]{meta='title="models/catalog.go"'}

### The store has sales history

:::rust
Run `cargo check`. Copy [sales.rs](https://github.com/halogenhq/halogen/blob/main/rust/examples/shop/database/seeders/sales.rs) into `database/seeders/`. Add `mod sales;` and `pub use sales::sales;` in `mod.rs`. Put `ago` beside the default seeder.
:::

:::go
Run `go build ./...`. Copy [sales.go](https://github.com/halogenhq/halogen/blob/main/go/examples/shop/database/seeders/sales.go) into `database/seeders/` and adjust the model import. Keep `slug` in the catalog seeder. Replace `database`.
:::

::include[../../rust/examples/shop/docs/getting-started/tests/samples/tutorial_orders.rs#getting-started/tutorial-orders/6]{meta='title="database/seeders/mod.rs"'}

::include[../../go/examples/shop/database/seeders/seeders.go#getting-started/tutorial-orders/6]{meta='title="database/seeders/seeders.go"'}

:::warning
This drops every table, including the contacts you entered. Check that the connection points to Shop's disposable database.
:::

```sh
laravel migrate:fresh --seed
```

The seed creates 60 customers and 320 orders. Sales run last because each line needs a product.

### The team can find a customer's orders

Use a [relationship select](../forms/relationship-select.md) to find a customer by name and save `customer_id`. In the list, **Items** counts lines. Three units on one line count once.

::include[../../rust/examples/shop/docs/getting-started/src/tutorial_orders.rs#getting-started/tutorial-orders/7]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/getting-started/tutorial/admin/orders.go#getting-started/tutorial-orders/7]{meta='title="admin/orders.go"'}

:rust[Replace the customer resource to add a sortable order count.]:go[Keep `Contacts`. Add `Customers` in the same file to reuse the form with a table that counts orders.]

::include[../../rust/examples/shop/docs/getting-started/src/tutorial_orders.rs#getting-started/tutorial-orders/8]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/getting-started/tutorial/admin/customers.go#getting-started/tutorial-orders/8]{meta='title="admin/customers.go"'}

:rust[Declare `mod orders;` and export `OrderResource` in `src/admin/resources/mod.rs`. Update the panel, keeping its module declarations.]:go[In `Panel` replace `panel.Resources(Contacts())`. Keep both groups and the catalog registration.]

::include[../../rust/examples/shop/docs/getting-started/src/tutorial_orders.rs#getting-started/tutorial-orders/9]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/getting-started/tutorial/admin/chapters_test.go#getting-started/tutorial-orders/9]{meta='title="admin/panel.go"'}

:go[Run `go test ./admin`. ]Open **Orders**. Choose **Pending** and look for the [tab](../tables/saved-views.md#tabs) in the URL. Return to **All** and find `10320`. Search for its customer by name, then try the picker on **Edit**. Under **Customers**, sort by **Orders**.

## The order page [#view-page]

:::rust
Import `Infolist` and `TextEntry` from `halogen::entries` in the orders resource. Add this method beside the form and table.
:::

:::go
Create `admin/order_pages.go` in package `admin`. Import your `models` and Halogen's `entries`, `form`, `schema` and `action` packages. Define `func Orders() *Resource[models.Order]`. Start with `orders := OrderList()` and end with `return orders`. Put the following calls between them.
:::

::include[../../rust/examples/shop/docs/getting-started/src/tutorial_orders.rs#getting-started/tutorial-orders/view-page-1]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/getting-started/tutorial/admin/order_pages.go#getting-started/tutorial-orders/view-page-1]{meta='title="admin/order_pages.go"'}

Add **View** to each row's menu.:rust[ Import `Actions`, `ActionGroup`, `ViewAction`, `EditAction` and `DeleteAction` from `halogen::action`.]

::include[../../rust/examples/shop/docs/getting-started/src/tutorial_orders.rs#getting-started/tutorial-orders/view-page-2]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/getting-started/tutorial-orders/admin/orders.go#getting-started/tutorial-orders/view-page-2]{meta='title="admin/order_pages.go"'}

### Items appear beneath the order

Keep the existing :rust[`OrderItem` in `src/models/order.rs`. Merge the imports, using the local `Order`. Add the policy and factory.]:go[`OrderItem`. Add its abilities to the policy file and create its factory.] Staff can remove a line even though only admins can delete orders.

::include[../../rust/examples/shop/docs/getting-started/src/tutorial_orders.rs#getting-started/tutorial-orders/view-page-3]{meta='title="src/models/order.rs"'}

::include[../../go/examples/shop/policies/policies.go#getting-started/tutorial-orders/view-page-3]{meta='title="policies/policies.go"'}

::include[../../go/examples/shop/database/factories/order_item.go#getting-started/tutorial-orders/view-page-3]{meta='title="database/factories/order_item.go"'}

:rust[Re-export `OrderItemPolicy` and `OrderItemFactory` from the models module. ]Hide the item resource from the sidebar with :rust[`navigation = false`]:go[`WithoutNavigation`].

::include[../../rust/examples/shop/src/admin/resources/order_items.rs#getting-started/tutorial-orders/view-page-4]{meta='title="src/admin/resources/order_items.rs"'}

::include[../../go/examples/shop/admin/order_items.go#getting-started/tutorial-orders/view-page-4]{meta='title="admin/order_items.go"'}

:::rust
Declare `mod order_items;` and export `OrderItemResource` from the resources module. Run `cargo check`. Add `pub mod relation_managers;` to `src/admin/mod.rs`. In `src/admin/relation_managers/mod.rs` declare `mod items;` and `pub use items::ItemsRelationManager;`.
:::

Bind the [relation manager](../resources/relation-managers.md) to the order's items. The order supplies the parent key.

::include[../../rust/examples/shop/src/admin/relation_managers/items.rs#getting-started/tutorial-orders/view-page-5]{meta='title="src/admin/relation_managers/items.rs"'}

::include[../../go/examples/shop/admin/items.go#getting-started/tutorial-orders/view-page-5]{meta='title="admin/items.go"'}

:rust[Copy the `RelationManagers` and `ItemsRelationManager` imports and the `relation_managers` method into your full resource. Keep the infolist and menu.]:go[Register the manager before `return orders`.]

::include[../../rust/examples/shop/docs/getting-started/src/tutorial_orders.rs#getting-started/tutorial-orders/view-page-6]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/getting-started/tutorial/admin/order_pages.go#getting-started/tutorial-orders/view-page-6]{meta='title="admin/order_pages.go"'}

:rust[Register `OrderItemResource` after the other resources.]:go[Replace the sales registration in `Panel`, switching `OrderList()` to `Orders()` and adding `OrderItems()`. Run `go test ./admin`.]

::include[../../rust/examples/shop/docs/getting-started/src/tutorial_orders.rs#getting-started/tutorial-orders/view-page-7]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/getting-started/tutorial/admin/panel.go#getting-started/tutorial-orders/view-page-7]{meta='title="admin/panel.go"'}

Both roles can open **View** because the policy falls back to the update check. Open a pending order. Check **Not shipped** and the quantities under **Items**. Switch to **Edit**, add a line and check it on **View**. Adjust the total yourself. Shop stores it separately.

**Next** · [Ship orders and build the dashboard](tutorial-actions.md).
