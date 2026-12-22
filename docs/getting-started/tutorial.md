---
title: "Tutorial: the catalog"
description: Build a searchable product catalog, let staff look up stock and reserve price changes for admins.
type: tutorial
related:
  - getting-started/installation
  - getting-started/tutorial-orders
  - resources/definition
  - users-and-access/authorization
---

Olivia sets prices. Sam looks up products while packing orders. [Set up the shop](#set-up) to build their catalog and continue through all four chapters.

![Shop’s product editor with price, stock, photos and category.](../../art/product-light.webp)

## A single resource in an existing panel [#quickstart]

For a shorter exercise, use an [installed panel](installation.md) with no products table. This exercise ends at the snapshot. Skip it if you're building Shop, which has its own products table.

```sh
laravel make:migration create_products_table
```

Keep the generated filename:go[ and its entry in `database/migrations/migrations.go`]. Give each SKU a unique index.

::include[../../rust/examples/shop/docs/getting-started/src/tutorial.rs#getting-started/tutorial/quickstart-2]{meta='title="database/migrations/2026_12_10_090000_create_products_table.rs"'}

::include[../../go/examples/shop/docs/getting-started/tutorial/quickstart/migrations/2026_12_10_090000_create_products_table.go#getting-started/tutorial/quickstart-2]{meta='title="database/migrations/2026_12_10_090000_create_products_table.go"'}

```sh
laravel migrate
```

Put the deletion rule beside the model's other abilities. The :rust[`#[default]` attribute]:go[`db:",default"` tag] lets the factory leave stock at its database default of zero.

:::go
Keep the package declarations. Import `context`, `go.laravel.com/auth` and your `models` in the policy file. The factory needs `strings`, `go.laravel.com/factory` and `models`.
:::

::include[../../rust/examples/shop/docs/getting-started/src/tutorial.rs#getting-started/tutorial/quickstart-4]{meta='title="src/models/product.rs"'}

::include[../../go/examples/shop/docs/getting-started/tutorial/quickstart/models/product.go#getting-started/tutorial/quickstart-4]{meta='title="models/product.go"'}

::include[../../go/examples/shop/docs/getting-started/tutorial/quickstart/policies/products.go#getting-started/tutorial/quickstart-4]{meta='title="policies/products.go"'}

::include[../../go/examples/shop/docs/getting-started/tutorial/quickstart/database/factories/product.go#getting-started/tutorial/quickstart-4]{meta='title="database/factories/product.go"'}

:::rust
Declare `mod product;` in `src/models/mod.rs` and re-export `Product`, `ProductPolicy` and `ProductFactory`. Run `cargo check`.
:::

:::go
Run `go build ./...`. The generator reads the migrated table and model.
:::

```sh
laravel make:halogen-resource Product --generate
```

:rust[Check the generated module exports and panel registration.]:go[Add `.Resources(Products())` to the panel. Use Halogen’s `form`, `schema` and `table` packages and your `models` and `policies`.] Replace the generated resource.

::include[../../rust/examples/shop/docs/getting-started/src/tutorial.rs#getting-started/tutorial/quickstart-6]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/getting-started/tutorial/quickstart/admin/products.go#getting-started/tutorial/quickstart-6]{meta='title="admin/products.go"'}

Open **Products**. Check that the list shows the SKU beneath the name, prices in USD and whole units in stock. Create **Desk lamp**, SKU `LAMP-01`, price `25.00`, stock `5`. Try the same SKU and an empty price on another product. Correct both errors, save, search for `lamp` and sort by price. Check that you can delete the lamp only after setting stock to zero.

Use the generated test file to exercise the resource and record its schema.:go[ Keep the test in package `admin_test`.]

::include[../../rust/examples/shop/docs/getting-started/tests/samples/tutorial.rs#getting-started/tutorial/quickstart-7]{meta='title="tests/products_resource.rs"'}

::include[../../go/examples/shop/admin/products_test.go#getting-started/tutorial/quickstart-7]{meta='title="admin/products_test.go"'}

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

When the snapshot is missing, the test writes :rust[`tests/snapshots/products.user.json`]:go[`admin/testdata/snapshots/products.user.json`] and fails. Review the form and table, rerun the command and commit the snapshot.

## Set up the shop [#set-up]

:::rust
Start in a separate directory with the [required tools](installation.md#requirements), Laravel CLI, Node for the starter frontend and a disposable PostgreSQL database named `shop`. Choose Rust.

```sh
laravel new shop
cd shop
cargo add halogen halogen-react
```

Set the connection in `.env`. Enable `database-postgres` on `laravel-rust`.

```ini
APP_NAME=Shop
DB_CONNECTION=postgres
DATABASE_URL=postgres://postgres@127.0.0.1/shop
```

Replace the user model. Re-export `Role`, `User` and `UserFactory` from `src/models/mod.rs`.
:::

:::go
Start in a separate directory with the [required tools](installation.md#requirements), Laravel CLI, Node for the starter frontend and a disposable PostgreSQL database named `shop`.

```sh
laravel new shop --go
cd shop
go get halogenhq.dev/halogen/console
```

Keep the application key in `.env` and register the PostgreSQL driver in `bootstrap/app.go`.

```ini
APP_NAME=Shop
DATABASE_URL=postgres://localhost/shop
```

Keep each file's package declaration and substitute your module name for `shop` in imports. Declare the roles above `User`. Add a `Role` field of type `Role` tagged `json:"role"`. Keep the authentication methods. Replace the factory, retaining `Unverified`.
:::

::include[../../rust/examples/shop/docs/getting-started/src/tutorial.rs#getting-started/tutorial/set-up-4]{meta='title="src/models/user.rs"'}

::include[../../go/examples/shop/models/user.go#getting-started/tutorial/set-up-4]{meta='title="models/user.go"'}

::include[../../go/examples/shop/database/factories/user.go#getting-started/tutorial/set-up-4]{meta='title="database/factories/user.go"'}

:rust[Replace the users and sessions migration. Keep the other migrations.]:go[Replace the users migration function. Keep `context` and `go.laravel.com/schema` and the separate sessions, cache and jobs migrations.]

::include[../../rust/examples/shop/database/migrations/0001_01_01_000000_create_users_table.rs#getting-started/tutorial/set-up-5]{meta='title="database/migrations/0001_01_01_000000_create_users_table.rs"'}

::include[../../go/examples/shop/database/migrations/migrations.go#getting-started/tutorial/set-up-5]{meta='title="database/migrations/0001_01_01_000000_create_users_table.go"'}

:::rust
Run `cargo check`. Add the command provider inside `configure()`, keeping the starter configuration.
:::

:::go
In `bootstrap/app.go`, import `halogenhq.dev/halogen/console`. In `Options` assign the options literal to `options`, append `console.New[models.User]()` to `options.Packages` and return `options`.

```sh
laravel halogen:install --renderer halogenhq.dev/halogen/react
```

Import your `admin` package and replace the append with this registration.
:::

::include[../../rust/examples/shop/docs/getting-started/src/tutorial.rs#getting-started/tutorial/set-up-6]{meta='title="src/app.rs"'}

::include[../../go/examples/shop/docs/getting-started/tutorial/set-up/bootstrap/app.go#getting-started/tutorial/set-up-6]{meta='title="bootstrap/app.go"'}

:::rust
```sh
laravel halogen:install
```

Check the installer report for module declarations. Keep `providers.add(admin::panel());` and `tests/panel_boots.rs`. Remove the temporary provider. Export `AdminPolicy` from `src/policies/mod.rs`.
:::

:::go
Keep `admin/panel_test.go`. Run `go mod tidy` and create package `policies`.
:::

:::warning
Shop keeps customers separate from team accounts. This policy admits every signed-in user. Restrict entry if your users table includes buyers.
:::

::include[../../rust/examples/shop/src/policies/admin.rs#getting-started/tutorial/set-up-8]{meta='title="src/policies/admin.rs"'}

::include[../../go/examples/shop/policies/policies.go#getting-started/tutorial/set-up-8]{meta='title="policies/policies.go"'}

Seed both roles.

::include[../../rust/examples/shop/database/seeders/team.rs#getting-started/tutorial/set-up-9]{meta='title="database/seeders/team.rs"'}

::include[../../go/examples/shop/database/seeders/team.go#getting-started/tutorial/set-up-9]{meta='title="database/seeders/team.go"'}

:rust[Declare `mod team;` and `pub use team::team;` alongside the default seeder.]:go[In `database/seeders/seeders.go` keep `All`. Replace the body of `database` with this call followed by `return nil`. Remove unused model and factory imports.]

::include[../../rust/examples/shop/docs/getting-started/tests/samples/tutorial.rs#getting-started/tutorial/set-up-10]{meta='title="database/seeders/mod.rs"'}

::include[../../go/examples/shop/database/seeders/seeders.go#getting-started/tutorial/set-up-10]{meta='title="database/seeders/seeders.go"'}

:::warning
Every `migrate:fresh` below drops all tables. Check the connection before each reset. Use the seeded accounts only in development.
:::

```sh
laravel migrate:fresh --seed
```

Copy `logo.svg`, `logo-dark.svg` and `favicon.svg` into `public/` from :rust[[Shop's public files](https://github.com/halogenhq/halogen/tree/main/rust/examples/shop/public)]:go[[Shop's public files](https://github.com/halogenhq/halogen/tree/main/go/examples/shop/public)]. Give the dashboard an empty slug to open it at `/admin`.

::include[../../rust/examples/shop/docs/getting-started/src/tutorial.rs#getting-started/tutorial/set-up-12]{meta='title="src/admin/dashboard.rs"'}

::include[../../go/examples/shop/docs/getting-started/tutorial/set-up/admin/dashboard.go#getting-started/tutorial/set-up-12]{meta='title="admin/dashboard.go"'}

:rust[Keep `pub mod dashboard;` and `pub mod resources;` with an empty resources module.]:go[Replace the generated panel's imports and declarations.]

::include[../../rust/examples/shop/docs/getting-started/src/tutorial.rs#getting-started/tutorial/set-up-13]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/getting-started/tutorial/set-up/admin/panel.go#getting-started/tutorial/set-up-13]{meta='title="admin/panel.go"'}

:::rust
```sh
laravel dev
```
:::

:::go
```sh
go test ./admin
laravel dev
```
:::

Open `/admin`. Sign in as Olivia (`admin@example.com`) and then Sam (`staff@example.com`), both with `password`. Check the logo in both themes.

## Products and categories [#products]

Keep the generated timestamps so categories exist before products reference them. PostgreSQL needs permission to install `unaccent` for [accent-insensitive search](../tables/search.md).

:::rust
```sh
laravel make:migration create_categories_table
laravel make:migration create_products_table
laravel make:migration create_unaccent_extension
```
:::

:::go
```sh
laravel make:migration create_unaccent_extension
laravel make:migration create_categories_table
laravel make:migration create_products_table
```

Keep each generated registration. Import `context` and `go.laravel.com/db` for the extension, `context` and `go.laravel.com/schema` for the tables.
:::

::include[../../rust/examples/shop/database/migrations/0001_01_01_000004_create_categories_table.rs#getting-started/tutorial/products-2]{meta='title="database/migrations/0001_01_01_000004_create_categories_table.rs"'}

::include[../../go/examples/shop/database/migrations/migrations.go#getting-started/tutorial/products-2]{meta='title="database/migrations/create_categories_table.go"'}

::include[../../rust/examples/shop/database/migrations/0001_01_01_000005_create_products_table.rs#getting-started/tutorial/products-3]{meta='title="database/migrations/0001_01_01_000005_create_products_table.rs"'}

::include[../../go/examples/shop/database/migrations/migrations.go#getting-started/tutorial/products-3]{meta='title="database/migrations/create_products_table.go"'}

::include[../../rust/examples/shop/docs/getting-started/src/tutorial.rs#getting-started/tutorial/products-4]{meta='title="database/migrations/0001_01_01_000002_create_unaccent_extension.rs"'}

::include[../../go/examples/shop/database/migrations/migrations.go#getting-started/tutorial/products-4]{meta='title="database/migrations/create_unaccent_extension.go"'}

### The catalog has stock and prices

Use the slug in product URLs. Give each product a category and each category an optional parent.

:::go
Put both models in `models/catalog.go`, add the factories and put the four abilities per model beside `ViewPanel`.
:::

::include[../../rust/examples/shop/docs/getting-started/src/tutorial.rs#getting-started/tutorial/products-5]{meta='title="src/models/product.rs"'}

::include[../../go/examples/shop/docs/getting-started/tutorial/products/models/catalog.go#getting-started/tutorial/products-5]{meta='title="models/catalog.go"'}

::include[../../rust/examples/shop/docs/getting-started/src/tutorial.rs#getting-started/tutorial/products-6]{meta='title="src/models/category.rs"'}

::include[../../go/examples/shop/docs/getting-started/tutorial/products/models/catalog.go#getting-started/tutorial/products-6]{meta='title="models/catalog.go"'}

::include[../../go/examples/shop/database/factories/product.go#getting-started/tutorial/products-5]{meta='title="database/factories/product.go"'}

::include[../../go/examples/shop/docs/getting-started/tutorial/products/policies/catalog.go#getting-started/tutorial/products-5]{meta='title="policies/policies.go"'}

::include[../../go/examples/shop/docs/getting-started/tutorial/products/policies/catalog.go#getting-started/tutorial/products-6]{meta='title="policies/policies.go"'}

:::rust
Declare `mod product;` and `mod category;` in `src/models/mod.rs`. Export both models, policies and factories plus `ProductStatus`. Run `cargo check`.

Copy [catalog.rs](https://github.com/halogenhq/halogen/blob/main/rust/examples/shop/database/seeders/catalog.rs) to `database/seeders/`. Add `mod catalog;` and `pub use catalog::catalog;` to the seeders module.
:::

:::go
Run `go build ./...`. Copy [catalog.go](https://github.com/halogenhq/halogen/blob/main/go/examples/shop/database/seeders/catalog.go) to `database/seeders/` and adjust the model import. Call it after `team` before `return nil`.
:::

::include[../../rust/examples/shop/docs/getting-started/tests/samples/tutorial.rs#getting-started/tutorial/products-7]{meta='title="database/seeders/mod.rs"'}

::include[../../go/examples/shop/database/seeders/seeders.go#getting-started/tutorial/products-7]{meta='title="database/seeders/seeders.go"'}

```sh
laravel migrate:fresh --seed
```

The seed creates eight categories and eighteen products.

### Products appear under Catalog

Use the same statuses for the form buttons, badges and filter. A product starts in **Draft**. The slug follows the name until you edit the slug.

:rust[Import `HasOptions` for `ProductStatus::options()`. Both resources use `Department`, defined below.]:go[Add the status helpers before the resource.] The [upload field](../forms/file-upload.md) accepts up to eight photos on the public disk.

::include[../../rust/examples/shop/docs/getting-started/src/tutorial.rs#getting-started/tutorial/products-9]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/getting-started/tutorial/admin/statuses.go#getting-started/tutorial/products-9]{meta='title="admin/statuses.go"'}

::include[../../go/examples/shop/docs/getting-started/tutorial/admin/products.go#getting-started/tutorial/products-9]{meta='title="admin/products.go"'}

Use :rust[`simple`]:go[`Simple`] for categories so the editor opens in a [list modal](../resources/pages.md#simple-resources). On the [parent tree](../forms/relationship-select.md#tree-selects), :rust[`ignore_record`]:go[`IgnoreRecord`] excludes the category and its descendants.

::include[../../rust/examples/shop/docs/getting-started/src/tutorial.rs#getting-started/tutorial/products-10]{meta='title="src/admin/resources/categories.rs"'}

::include[../../go/examples/shop/docs/getting-started/tutorial/admin/categories.go#getting-started/tutorial/products-10]{meta='title="admin/categories.go"'}

:rust[Declare both modules in `src/admin/resources/mod.rs` and export `ProductResource` and `CategoryResource`. Keep the panel's module declarations.]:go[Import `halogenhq.dev/halogen/navigation` and `halogenhq.dev/halogen/schema`. Register both resources before `return panel` and run `go test ./admin`.]

::include[../../rust/examples/shop/docs/getting-started/src/tutorial.rs#getting-started/tutorial/products-11]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/getting-started/tutorial/admin/panel.go#getting-started/tutorial/products-11]{meta='title="admin/panel.go"'}

Search **Products** for `Aria`. Choose **Headphones** under **Audio**, save and check the badge. Clear the search, sort by price and filter by status. Edit **Audio** under **Categories** and verify **Headphones** is absent from **Parent**.

## Roles

Both accounts can edit the catalog. Replace the category policy first. :rust[Keep the model and factory. Merge imports without importing the local model. Export `keeps_catalog` from `src/models/mod.rs`.]:go[Keep `everyone` and `ViewPanel` in the policy file.]

::include[../../rust/examples/shop/docs/getting-started/src/tutorial.rs#getting-started/tutorial/roles-1]{meta='title="src/models/category.rs"'}

::include[../../go/examples/shop/policies/policies.go#getting-started/tutorial/roles-1]{meta='title="policies/policies.go"'}

Reuse :rust[`keeps_catalog` in the product policy, merging the imports as before]:go[`keepsCatalog` in the four product abilities].

::include[../../rust/examples/shop/docs/getting-started/src/tutorial.rs#getting-started/tutorial/roles-2]{meta='title="src/models/product.rs"'}

::include[../../go/examples/shop/policies/policies.go#getting-started/tutorial/roles-2]{meta='title="policies/policies.go"'}

Run :rust[`cargo check`]:go[`go test ./admin`]. As Sam, search both lists and visit `/admin/products/create` directly. Expect `403`. As Olivia, open the same URL and edit a category.

**Next** · [Connect customers to orders](tutorial-orders.md).
