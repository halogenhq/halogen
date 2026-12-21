---
title: Build your first resource
description: Build a Products resource with typed fields, a searchable table, a policy and focused request tests.
type: tutorial
related:
  - getting-started/installation
  - getting-started/development
  - forms/text-input
  - test-and-deploy/set-up-tests
prerequisites:
  - getting-started/installation
---

Build a Products resource with a validated form and a searchable list in about 15 minutes. The deletion rule keeps products with remaining stock in the catalog.

![Shop's product form with details, pricing, inventory and category fields.](../../../art/product-light.webp)

## Before you start

Finish [Install Halogen](installation.md) and verify that you can sign in at `/admin`. This focused resource uses fewer fields than the complete Shop form shown above.

## Products have a database table

Generate the migration:

```shell
laravel make:migration create_products_table
```

The command writes the file in `database/migrations`, adds it to the `All` list in `database/migrations/migrations.go` and starts the table with its ID and timestamps. Fill in the columns:

::include[../../../go/examples/shop/docs/getting-started/quickstart/migrations/2026_12_10_090000_create_products_table.go#getting-started/quickstart/2]{meta='title="database/migrations/2026_12_10_090000_create_products_table.go"'}

```shell
laravel migrate
```

The table stores a unique SKU and defaults stock to zero. Its decimal price stays a decimal in the model, a `numeric.Decimal`.

## The model owns its deletion rule

Write the model, its policy and its factory:

::include[../../../go/examples/shop/docs/getting-started/quickstart/models/product.go#getting-started/quickstart/4]{meta='title="models/product.go"'}

::include[../../../go/examples/shop/docs/getting-started/quickstart/policies/products.go#getting-started/quickstart/4]{meta='title="policies/products.go"'}

::include[../../../go/examples/shop/docs/getting-started/quickstart/database/factories/product.go#getting-started/quickstart/4]{meta='title="database/factories/product.go"'}

Laravel Go reads each exported field as the column of its snake-case name, so `SKU` is `sku`. The `db:",default"` tag lets an insert leave `stock` to its database default, and tells the panel that a create needn't set it. Each ability is a function that returns an `auth.Ability[models.User]`; `DeleteProduct` returns a reason when stock prevents deletion. Run `go build ./...` to catch a misspelled field or a mismatched type.

## The panel has a form and searchable list

Generate the resource:

```shell
laravel make:halogen-resource Product --generate
```

The generator reads the model and its table and writes `admin/products.go`, with a policy that allows every ability and a warning to narrow it, and `admin/products_test.go` beside it. It warns when `database/factories` has no factory that the test creates its records with. Its last line asks you to list the resource with `.Resources(Products())` on the panel: add that call in `admin/panel.go`. Then replace the generated resource with this declaration, which names the policy, the decimal price input and the money column:

::include[../../../go/examples/shop/docs/getting-started/quickstart/admin/products.go#getting-started/quickstart/6]{meta='title="admin/products.go"'}

Open **Products**. The list displays names, USD prices and stock. The name column is searchable and the headings offer sorting. [`TextInput`](../../forms/text-input.md) supplies the numeric constraint and the prefix; the text columns' `Money` and `Numeric` format the values. `NavigationIcon` puts a package icon beside **Products** in the sidebar, and `RecordTitleAttribute` names each product by its name in page titles and toasts.

The panel's `Register` checks the declaration when the server restarts. A policy that leaves out `ViewAny`, `Create`, `Update` or `Delete` stops the application, and so does a form whose create could leave out a column that the model requires, such as the SKU.

## Invalid and denied operations are visible

Create a product with stock `5`, then try the same SKU on another product. The server rejects the duplicate. Leave the price empty to check required validation, then submit a nonnegative price and save.

The product with remaining stock cannot be deleted. Change its stock to `0` and save; the policy permits deletion. Search for part of its name and sort by price to check the table declarations too.

These outcomes come from validation and policy checks on the server. [How a panel handles a request](../concepts/request-lifecycle.md) explains why changing a browser control doesn't bypass them.

## Request checks and schema snapshots cover the resource

Use the generated test file. The application's `tests.New` builds the application for each test, and `factories.User` and `factories.Product` make its records:

::include[../../../go/examples/shop/admin/products_test.go#getting-started/quickstart/7]{meta='title="admin/products_test.go"'}

The factory leaves stock at zero, which lets the smoke test's user delete the product under your policy. `AssertResourceSmoke` compares requests with policy answers: it walks the list with each sort, filter and tab, opens the create and edit pages, updates the record, deletes it and creates it again, and checks every page it reads against the contract. `AssertSchemaSnapshot` records the schema that the user sees in `admin/testdata/snapshots/products.user.json`. Its last argument names the role of the file; it takes any string type, so an application with roles passes the user's role, such as `models.RoleAdmin`. Run:

```shell
go test ./admin -run TestProducts
```

A missing snapshot is written for review and fails its assertion. Read it before accepting the file, then rerun the command. Commit the reviewed snapshot with the declaration.

## What you built

- A product table and typed model.
- A stock-dependent deletion policy.
- A validated form and searchable, sortable list.
- A smoke test and reviewable schema snapshot.

## Next

[Validate input](../../forms/validation.md)
