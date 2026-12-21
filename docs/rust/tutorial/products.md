---
title: Manage products and categories
description: Build Shop's catalog and use one product status enum for the editor, list badges and filters.
type: tutorial
related:
  - forms/checkbox-list
  - forms/relationship-select
  - tables/select-filter
  - resources/simple-resources
  - tutorial/roles
prerequisites:
  - tutorial/set-up
---

Give the team a catalog they can search by name and filter by category or status. You'll use one enum for the status buttons on the product form, the badges in the list and the filter above it.

![Shop's product editor with pricing, inventory, photos, status and category.](../../../art/product-light.webp)

## Before you start

Finish [Set up the shop](set-up.md). Keep the panel, development database and team seeder. Both roles can edit the catalog until the [roles chapter](roles.md).

## Products and categories have storage

Generate both migrations. Keep the timestamps the generator assigns so the categories table exists before the products table refers to it.

```shell
laravel make:migration create_categories_table
laravel make:migration create_products_table
```

A category at the top of the tree has no parent. When you delete a parent, the database clears the reference on its children.

::include[../../../rust/examples/shop/database/migrations/0001_01_01_000004_create_categories_table.rs#tutorial/products/2]{meta='title="database/migrations/0001_01_01_000004_create_categories_table.rs"'}

Every product belongs to a category. Give the SKU and slug separate unique constraints. Two products mustn't share either identifier, even when their other values differ.

::include[../../../rust/examples/shop/database/migrations/0001_01_01_000005_create_products_table.rs#tutorial/products/3]{meta='title="database/migrations/0001_01_01_000005_create_products_table.rs"'}

For PostgreSQL, run `laravel make:migration create_unaccent_extension`. The [list search](../tables/search.md) uses `unaccent` to match accented names. Check that the migration account can install the extension if it's missing. This migration skips the statement on other drivers.

::include[../../../rust/examples/shop/docs/tutorial/src/products.rs#tutorial/products/4]{meta='title="database/migrations/0001_01_01_000002_create_unaccent_extension.rs"'}

## Models carry catalog types and factories

Start with `ProductStatus` in the product module. Derive `halogen::HasLabel` to turn a variant name into a label and [`halogen::HasOptions`](https://docs.rs/halogen/latest/halogen/trait.HasOptions.html) to list the variants in declaration order. The first option is **Draft**, followed by **Active** and **Archived**.

::include[../../../rust/examples/shop/docs/tutorial/src/products.rs#tutorial/products/5]{meta='title="src/models/product.rs"'}

The serialized value of `ProductStatus::Active` is `active`. Its label is **Active**. Deriving `HasColor` and `HasIcon` gives that same variant a success color and a check icon. You can change how the team sees a status without changing its stored value.

Use the product's slug in URLs. On `Category`, define `products` as the other side of `Product::category` and point the optional `parent` back to `Category`.

::include[../../../rust/examples/shop/docs/tutorial/src/products.rs#tutorial/products/6]{meta='title="src/models/category.rs"'}

Declare `mod product;` and `mod category;` in `src/models/mod.rs`. Re-export `Product`, `ProductStatus`, `ProductPolicy` and `ProductFactory` from `product`. Re-export `Category`, `CategoryPolicy` and `CategoryFactory` from `category`. Run `cargo check` with both modules in place.

## The store has catalog data

Copy [the catalog seeder](https://github.com/halogenhq/halogen/blob/main/rust/examples/shop/database/seeders/catalog.rs) into `database/seeders/catalog.rs`. Declare `mod catalog;` and `pub use catalog::catalog;` alongside the team seeder. Call `catalog` after `team`.

::include[../../../rust/examples/shop/docs/tutorial/tests/samples/products.rs#tutorial/products/7]{meta='title="database/seeders/mod.rs"'}

:::warning
Check the development database connection first. This command drops every table before it runs the migrations and seeders.
:::

```shell
laravel migrate:fresh --seed
```

The seed gives you eight categories and eighteen products. You'll use **Aria Wireless Headphones** to check the category tree.

## Products have a typed form and table

Create `ProductResource`. Import the `HasOptions` trait so you can call `ProductStatus::options()`. Each call returns the typed values paired with their labels. Look for the same pairs in three places.

| Builder | Where the pairs go | What to check |
|---|---|---|
| [`ToggleButtons`](../../forms/checkbox-list.md#toggle-buttons) | `options` | The editor offers all three statuses and starts on **Draft** for a create. |
| [`TextColumn`](../tables/text-column.md) | `labels` | Each badge shows the label for the saved value. |
| [`SelectFilter`](../tables/select-filter.md) | `options` | Choosing **Active** limits the list to products with that value. |

Both resources use `crate::admin::Department`. You'll declare it when you register them together.

::include[../../../rust/examples/shop/docs/tutorial/src/products.rs#tutorial/products/9]{meta='title="src/admin/resources/products.rs"'}

The slug follows the name until you edit it. The server checks its pattern, SKU uniqueness and the minimum price. The mask guides price entry and the list formats the amount in USD.

The [category tree](../../forms/relationship-select.md#tree-selects) follows `Category::parent_id` and writes `Product::category_id`. The **Media** section stores up to eight images on the public disk. Choose photos you want shoppers to see.

## Categories edit in modals under the catalog

Mark `CategoryResource` as [simple](../resources/simple-resources.md) to keep the list open while you edit a category. Here the tree writes to `Category::parent_id`. Call `ignore_record` to exclude the current category and its descendants.

::include[../../../rust/examples/shop/docs/tutorial/src/products.rs#tutorial/products/10]{meta='title="src/admin/resources/categories.rs"'}

In `src/admin/resources/mod.rs`, declare both resource modules and re-export `ProductResource` and `CategoryResource`. Keep the dashboard and resources modules in `src/admin/mod.rs`. Define `Department::Catalog` and register the two resources under it.

::include[../../../rust/examples/shop/docs/tutorial/src/products.rs#tutorial/products/11]{meta='title="src/admin/mod.rs"'}

Open **Products** and search for `Aria`. Check the SKU under the name. Edit the product, choose **Headphones** under **Audio** and save. Check the category and status badge in the list. Clear the search, sort by price and filter by the status you saw.

Open **Categories** and edit **Audio**. Its child **Headphones** should be absent from **Parent**. The server also rejects a parent that would form a cycle.

## What you built

- A seeded catalog with nested categories and product counts.
- A product editor with a category tree and public photos.
- One set of status choices shared by the form, list and filter.
- Category modals that keep the list in view.

## Next

[Decide who does what](roles.md)
