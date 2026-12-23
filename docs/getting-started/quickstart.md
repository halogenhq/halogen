---
title: Quickstart
description: Add a product list and form to your panel, from the database table to a passing test.
type: tutorial
related:
  - getting-started/installation
  - tutorial/catalog
  - resources/index
  - forms/index
  - tables/index
---

## Introduction

In this guide you add products to a panel. Your team will be able to list, search, create, edit and delete them. You need an application with [Halogen installed](installation.md) and no `products` table.

:::rust
If you would rather build a whole store, start with the [tutorial](../tutorial/catalog.md). It has a products table of its own, so use a separate application for it.
:::

:::go
If you would rather build a whole store, start with the [tutorial](../tutorial/catalog.md). It has a products table of its own, so use a separate application for it.
:::

## Creating the model

:rust[First, create a migration for the products table:]:go[First, create a migration for the products table:]:php[First, create the model, with a migration for its table and a factory:]

:::rust
```sh
laravel make:migration create_products_table
```
:::

:::go
```sh
laravel make:migration create_products_table
```
:::

:::php
```sh
php artisan make:model Product --migration --factory
```
:::

:rust[Keep the filename that the command gives you, and describe the table:]:go[Keep the filename that the command gives you and its entry in `database/migrations/migrations.go`, and describe the table:]:php[Describe the table in the migration:]

::include[../../rust/examples/shop/docs/getting-started/src/tutorial.rs#getting-started/tutorial/quickstart-2]{meta='title="database/migrations/2026_12_10_090000_create_products_table.rs"'}

::include[../../go/examples/shop/docs/getting-started/tutorial/quickstart/migrations/2026_12_10_090000_create_products_table.go#getting-started/tutorial/quickstart-2]{meta='title="database/migrations/2026_12_10_090000_create_products_table.go"'}

::include[../../php/examples/shop/docs/database/quickstart/create_products_table.php#getting-started/tutorial/quickstart-2]{meta='title="database/migrations/2026_12_10_090000_create_products_table.php"'}

Then run it:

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

:rust[Next, write the model and a factory, which your test will use to make products:]:go[Next, write the model and a factory, which your test will use to make products:]:php[Next, fill in the model and the factory, which your test will use to make products:]

::include[../../rust/examples/shop/docs/getting-started/src/tutorial.rs#getting-started/tutorial/quickstart-4]{meta='title="src/models/product.rs"'}

::include[../../go/examples/shop/docs/getting-started/tutorial/quickstart/models/product.go#getting-started/tutorial/quickstart-4]{meta='title="models/product.go"'}

::include[../../go/examples/shop/docs/getting-started/tutorial/quickstart/database/factories/product.go#getting-started/tutorial/quickstart-4]{meta='title="database/factories/product.go"'}

::include[../../php/examples/shop/docs/app/Quickstart/Product.php#getting-started/tutorial/quickstart-4]{meta='title="app/Models/Product.php"'}

::include[../../php/examples/shop/docs/database/factories/ProductFactory.php#getting-started/tutorial/quickstart-4]{meta='title="database/factories/ProductFactory.php"'}

:::rust
Declare `mod product;` in `src/models/mod.rs`, and export `Product` and `ProductFactory` from it.
:::

:::go
The factory file imports `strings`, `go.laravel.com/factory` and your `models` package.
:::

## Generating the resource

A [resource](../resources/index.md) gives a model its pages in the panel. :rust[With the `--generate` flag, the command reads your model and its table, and writes the fields and columns for you.]:go[With the `--generate` flag, the command reads your model and its table, and writes the fields and columns for you.]:php[The command reads your model and its table, and writes the fields and columns for you.] It leaves out of the form what a user never fills in, such as the ID and the dates:

:::rust
```sh
laravel make:halogen-resource Product --generate
```
:::

:::go
```sh
laravel make:halogen-resource Product --generate
```
:::

:::php
```sh
php artisan make:halogen-resource Product
```
:::

:::rust
The command writes the resource, a policy that allows everything and a test. It also registers the resource in your panel.
:::

:::go
The command writes the resource, with a policy that allows everything, and a test. Register the resource by adding `.Resources(Products())` to the panel in `admin/panel.go`.
:::

:::php
The command writes the resource in `app/Admin/ProductResource.php`. If the model has no policy, it also writes one in `app/Policies/ProductPolicy.php`.

Register the resource by adding `->resources([ProductResource::class])` to the panel in `app/Providers/AdminPanelProvider.php`, and import `App\Admin\ProductResource` there.

The policy denies everything, so nobody sees the products yet. Return `true` from its `viewAny`, `view`, `create`, `update` and `delete` methods.
:::

Start your application with :rust[`laravel dev`]:go[`laravel dev`]:php[`php artisan serve`], open `/admin` and choose **Products**. The list is empty, and the form already works.

## Changing the form

The generated form is a starting point. Change it so that a price has a dollar sign, stock has a unit and neither can be negative:

::include[../../rust/examples/shop/docs/getting-started/src/tutorial.rs#getting-started/quickstart/form]{meta='title="src/admin/resources/products.rs" preview="An empty form with a name, an SKU, a price with a dollar sign and a stock field with a units suffix."'}

::include[../../go/examples/shop/docs/getting-started/tutorial/quickstart/admin/products.go#getting-started/quickstart/form]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/Quickstart/ProductResource.php#getting-started/quickstart/form]{meta='title="app/Admin/ProductResource.php"'}

Each field comes from the model. :rust[`Product::price` is a decimal]:go[`&p.Price` points to a decimal]:php[The `price` column is a decimal], so Halogen accepts only numbers and keeps every digit as it was typed. A user who saves the form without a price sees an error under that field.

[Forms](../forms/index.md) lists the other fields you may use.

## Changing the table

Next, decide what the list shows. This table puts the SKU under the name, formats the price and lets your team sort and search:

::include[../../rust/examples/shop/docs/getting-started/src/tutorial.rs#getting-started/quickstart/table]{meta='title="src/admin/resources/products.rs" preview="A list of three products with the SKU under each name, prices in dollars and the units in stock."'}

::include[../../go/examples/shop/docs/getting-started/tutorial/quickstart/admin/products.go#getting-started/quickstart/table]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/Quickstart/ProductResource.php#getting-started/quickstart/table]{meta='title="app/Admin/ProductResource.php"'}

Create a product called "Desk Lamp" with the SKU `LAMP-01`, a price of 25 and 5 in stock. Then try a second product with the same SKU. The form keeps what you typed and says that the SKU is taken.

## Choosing who may do what

A resource asks its [policy](../users/policies.md) before every page and every change. :rust[The generated policy says yes to everything.]:go[The generated policy says yes to everything.]:php[Yours says yes to everything.] Change it so that a product can only be deleted once it has sold out:

::include[../../rust/examples/shop/docs/getting-started/src/tutorial.rs#getting-started/quickstart/policy]{meta='title="src/policies/product.rs"'}

::include[../../go/examples/shop/docs/getting-started/tutorial/quickstart/admin/products.go#getting-started/quickstart/policy]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/Quickstart/ProductPolicy.php#getting-started/quickstart/policy]{meta='title="app/Policies/ProductPolicy.php"'}

:::go
Add the function to the file, and replace the `Delete` line of the resource's policy with `Delete: deleteProduct`.
:::

Open the row menu of the desk lamp. **Delete** is missing, because the policy refuses it. Edit the lamp, set its stock to 0, and **Delete** is there.

The menu isn't the only thing that asks. The policy also runs when a request arrives, so nobody can delete the product by calling its address.

## Running the test

:::rust
The generated test opens the list and the form, and creates, edits and deletes a product. It also keeps a snapshot of the form and table, so a later change to them shows up in review:
:::

:::go
The generated test opens the list and the form, and creates, edits and deletes a product. It also keeps a snapshot of the form and table, so a later change to them shows up in review:
:::

:::php
A test keeps the panel working while you change it. This one uses [Pest](https://pestphp.com). If your application doesn't have it, add it with its Laravel plugin:

```sh
composer require pestphp/pest pestphp/pest-plugin-laravel --dev --with-all-dependencies
vendor/bin/pest --init
```

Halogen's test helpers check each page that they open against a JSON schema, and need a package for it:

```sh
composer require opis/json-schema --dev
```

Then create the test:

```sh
php artisan make:test ProductResourceTest --pest
```

This one adds a product, tries its SKU a second time, and deletes a product once it has sold out:
:::

::include[../../rust/examples/shop/docs/getting-started/tests/samples/tutorial.rs#getting-started/tutorial/quickstart-7]{meta='title="tests/products_resource.rs"'}

::include[../../go/examples/shop/admin/products_test.go#getting-started/tutorial/quickstart-7]{meta='title="admin/products_test.go"'}

::include[../../php/examples/shop/tests/Samples/ProductResourceTest.php#getting-started/tutorial/quickstart-7]{meta='title="tests/Feature/ProductResourceTest.php"'}

:::go
Keep the import paths that the command wrote, because they name your own module.
:::

Run it:

:::rust
```sh
cargo test --test products_resource
```
:::

:::go
```sh
go test ./admin -run TestProducts
```
:::

:::php
```sh
php artisan test --filter=ProductResourceTest
```
:::

:::rust
The first run writes the snapshot to `tests/snapshots/products.user.json` and fails, so that you look at it. Run the test again and it passes. Commit the snapshot with your code.
:::

:::go
The first run writes the snapshot to `admin/testdata/snapshots/products.user.json` and fails, so that you look at it. Run the test again and it passes. Commit the snapshot with your code.
:::

:::php
[Testing](../testing/index.md) shows what else you may check.
:::

## Next steps

:::rust
- The [tutorial](../tutorial/catalog.md) builds a store with photos, categories, orders and a dashboard.
:::

:::go
- The [tutorial](../tutorial/catalog.md) builds a store with photos, categories, orders and a dashboard.
:::

- [Fields](../forms/fields.md) and [Columns](../tables/columns.md) explain what every field and column can do.
- [How It Works](how-it-works.md) follows a request through the panel.
