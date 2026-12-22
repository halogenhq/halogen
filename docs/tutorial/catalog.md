---
title: Building the Catalog
description: Set up a store's admin panel and give it products, categories and two roles.
type: tutorial
related:
  - getting-started/quickstart
  - tutorial/customers-and-orders
  - resources/index
  - users/policies
---

## Introduction

In this tutorial you build the admin panel of Shop, a small online store. Two people use it. Olivia runs the store and sets the prices. Sam packs the orders and looks things up.

![The product editor of Shop, with price, stock, photos and category.](../../art/product-light.webp)

### What you will build [#quickstart]

The tutorial has four chapters, and each one ends with something you can use:

1. **The catalog**, on this page: products, categories and what each role may do.
2. [**Customers and orders**](customers-and-orders.md): a list the team works through, and a page for each order.
3. [**Actions and the dashboard**](actions-and-dashboard.md): a button that ships orders, and charts of the sales.
4. [**Testing and shipping**](testing-and-shipping.md): tests, health checks and a deployment.

If you only want to add one resource to a panel you already have, follow the [quickstart](../getting-started/quickstart.md) instead.

You may compare your code with the finished store at any time. [Try the example store](../getting-started/index.md#example-apps) explains how to run it.

## Setting up the shop [#set-up]

You need the [tools that Halogen requires](../getting-started/installation.md#requirements), the Laravel CLI, Git, Node for the starter's frontend and an empty PostgreSQL database named `shop`.

The `laravel new` command makes a Laravel 0.5 application, which [Halogen 0.5 doesn't support](../prologue/support-policy.md#laravel-versions). Shop starts from Laravel's 0.4 starter instead.

:::rust
Create the application and add Halogen:

```sh
git clone --depth 1 --branch v0.4.0 https://github.com/laravel/rust shop
cd shop
rm -rf .git
npm install
laravel key:generate
cargo add halogen@0.5 halogen-react@0.5
```

The starter already uses PostgreSQL. Set the name and the connection in `.env`:

```ini
APP_NAME=Shop
DB_CONNECTION=postgres
DATABASE_URL=postgres://postgres@127.0.0.1/shop
```
:::

:::go
Create the application and add Halogen:

```sh
git clone --depth 1 --branch v0.4.0 https://github.com/laravel/go shop
cd shop
rm -rf .git
npm install
laravel key:generate
go get halogenhq.dev/halogen/console@v0.5.1
```

The starter already uses PostgreSQL. Set the name and the connection in `.env`, and keep the application key that is already there:

```ini
APP_NAME=Shop
DATABASE_URL=postgres://localhost/shop
```

The samples import packages from a module called `shop`. The starter's module is called `app`, so write `app/models` where a sample has `shop/models`.
:::

### Adding a role to the user

:::rust
Olivia and Sam may do different things, so each user needs a role. Replace the user model, and export `Role`, `User` and `UserFactory` from `src/models/mod.rs`:
:::

:::go
Olivia and Sam may do different things, so each user needs a role. Declare the roles above `User`, and add a `Role` field of type `Role` with the tag `json:"role"` to it:
:::

::include[../../rust/examples/shop/docs/getting-started/src/tutorial.rs#getting-started/tutorial/set-up-4]{meta='title="src/models/user.rs"'}

::include[../../go/examples/shop/models/user.go#getting-started/tutorial/set-up-4]{meta='title="models/user.go"'}

:::go
Replace the user factory too, and keep its `Unverified` state:
:::

::include[../../go/examples/shop/database/factories/user.go#getting-started/tutorial/set-up-4]{meta='title="database/factories/user.go"'}

The table needs the column as well. Replace the migration that creates the users, and keep the others as they are:

::include[../../rust/examples/shop/database/migrations/0001_01_01_000000_create_users_table.rs#getting-started/tutorial/set-up-5]{meta='title="database/migrations/0001_01_01_000000_create_users_table.rs"'}

::include[../../go/examples/shop/database/migrations/migrations.go#getting-started/tutorial/set-up-5]{meta='title="database/migrations/0001_01_01_000000_create_users_table.go"'}

### Creating the panel

:::rust
Register Halogen's commands inside `configure()`, and keep what the starter has there:
:::

:::go
In `bootstrap/app.go`, import `halogenhq.dev/halogen/console` and add Halogen's commands to `Packages`, as `console.New[models.User]()`. Then run the installer:

```sh
laravel halogen:install --renderer halogenhq.dev/halogen/react
go mod tidy
```

It writes your panel in the `admin` package. Import it, and list the panel after the commands. `Packages` then holds these two, beside what the starter has there:
:::

::include[../../rust/examples/shop/docs/getting-started/src/tutorial.rs#getting-started/tutorial/set-up-6]{meta='title="src/app.rs"'}

::include[../../go/examples/shop/docs/getting-started/tutorial/set-up/bootstrap/app.go#getting-started/tutorial/set-up-6]{meta='title="bootstrap/app.go"'}

:::rust
Then run the installer:

```sh
laravel halogen:install
```

It writes the panel, a dashboard, a policy and a test, and registers the panel. Remove the provider you added above, because the panel brings the same commands.
:::

Next, decide who may open the panel. Everyone in Shop's users table works for the store, so the rule lets every user in:

::include[../../rust/examples/shop/src/policies/admin.rs#getting-started/tutorial/set-up-8]{meta='title="src/policies/admin.rs"'}

::include[../../go/examples/shop/policies/policies.go#getting-started/tutorial/set-up-8]{meta='title="policies/policies.go"'}

:::warning
Shop keeps its customers in a table of their own. If your users table also holds customers, don't use this rule, because it would let them into the panel.
:::

### Creating the team

A seeder adds Olivia and Sam:

::include[../../rust/examples/shop/database/seeders/team.rs#getting-started/tutorial/set-up-9]{meta='title="database/seeders/team.rs"'}

::include[../../go/examples/shop/database/seeders/team.go#getting-started/tutorial/set-up-9]{meta='title="database/seeders/team.go"'}

:::rust
Declare `mod team;` and `pub use team::team;` in the seeders module, and call the seeder:
:::

:::go
Call it from the `database` seeder, in place of what the starter has there, and end the function with `return nil`:
:::

::include[../../rust/examples/shop/docs/getting-started/tests/samples/tutorial.rs#getting-started/tutorial/set-up-10]{meta='title="database/seeders/mod.rs"'}

::include[../../go/examples/shop/database/seeders/seeders.go#getting-started/tutorial/set-up-10]{meta='title="database/seeders/seeders.go"'}

Next, create the tables and fill them. You will do this a few times in this tutorial.

:::warning
`migrate:fresh` drops every table first. Make sure that `DATABASE_URL`, in `.env` and in your shell, points to a database that holds nothing you need.
:::

```sh
laravel migrate:fresh --seed
```

Both accounts have the password `password`, so never seed them in production.

### Adding the store's brand

Copy `logo.svg`, `logo-dark.svg` and `favicon.svg` from :rust[[Shop's public files](https://github.com/halogenhq/halogen/tree/main/rust/examples/shop/public)]:go[[Shop's public files](https://github.com/halogenhq/halogen/tree/main/go/examples/shop/public)] into `public/`.

The panel needs a home page. Create a dashboard with an empty slug, which puts it at `/admin` itself. It has no widgets until the third chapter:

::include[../../rust/examples/shop/docs/getting-started/src/tutorial.rs#getting-started/tutorial/set-up-12]{meta='title="src/admin/dashboard.rs"'}

::include[../../go/examples/shop/docs/getting-started/tutorial/set-up/admin/dashboard.go#getting-started/tutorial/set-up-12]{meta='title="admin/dashboard.go"'}

:::rust
Then replace the panel with this one. Keep the `pub mod dashboard;` and `pub mod resources;` lines at the top of the file:
:::

:::go
Then replace the generated panel with this one:
:::

::include[../../rust/examples/shop/docs/getting-started/src/tutorial.rs#getting-started/tutorial/set-up-13]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/getting-started/tutorial/set-up/admin/panel.go#getting-started/tutorial/set-up-13]{meta='title="admin/panel.go"'}

Start the application:

```sh
laravel dev
```

Open `/admin` and sign in as Olivia, with `admin@example.com` and `password`. You see Shop's logo and an empty dashboard.

## Products and categories [#products]

Each product belongs to a category, and a category may sit under another one.

### Creating the tables

:::rust
Create three migrations. The timestamp in each filename keeps them in order, so the categories exist before the products that refer to them:

```sh
laravel make:migration create_unaccent_extension
laravel make:migration create_categories_table
laravel make:migration create_products_table
```
:::

:::go
Create three migrations. The timestamp in each filename keeps them in order, so the categories exist before the products that refer to them. Each command also lists its migration in `migrations.go`. Keep the imports it writes, and add `go.laravel.com/db` to the first one:

```sh
laravel make:migration create_unaccent_extension
laravel make:migration create_categories_table
laravel make:migration create_products_table
```
:::

The first one lets a [search](../tables/searching.md) for "cafe" find "Café" on PostgreSQL. Your database user needs permission to install the extension:

::include[../../rust/examples/shop/docs/getting-started/src/tutorial.rs#getting-started/tutorial/products-4]{meta='title="database/migrations/0001_01_01_000002_create_unaccent_extension.rs"'}

::include[../../go/examples/shop/database/migrations/migrations.go#getting-started/tutorial/products-4]{meta='title="database/migrations/create_unaccent_extension.go"'}

A category has a parent, which may be empty:

::include[../../rust/examples/shop/database/migrations/0001_01_01_000004_create_categories_table.rs#getting-started/tutorial/products-2]{meta='title="database/migrations/0001_01_01_000004_create_categories_table.rs"'}

::include[../../go/examples/shop/database/migrations/migrations.go#getting-started/tutorial/products-2]{meta='title="database/migrations/create_categories_table.go"'}

A product has a price, a stock count and a status:

::include[../../rust/examples/shop/database/migrations/0001_01_01_000005_create_products_table.rs#getting-started/tutorial/products-3]{meta='title="database/migrations/0001_01_01_000005_create_products_table.rs"'}

::include[../../go/examples/shop/database/migrations/migrations.go#getting-started/tutorial/products-3]{meta='title="database/migrations/create_products_table.go"'}

### Writing the models

The product's status is an enum with a label, a color and an icon for each case. The form uses all three, and the list uses the label and the color:

::include[../../rust/examples/shop/docs/getting-started/src/tutorial.rs#getting-started/tutorial/products-5]{meta='title="src/models/product.rs"'}

::include[../../go/examples/shop/docs/getting-started/tutorial/products/models/catalog.go#getting-started/tutorial/products-5]{meta='title="models/catalog.go"'}

The product uses its slug in addresses, as in `/admin/products/aria-headphones/edit`. The category goes :rust[in a file of its own]:go[in the same file]:

::include[../../rust/examples/shop/docs/getting-started/src/tutorial.rs#getting-started/tutorial/products-6]{meta='title="src/models/category.rs"'}

::include[../../go/examples/shop/docs/getting-started/tutorial/products/models/catalog.go#getting-started/tutorial/products-6]{meta='title="models/catalog.go"'}

:::rust
Each file also holds a policy and a factory. The policies allow everything until the end of this chapter, where you change them.

Declare `mod product;` and `mod category;` in `src/models/mod.rs`. Export both models with their policies and factories, and `ProductStatus`.
:::

:::go
Add factories for both, which the tests will use:
:::

::include[../../go/examples/shop/database/factories/product.go#getting-started/tutorial/products-5]{meta='title="database/factories/product.go"'}

:::go
Each model also needs abilities that say what a user may do. They allow everything until the end of this chapter, where you change them. These are the product's:
:::

::include[../../go/examples/shop/docs/getting-started/tutorial/products/policies/catalog.go#getting-started/tutorial/products-5]{meta='title="policies/policies.go"'}

:::go
And these are the category's:
:::

::include[../../go/examples/shop/docs/getting-started/tutorial/products/policies/catalog.go#getting-started/tutorial/products-6]{meta='title="policies/policies.go"'}

### Filling the catalog

:::rust
Copy [catalog.rs](https://github.com/halogenhq/halogen/blob/main/rust/examples/shop/database/seeders/catalog.rs) to `database/seeders/`. It holds eight categories and eighteen products. Add `mod catalog;` and `pub use catalog::catalog;` to the seeders module, and call it after the team:
:::

:::go
Copy [catalog.go](https://github.com/halogenhq/halogen/blob/main/go/examples/shop/database/seeders/catalog.go) to `database/seeders/`. It holds eight categories and eighteen products. Call it after the team:
:::

::include[../../rust/examples/shop/docs/getting-started/tests/samples/tutorial.rs#getting-started/tutorial/products-7]{meta='title="database/seeders/mod.rs"'}

::include[../../go/examples/shop/database/seeders/seeders.go#getting-started/tutorial/products-7]{meta='title="database/seeders/seeders.go"'}

Then create everything again. This deletes what you added by hand:

```sh
laravel migrate:fresh --seed
```

### Creating the product resource

This is the largest file of the chapter, and most of it is the form. A wide column holds the details, the price and the photos. A narrow one keeps the status and the category in view. On a small screen, as below, the two are stacked:

::include[../../rust/examples/shop/docs/getting-started/src/tutorial.rs#getting-started/tutorial/products-9]{meta='title="src/admin/resources/products.rs" preview="A product form with sections for the details, the price, the photos, the status and the category."'}

::include[../../go/examples/shop/docs/getting-started/tutorial/admin/products.go#getting-started/tutorial/products-9]{meta='title="admin/products.go"'}

:::go
The form reads the label, the color and the icon of each status through these helpers. The table reads the label and the color:
:::

::include[../../go/examples/shop/docs/getting-started/tutorial/admin/statuses.go#getting-started/tutorial/products-9]{meta='title="admin/statuses.go"'}

A few parts are worth a closer look:

- :rust[`derive_from`]:go[`DeriveFrom`] writes the slug while Olivia types the name, until she changes the slug herself.
- The [file upload](../forms/file-upload.md) takes up to eight photos, which she may drag into order. They are stored on the `public` disk.
- The [tree select](../forms/relationship-select.md#tree-selects) shows the categories under their parents.
- A product starts as a draft, until Olivia changes its status.
- The two [filters](../tables/filters.md) narrow the list to a status or a category.

### Creating the category resource

A category has three fields, so it doesn't need pages of its own. Use :rust[`simple`]:go[`Simple`] to open the create and edit forms in a [modal](../resources/listing-records.md#simple-resources) over the list:

::include[../../rust/examples/shop/docs/getting-started/src/tutorial.rs#getting-started/tutorial/products-10]{meta='title="src/admin/resources/categories.rs" preview="A category list with parents and product counts, and the open row menu for Headphones."'}

::include[../../go/examples/shop/docs/getting-started/tutorial/admin/categories.go#getting-started/tutorial/products-10]{meta='title="admin/categories.go"'}

A category can't be its own parent. The :rust[`ignore_record`]:go[`IgnoreRecord`] method leaves it out of the list of parents, along with everything under it.

### Adding both to the panel

:::rust
Declare `mod products;` and `mod categories;` in `src/admin/resources/mod.rs`, and export both resources. Then register them in the panel, under a group in the sidebar:
:::

:::go
Register both resources in `Panel`, before it returns, under a group in the sidebar. Import `halogenhq.dev/halogen/navigation` and `halogenhq.dev/halogen/schema` for the group and its icon:
:::

::include[../../rust/examples/shop/docs/getting-started/src/tutorial.rs#getting-started/tutorial/products-11]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/getting-started/tutorial/admin/panel.go#getting-started/tutorial/products-11]{meta='title="admin/panel.go"'}

Try it out:

1. Open **Products** and search for "Aria".
2. Edit the product, change its price and save.
3. Filter the list by status, and sort it by price.
4. Open **Categories**, edit **Audio** and look at **Parent**. Audio isn't offered, and neither is Headphones, which sits under it.

## Giving each role its permissions [#roles]

At the moment Sam can change a price. Only Olivia should do that, so the rest of the team gets to read the catalog and nothing more. :::rust
In the category's file, replace only `CategoryPolicy`, and add `Access` to the import from `laravel::auth`:
:::

:::go
Start with the category's abilities:
:::

::include[../../rust/examples/shop/docs/getting-started/src/tutorial.rs#getting-started/tutorial/roles-1]{meta='title="src/models/category.rs"'}

::include[../../go/examples/shop/policies/policies.go#getting-started/tutorial/roles-1]{meta='title="policies/policies.go"'}

:::rust
Export `keeps_catalog` from `src/models/mod.rs`, and import it in the product's file from `crate::models`. Then replace `ProductPolicy` there in the same way:
:::

:::go
The product's abilities use the same `keepsCatalog` rule:
:::

::include[../../rust/examples/shop/docs/getting-started/src/tutorial.rs#getting-started/tutorial/roles-2]{meta='title="src/models/product.rs"'}

::include[../../go/examples/shop/policies/policies.go#getting-started/tutorial/roles-2]{meta='title="policies/policies.go"'}

Sign in as Sam, with `staff@example.com` and `password`. He can search and read both lists, and the buttons to create, edit and delete are gone.

Then let him open `/admin/products/create` directly. The answer is `403`, because the [policy](../users/policies.md) checks every request and not only the buttons.

## Next steps

The store has something to sell. Next, give it [customers and orders](customers-and-orders.md).
