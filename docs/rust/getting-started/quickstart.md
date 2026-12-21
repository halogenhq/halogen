---
title: Build your first resource
description: Build a Products resource with typed fields, a searchable table, a policy and focused request tests.
type: tutorial
related:
  - getting-started/installation
  - tutorial
  - resources
  - test-and-deploy/set-up-tests
prerequisites:
  - getting-started/installation
---

Build a product catalog in about 15 minutes. Your team will be able to search by name, sort by price and delete a product only when its stock reaches zero.

![Shop's product form with details, pricing, inventory and category fields.](../../../art/product-light.webp)

## Before you start

[Install Halogen](installation.md) and sign in at `/admin`. Start with an application without a products table. You'll build the name, SKU, price and stock fields from the larger Shop form above.

## Products have a database table

Generate a migration in the application root.

```shell
laravel make:migration create_products_table
```

In the generated file, import `Transaction` and define `migrate`. Give the SKU a unique index and a 32-character limit. Store the price with two decimal places and default the stock to zero.

::include[../../../rust/examples/shop/docs/getting-started/src/quickstart.rs#getting-started/quickstart/2]{meta='title="database/migrations/2026_12_10_090000_create_products_table.rs"'}

Apply the migration so the resource generator can read the table.

```shell
laravel migrate
```

## The model owns its deletion rule

Put `Product`, `ProductPolicy` and `ProductFactory` in one module. The model uses `Decimal` for price and marks stock with `#[default]` so an insert can use the database default.

::include[../../../rust/examples/shop/docs/getting-started/src/quickstart.rs#getting-started/quickstart/4]{meta='title="src/models/product.rs"'}

Declare the module in `src/models/mod.rs` and export all three types. Run `cargo check` to catch missing imports or incompatible declarations.

Everyone who enters this panel can list, create and update products. The delete ability receives a product and returns `Access`. That lets the policy explain why it refuses to delete remaining stock.

## The panel has a form and searchable list

Generate the resource from the model and table.

```shell
laravel make:halogen-resource Product --generate
```

Check the panel registration and generated tests. Use this declaration in the resource file. The attribute connects the model and policy, puts a package icon beside **Products** and uses the product name in record titles.

::include[../../../rust/examples/shop/docs/getting-started/src/quickstart.rs#getting-started/quickstart/6]{meta='title="src/admin/resources/products.rs"'}

Open **Products**. The table shows the SKU under the name, prices in USD and whole units in stock. Try sorting each column. The form's [text inputs](../../forms/text-input.md) enforce the numeric minimums. The [text columns](../../tables/text-column.md) format the saved values for the list.

## Invalid and denied operations are visible

Create **Desk lamp** with SKU **LAMP-01**, price **25.00** and stock **5**. Start a second product with the same SKU and leave the price blank. Save to see errors for the duplicate SKU and missing price. Give it a different SKU and a nonnegative price, then save again.

Search for **lamp** and sort by price. Check that the policy keeps the lamp in the catalog while five remain. Set its stock to **0** and save. Deletion is permitted for that record. The [server checks access](../../users-and-access/authorization.md#policies-and-scopes) on the request itself.

## Request checks and schema snapshots cover the resource

Open the generated integration test. It imports the resource and models from `app`, its two assertions from `halogen::testing` and Laravel Rust's testing prelude.

::include[../../../rust/examples/shop/docs/getting-started/tests/samples/quickstart.rs#getting-started/quickstart/7]{meta='title="tests/products_resource.rs"'}

The [smoke test](../../test-and-deploy/set-up-tests.md#smoke-tests) creates a product through the factory. The factory omits stock, so the database supplies zero and the user can complete the delete step. The empty array means the test supplies no restricted users.

The second test records the form and table visible to the user. Run both tests from your application crate.

```shell
cargo test --test products_resource
```

A missing snapshot makes the assertion write `tests/snapshots/products.user.json` and fail. Review the fields and columns, then rerun the same command. Keep the reviewed snapshot with the resource.

## What you built

- A products table and model with a unique SKU and decimal price.
- A policy that protects products with stock on hand.
- A validated form and a searchable, sortable list.
- A request test and a schema snapshot.

## Next

[Build the Shop](../tutorial/index.md)
