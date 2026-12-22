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

If you would rather build a whole store, start with the [tutorial](../tutorial/catalog.md). It has a products table of its own, so use a separate application for it.

## Creating the model

First, create a migration for the products table:

```sh
laravel make:migration create_products_table
```

Keep the filename that the command gives you:go[ and its entry in `database/migrations/migrations.go`], and describe the table:

::include[../../rust/examples/shop/docs/getting-started/src/tutorial.rs#getting-started/tutorial/quickstart-2]{meta='title="database/migrations/2026_12_10_090000_create_products_table.rs"'}

::include[../../go/examples/shop/docs/getting-started/tutorial/quickstart/migrations/2026_12_10_090000_create_products_table.go#getting-started/tutorial/quickstart-2]{meta='title="database/migrations/2026_12_10_090000_create_products_table.go"'}

Then run it:

```sh
laravel migrate
```

Next, write the model and a factory, which your test will use to make products:

::include[../../rust/examples/shop/docs/getting-started/src/tutorial.rs#getting-started/tutorial/quickstart-4]{meta='title="src/models/product.rs"'}

::include[../../go/examples/shop/docs/getting-started/tutorial/quickstart/models/product.go#getting-started/tutorial/quickstart-4]{meta='title="models/product.go"'}

::include[../../go/examples/shop/docs/getting-started/tutorial/quickstart/database/factories/product.go#getting-started/tutorial/quickstart-4]{meta='title="database/factories/product.go"'}

:::rust
Declare `mod product;` in `src/models/mod.rs`, and export `Product` and `ProductFactory` from it.
:::

:::go
The factory file imports `strings`, `go.laravel.com/factory` and your `models` package.
:::

## Generating the resource

A [resource](../resources/index.md) gives a model its pages in the panel. With the `--generate` flag, the command reads your model and its table, and writes the fields and columns for you. It leaves out of the form what a user never fills in, such as the ID and the dates:

```sh
laravel make:halogen-resource Product --generate
```

:::rust
The command writes the resource, a policy that allows everything and a test. It also registers the resource in your panel.

It has no field for a decimal, so it leaves out the price and tells you. The panel doesn't start while a required column has no field, so add it in the next step.
:::

:::go
The command writes the resource, with a policy that allows everything, and a test. Register the resource by adding `.Resources(Products())` to the panel in `admin/panel.go`.
:::

## Changing the form

The generated form is a starting point. Change it so that a price has a dollar sign, stock has a unit and neither can be negative:

::include[../../rust/examples/shop/docs/getting-started/src/tutorial.rs#getting-started/quickstart/form]{meta='title="src/admin/resources/products.rs" preview="An empty form with a name, an SKU, a price with a dollar sign and a stock field with a units suffix."'}

::include[../../go/examples/shop/docs/getting-started/tutorial/quickstart/admin/products.go#getting-started/quickstart/form]{meta='title="admin/products.go"'}

Each field comes from the model. :rust[`Product::price` is a decimal]:go[`&p.Price` points to a decimal], so Halogen accepts only numbers and keeps every digit as it was typed. A user who saves the form without a price sees an error under that field.

Start your application with `laravel dev`, open `/admin` and choose **Products**. The list is empty, and the form is ready to use.

[Forms](../forms/index.md) lists the other fields you may use.

## Changing the table

Next, decide what the list shows. This table puts the SKU under the name, formats the price and lets your team sort and search:

::include[../../rust/examples/shop/docs/getting-started/src/tutorial.rs#getting-started/quickstart/table]{meta='title="src/admin/resources/products.rs" preview="A list of three products with the SKU under each name, prices in dollars and the units in stock."'}

::include[../../go/examples/shop/docs/getting-started/tutorial/quickstart/admin/products.go#getting-started/quickstart/table]{meta='title="admin/products.go"'}

Create a product called "Desk Lamp" with the SKU `LAMP-01`, a price of 25 and 5 in stock. Then try a second product with the same SKU. The form keeps what you typed and says that the SKU is taken.

## Choosing who may do what

A resource asks its [policy](../users/policies.md) before every page and every change. The generated policy says yes to everything. Change it so that a product can only be deleted once it has sold out:

::include[../../rust/examples/shop/docs/getting-started/src/tutorial.rs#getting-started/quickstart/policy]{meta='title="src/policies/product.rs"'}

::include[../../go/examples/shop/docs/getting-started/tutorial/quickstart/admin/products.go#getting-started/quickstart/policy]{meta='title="admin/products.go"'}

:::go
Add the function to the file, and replace the `Delete` line of the resource's policy with `Delete: deleteProduct`.
:::

Open the row menu of the desk lamp. **Delete** is missing, because the policy refuses it. Edit the lamp, set its stock to 0, and **Delete** is there.

The menu isn't the only thing that asks. The policy also runs when a request arrives, so nobody can delete the product by calling its address.

## Running the test

The generated test opens the list and the form, and creates, edits and deletes a product. It also keeps a snapshot of the form and table, so a later change to them shows up in review:

::include[../../rust/examples/shop/docs/getting-started/tests/samples/tutorial.rs#getting-started/tutorial/quickstart-7]{meta='title="tests/products_resource.rs"'}

::include[../../go/examples/shop/admin/products_test.go#getting-started/tutorial/quickstart-7]{meta='title="admin/products_test.go"'}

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

The first run writes the snapshot to :rust[`tests/snapshots/products.user.json`]:go[`admin/testdata/snapshots/products.user.json`] and fails, so that you look at it. Run the test again and it passes. Commit the snapshot with your code.

## Next steps

- The [tutorial](../tutorial/catalog.md) builds a store with photos, categories, orders and a dashboard.
- [Fields](../forms/fields.md) and [Columns](../tables/columns.md) explain what every field and column can do.
- [How It Works](how-it-works.md) follows a request through the panel.
