---
title: Manage products and categories
description: Build a catalog with nested categories, a product form and a list the team can search, sort and filter.
type: tutorial
related:
  - forms/text-input
  - forms/file-upload
  - tables/filters
  - tutorial/roles
prerequisites:
  - tutorial/set-up
---

Put Headphones under Audio, then assign the Aria headphones to that shelf. The product form keeps the category and status beside the details on wide screens.

![Shop's product form with pricing, inventory, media and a category choice.](../../../art/product-light.webp)

## Before you start

Finish [Set up the shop](set-up.md). Keep the team seeder, the panel and its empty dashboard. Both roles can change the catalog until the [roles chapter](roles.md).

## Products and categories have storage

Generate the migrations in this order. Keep their generated filenames and entries in `database/migrations/migrations.go`. The titles below name the functions by the part after the timestamp.

```shell
laravel make:migration create_unaccent_extension
laravel make:migration create_categories_table
laravel make:migration create_products_table
```

Replace the generated functions. Each takes `context.Context`, and the table definitions use `go.laravel.com/schema`. A top-level category has no parent, and a product must belong to a category.

::include[../../../go/examples/shop/database/migrations/migrations.go#tutorial/products/2]{meta='title="database/migrations/create_categories_table.go"'}

::include[../../../go/examples/shop/database/migrations/migrations.go#tutorial/products/3]{meta='title="database/migrations/create_products_table.go"'}

For the extension migration, import `go.laravel.com/db` beside `context`. PostgreSQL folds accents with `unaccent` when the list [searches](../../tables/search.md), and the migration checks the dialect before it runs the statement. Your database user needs permission to install the extension when it's absent.

::include[../../../go/examples/shop/database/migrations/migrations.go#tutorial/products/4]{meta='title="database/migrations/create_unaccent_extension.go"'}

## Models carry catalog types and factories

In package `models`, put both declarations in one file. The product's slug identifies it in URLs. Its status gives the form and the table their labels, colors and icons.

::include[../../../go/examples/shop/docs/tutorial/products/models/catalog.go#tutorial/products/5]{meta='title="models/catalog.go"'}

::include[../../../go/examples/shop/docs/tutorial/products/models/catalog.go#tutorial/products/6]{meta='title="models/catalog.go"'}

Add the factories. A product gets a category of its own, so a test can create one without seeding the catalog.

::include[../../../go/examples/shop/database/factories/product.go#tutorial/products/5]{meta='title="database/factories/product.go"'}

Add these abilities beside `ViewPanel` in the policy file. Each returns the same `everyone` function as the panel.

::include[../../../go/examples/shop/docs/tutorial/products/policies/catalog.go#tutorial/products/5]{meta='title="policies/policies.go"'}

::include[../../../go/examples/shop/docs/tutorial/products/policies/catalog.go#tutorial/products/6]{meta='title="policies/policies.go"'}

Run `go build ./...` with both models in place. The parent points back to a category, and `ProductsCount` holds the aggregate for the list.

## The store has catalog data

Copy [Shop's catalog seeder](https://github.com/halogenhq/halogen/blob/main/go/examples/shop/database/seeders/catalog.go) into `database/seeders/`, with the model import of your module. Add the call after `team` and before `return nil` in `database`.

::include[../../../go/examples/shop/database/seeders/seeders.go#tutorial/products/7]{meta='title="database/seeders/seeders.go"'}

:::warning
This reset replaces the contents of your development database. Check the connection before you run it.
:::

```shell
laravel migrate:fresh --seed
```

The seed creates eight categories and eighteen products. The two accounts keep their development passwords.

## Products have a typed form and table

Add the status helpers to package `admin`. Order statuses use the same helpers.

::include[../../../go/examples/shop/docs/tutorial/admin/statuses.go#tutorial/products/9]{meta='title="admin/statuses.go"'}

Build the resource. The form and the table receive a product whose field pointers name its columns, and the panel [checks those pointers as it starts](../concepts/type-safety.md).

::include[../../../go/examples/shop/docs/tutorial/admin/products.go#tutorial/products/9]{meta='title="admin/products.go"'}

The slug follows the name until you edit it. The database backs the form's checks for a unique slug and SKU. The price input takes amounts from zero up, and the list shows them in USD. The [category tree](../../forms/relationship-select.md#tree-selects) arranges the categories by their parents and saves your choice to the product's category. The [upload field](../../forms/file-upload.md) keeps up to eight photos on the public disk.

## Categories edit in modals under the catalog

Mark the categories' resource [simple](../../resources/pages.md#simple-resources) with `Simple`, to create and edit categories from the list in a modal. The parent's tree writes the category's own parent, and `IgnoreRecord` leaves out the category you're editing and its descendants.

::include[../../../go/examples/shop/docs/tutorial/admin/categories.go#tutorial/products/10]{meta='title="admin/categories.go"'}

Import `halogenhq.dev/halogen/navigation` in the panel file, and insert the registration before `return panel`. Register both resources together, so the product's tree can resolve its category choices.

::include[../../../go/examples/shop/docs/tutorial/admin/panel.go#tutorial/products/11]{meta='title="admin/panel.go"'}

Run `go test ./admin`. In **Products**, search for `Aria`, then clear the search, sort by price and filter by status. Edit the headphones and find **Headphones** under **Audio**. The list shows the category's name after you save.

Open **Categories** and edit **Audio** in its modal. Check that you can't make **Headphones** its parent.

## What you built

- Nested categories and a seeded catalog.
- A product editor with pricing, stock and photos.
- A searchable product list and a category list with product counts.

## Next

[Decide who does what](roles.md)
