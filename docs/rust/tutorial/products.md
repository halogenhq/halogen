---
title: Manage products and categories
description: Build catalog models, tree-based category choices, a product form and a searchable, sortable product table.
type: tutorial
related:
  - forms/tree-selects
  - tables/search
  - resources/simple-resources
  - tutorial/roles
prerequisites:
  - tutorial/set-up
---

Build a catalog the team can search by product name and filter by category or status. Give products a full editor and let the team manage categories from the list.

![Product form with inventory, media, status and category controls.](../../../art/product-light.webp)

## Before you start

Complete [Set up the shop](set-up.md). You'll use its panel, team seeder and development database.

## Products and categories have storage

Generate the migrations in this order. Keep the filenames your generator gives them.

```shell
laravel make:migration create_categories_table
laravel make:migration create_products_table
```

Create categories first. A top-level category has no parent. Deleting a parent clears its children's `parent_id`.

::include[../../../rust/examples/shop/database/migrations/0001_01_01_000004_create_categories_table.rs#tutorial/products/2]{meta='title="database/migrations/0001_01_01_000004_create_categories_table.rs"'}

Each product needs a category. Give the slug and SKU separate unique constraints so a duplicate of either value fails.

::include[../../../rust/examples/shop/database/migrations/0001_01_01_000005_create_products_table.rs#tutorial/products/3]{meta='title="database/migrations/0001_01_01_000005_create_products_table.rs"'}

For PostgreSQL, generate a migration with `laravel make:migration create_unaccent_extension`. Shop uses `unaccent` for [search](../tables/search.md). The migration checks the driver before running the statement.

::include[../../../rust/examples/shop/docs/tutorial/src/products.rs#tutorial/products/4]{meta='title="database/migrations/0001_01_01_000002_create_unaccent_extension.rs"'}

The migration account needs permission to install the extension if the database doesn't have it.

## Models carry catalog types and factories

Define `ProductStatus` in the product module. Its variants supply the labels and colours used by the editor and the list. The product's route key is its slug.

::include[../../../rust/examples/shop/docs/tutorial/src/products.rs#tutorial/products/5]{meta='title="src/models/product.rs"'}

Define the other end of `Product::category` as `Category::products`. The optional `parent` relation points back to a category.

::include[../../../rust/examples/shop/docs/tutorial/src/products.rs#tutorial/products/6]{meta='title="src/models/category.rs"'}

Declare `mod product;` and `mod category;` in `src/models/mod.rs`. Export `Product`, `ProductStatus`, `ProductPolicy` and `ProductFactory` from the first module. Export `Category`, `CategoryPolicy` and `CategoryFactory` from the second.

Run `cargo check` with both modules in place. The policies let the whole team edit the catalog until you [restrict writes](roles.md).

## The store has catalog data

Copy [Shop's catalog seeder](https://github.com/halogenhq/halogen/blob/main/rust/examples/shop/database/seeders/catalog.rs) to `database/seeders/catalog.rs`. Declare `mod catalog;` and `pub use catalog::catalog;` beside the team seeder. Run `catalog` after `team`.

::include[../../../rust/examples/shop/docs/tutorial/tests/samples/products.rs#tutorial/products/7]{meta='title="database/seeders/mod.rs"'}

:::warning
This command drops every table and rebuilds the seed. Check your development connection first.
:::

```shell
laravel migrate:fresh --seed
```

You get eight categories and eighteen products. Look for **Aria Wireless Headphones** under **Audio** and **Headphones** when you open the list.

## Products have a typed form and table

Write `ProductResource` with a `Form<Product>` and a `Table<Product>`. Both resources import `Department` from `crate::admin`. You'll define it when you register them together.

::include[../../../rust/examples/shop/docs/tutorial/src/products.rs#tutorial/products/9]{meta='title="src/admin/resources/products.rs"'}

The slug follows the name until you edit it. The server checks the slug pattern, unique SKU and nonnegative price. The money mask controls how you enter the price. The table shows it in USD.

The [category tree](../forms/tree-selects.md) arranges labels by `Category::parent_id` and saves your choice to `Product::category_id`. The **Media** section accepts up to eight images on the public disk. Use it only for photos intended for the storefront.

## Categories edit in modals under the catalog

Mark `CategoryResource` as [simple](../resources/simple-resources.md) to create and edit categories in a modal. Here the tree writes to `Category::parent_id` itself. Use `ignore_record` to exclude the category you're editing and its descendants.

::include[../../../rust/examples/shop/docs/tutorial/src/products.rs#tutorial/products/10]{meta='title="src/admin/resources/categories.rs"'}

Declare both modules in `src/admin/resources/mod.rs` and re-export `ProductResource` and `CategoryResource`. Keep the dashboard and resources modules in `src/admin/mod.rs`. Define `Department::Catalog` and register both resources under it.

::include[../../../rust/examples/shop/docs/tutorial/src/products.rs#tutorial/products/11]{meta='title="src/admin/mod.rs"'}

Open **Products**, search for `Aria` and check the SKU below the name. Clear the search, sort by price and filter by status. Choose a different category on **Edit** and check its name in the list.

Open **Categories** and edit **Audio**. Check which branches appear under **Parent**. The server also rejects a parent that would create a cycle.

## What you built

- Related product and category models with factories and seed data.
- A product editor with a category tree and a photo gallery.
- A searchable product list with price sorting and two filters.
- Category modals and product counts under **Catalog**.

## Next

[Decide who does what](roles.md)
