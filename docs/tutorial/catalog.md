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

You need the [tools that Halogen requires](../getting-started/installation.md#requirements), the Laravel CLI:rust[, Node for the starter's frontend]:go[, Node for the starter's frontend] and an empty PostgreSQL database named `shop`.

:::rust
Create the application and add Halogen. When the command asks for a language, choose Rust:

```sh
laravel new shop
cd shop
cargo add halogen halogen-{renderer}
```

Enable the `database-postgres` feature of `laravel-rust` in `Cargo.toml`. Then set the name and the connection in `.env`:

```ini
APP_NAME=Shop
DB_CONNECTION=postgres
DATABASE_URL=postgres://postgres@127.0.0.1/shop
```
:::

:::go
Create the application and add Halogen:

```sh
laravel new shop --go
cd shop
go get halogenhq.dev/halogen/console
```

Check that `bootstrap/app.go` lists `postgres.Driver` in `Drivers`. Then set the name and the connection in `.env`, and keep the application key that is already there:

```ini
APP_NAME=Shop
DATABASE_URL=postgres://localhost/shop
```

The samples import packages from a module called `shop`. If yours has another name, change the imports to match.
:::

:::php
Create the application with [Pest](https://pestphp.com), which the last chapter uses for its tests. Then add Halogen:

```sh
laravel new shop --php --no-authentication --database pgsql --pest --no-node
cd shop
composer require halogen/halogen:dev-main
```

Then set the name and the connection in `.env`, and keep the application key that is already there:

```ini
APP_NAME=Shop
DB_CONNECTION=pgsql
DB_HOST=127.0.0.1
DB_PORT=5432
DB_DATABASE=shop
DB_USERNAME=postgres
DB_PASSWORD=
```

In this tutorial you create most files with a command, and then replace what they hold. The samples leave out the `<?php` and `namespace` lines, so keep those that the command wrote.
:::

### Adding a role to the user

:::rust
Olivia and Sam may do different things, so each user needs a role. Replace the user model, and export `Role`, `User` and `UserFactory` from `src/models/mod.rs`:
:::

:::go
Olivia and Sam may do different things, so each user needs a role. Declare the roles above `User`, and add a `Role` field of type `Role` with the tag `json:"role"` to it:
:::

:::php
Olivia and Sam may do different things, so each user needs a role. Create an enum for it:

```sh
php artisan make:enum Enums/Role --string
```
:::

::include[../../php/examples/shop/app/Enums/Role.php#getting-started/tutorial/set-up-4]{meta='title="app/Enums/Role.php"'}

:::php
Then replace the user model:
:::

::include[../../php/examples/shop/docs/app/Tutorial/SetUp/User.php#getting-started/tutorial/set-up-4]{meta='title="app/Models/User.php"'}

::include[../../rust/examples/shop/docs/getting-started/src/tutorial.rs#getting-started/tutorial/set-up-4]{meta='title="src/models/user.rs"'}

::include[../../go/examples/shop/models/user.go#getting-started/tutorial/set-up-4]{meta='title="models/user.go"'}

:::go
Replace the user factory too, and keep its `Unverified` state:
:::

:::php
Replace the user factory too. It makes an admin, unless a test asks for a member of the staff:
:::

::include[../../go/examples/shop/database/factories/user.go#getting-started/tutorial/set-up-4]{meta='title="database/factories/user.go"'}

::include[../../php/examples/shop/docs/database/factories/UserFactory.php#getting-started/tutorial/set-up-4]{meta='title="database/factories/UserFactory.php"'}

The table needs the column as well. :rust[Replace the migration that creates the users, and keep the others as they are:]:go[Replace the migration that creates the users, and keep the others as they are:]:php[Replace the call that creates the `users` table, and keep the other tables in the file:]

::include[../../rust/examples/shop/database/migrations/0001_01_01_000000_create_users_table.rs#getting-started/tutorial/set-up-5]{meta='title="database/migrations/0001_01_01_000000_create_users_table.rs"'}

::include[../../go/examples/shop/database/migrations/migrations.go#getting-started/tutorial/set-up-5]{meta='title="database/migrations/0001_01_01_000000_create_users_table.go"'}

::include[../../php/examples/shop/docs/database/tutorial/create_users_table.php#getting-started/tutorial/set-up-5]{meta='title="database/migrations/0001_01_01_000000_create_users_table.php"'}

### Creating the panel

:::rust
Register Halogen's commands inside `configure()`, and keep what the starter has there:
:::

:::go
In `bootstrap/app.go`, import `halogenhq.dev/halogen/console` and add Halogen's commands to `Packages`, as `console.New[models.User]()`. Then run the installer:

```sh
laravel halogen:install --renderer halogenhq.dev/halogen/{renderer}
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

:::php
Run the installer:

```sh
php artisan halogen:install --renderer='Halogen\{Renderer}\{Renderer}'
```

It writes the panel in `app/Providers/AdminPanelProvider.php` and a test, and registers the provider in `bootstrap/providers.php`.
:::

Next, decide who may open the panel. Everyone in Shop's users table works for the store, so the rule lets every user in:

::include[../../rust/examples/shop/src/policies/admin.rs#getting-started/tutorial/set-up-8]{meta='title="src/policies/admin.rs"'}

::include[../../go/examples/shop/policies/policies.go#getting-started/tutorial/set-up-8]{meta='title="policies/policies.go"'}

::include[../../php/examples/shop/docs/app/Tutorial/SetUp/AppServiceProvider.php#getting-started/tutorial/set-up-8]{meta='title="app/Providers/AppServiceProvider.php"'}

:::warning
Shop keeps its customers in a table of their own. If your users table also holds customers, don't use this rule, because it would let them into the panel.
:::

### Creating the team

:rust[A seeder adds Olivia and Sam:]:go[A seeder adds Olivia and Sam:]:php[A seeder adds Olivia and Sam. Create it with `php artisan make:seeder TeamSeeder`:]

::include[../../rust/examples/shop/database/seeders/team.rs#getting-started/tutorial/set-up-9]{meta='title="database/seeders/team.rs"'}

::include[../../go/examples/shop/database/seeders/team.go#getting-started/tutorial/set-up-9]{meta='title="database/seeders/team.go"'}

::include[../../php/examples/shop/database/seeders/TeamSeeder.php#getting-started/tutorial/set-up-9]{meta='title="database/seeders/TeamSeeder.php"'}

:::rust
Declare `mod team;` and `pub use team::team;` in the seeders module, and call the seeder:
:::

:::go
Call it from the `database` seeder, in place of what the starter has there, and end the function with `return nil`:
:::

:::php
Call it from the `run` method of `DatabaseSeeder`, in place of what is there:
:::

::include[../../rust/examples/shop/docs/getting-started/tests/samples/tutorial.rs#getting-started/tutorial/set-up-10]{meta='title="database/seeders/mod.rs"'}

::include[../../go/examples/shop/database/seeders/seeders.go#getting-started/tutorial/set-up-10]{meta='title="database/seeders/seeders.go"'}

::include[../../php/examples/shop/docs/app/Tutorial/SetUp/DatabaseSeeder.php#getting-started/tutorial/set-up-10]{meta='title="database/seeders/DatabaseSeeder.php"'}

Next, create the tables and fill them. You will do this a few times in this tutorial.

:::warning
`migrate:fresh` drops every table first. Make sure that :rust[`DATABASE_URL`, in `.env` and in your shell, points]:go[`DATABASE_URL`, in `.env` and in your shell, points]:php[the `DB_` variables in `.env` point] to a database that holds nothing you need.
:::

:::rust
```sh
laravel migrate:fresh --seed
```
:::

:::go
```sh
laravel migrate:fresh --seed
```
:::

:::php
```sh
php artisan migrate:fresh --seed
```
:::

Both accounts have the password `password`, so never seed them in production.

### Adding the store's brand

Copy `logo.svg`, `logo-dark.svg` and `favicon.svg` from :rust[[Shop's public files](https://github.com/halogenhq/halogen/tree/main/rust/examples/shop/public)]:go[[Shop's public files](https://github.com/halogenhq/halogen/tree/main/go/examples/shop/public)]:php[[Shop's public files](https://github.com/halogenhq/halogen/tree/main/php/examples/shop/public)] into `public/`.

The panel needs a home page. Create a dashboard with an empty slug, which puts it at `/admin` itself. It has no widgets until the third chapter:

:::php
```sh
php artisan make:halogen-dashboard Shop --home
```
:::

::include[../../rust/examples/shop/docs/getting-started/src/tutorial.rs#getting-started/tutorial/set-up-12]{meta='title="src/admin/dashboard.rs"'}

::include[../../go/examples/shop/docs/getting-started/tutorial/set-up/admin/dashboard.go#getting-started/tutorial/set-up-12]{meta='title="admin/dashboard.go"'}

::include[../../php/examples/shop/docs/app/Tutorial/SetUp/ShopDashboard.php#getting-started/tutorial/set-up-12]{meta='title="app/Admin/Dashboards/ShopDashboard.php"'}

:::rust
Then replace the panel with this one. Keep the `pub mod dashboard;` and `pub mod resources;` lines at the top of the file:
:::

:::go
Then replace the generated panel with this one:
:::

:::php
Then replace the provider that the installer wrote with this one. It asks the rule that you wrote in `AppServiceProvider`:
:::

::include[../../rust/examples/shop/docs/getting-started/src/tutorial.rs#getting-started/tutorial/set-up-13]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/getting-started/tutorial/set-up/admin/panel.go#getting-started/tutorial/set-up-13]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Tutorial/SetUp/AdminPanelProvider.php#getting-started/tutorial/set-up-13]{meta='title="app/Providers/AdminPanelProvider.php"'}

Start the application:

:::rust
```sh
laravel dev
```
:::

:::go
```sh
laravel dev
```
:::

:::php
```sh
php artisan serve
```
:::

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

:::php
Create a migration for a database extension. Then create both models, each with a migration, a factory and a policy. The timestamp in each filename keeps the migrations in order, so the categories exist before the products that refer to them:

```sh
php artisan make:migration create_unaccent_extension
php artisan make:model Category --migration --factory --policy
php artisan make:model Product --migration --factory --policy
```
:::

The first one lets a [search](../tables/searching.md) for "cafe" find "Café" on PostgreSQL. Your database user needs permission to install the extension:

::include[../../rust/examples/shop/docs/getting-started/src/tutorial.rs#getting-started/tutorial/products-4]{meta='title="database/migrations/0001_01_01_000002_create_unaccent_extension.rs"'}

::include[../../go/examples/shop/database/migrations/migrations.go#getting-started/tutorial/products-4]{meta='title="database/migrations/create_unaccent_extension.go"'}

::include[../../php/examples/shop/docs/database/tutorial/create_unaccent_extension.php#getting-started/tutorial/products-4]{meta='title="database/migrations/create_unaccent_extension.php"'}

A category has a parent, which may be empty:

::include[../../rust/examples/shop/database/migrations/0001_01_01_000004_create_categories_table.rs#getting-started/tutorial/products-2]{meta='title="database/migrations/0001_01_01_000004_create_categories_table.rs"'}

::include[../../go/examples/shop/database/migrations/migrations.go#getting-started/tutorial/products-2]{meta='title="database/migrations/create_categories_table.go"'}

::include[../../php/examples/shop/docs/database/tutorial/create_categories_table.php#getting-started/tutorial/products-2]{meta='title="database/migrations/create_categories_table.php"'}

A product has a price, a stock count and a status:

::include[../../rust/examples/shop/database/migrations/0001_01_01_000005_create_products_table.rs#getting-started/tutorial/products-3]{meta='title="database/migrations/0001_01_01_000005_create_products_table.rs"'}

::include[../../go/examples/shop/database/migrations/migrations.go#getting-started/tutorial/products-3]{meta='title="database/migrations/create_products_table.go"'}

::include[../../php/examples/shop/docs/database/tutorial/create_products_table.php#getting-started/tutorial/products-3]{meta='title="database/migrations/create_products_table.php"'}

### Writing the models

The product's status is an enum with a label, a color and an icon for each case. The form uses all three, and the list uses the label and :rust[the color:]:go[the color:]:php[the color. Create it with `php artisan make:enum ProductStatus --string`:]

::include[../../rust/examples/shop/docs/getting-started/src/tutorial.rs#getting-started/tutorial/products-5]{meta='title="src/models/product.rs"'}

::include[../../go/examples/shop/docs/getting-started/tutorial/products/models/catalog.go#getting-started/tutorial/products-5]{meta='title="models/catalog.go"'}

::include[../../php/examples/shop/app/Enums/ProductStatus.php#getting-started/tutorial/products-5]{meta='title="app/Enums/ProductStatus.php"'}

:::php
The product casts its status to the enum:
:::

::include[../../php/examples/shop/docs/app/Tutorial/Catalog/Product.php#getting-started/tutorial/products-5]{meta='title="app/Models/Product.php"'}

The product uses its slug in addresses, as in `/admin/products/aria-headphones/edit`. :rust[The category goes in a file of its own:]:go[The category goes in the same file:]:php[This is the category:]

::include[../../rust/examples/shop/docs/getting-started/src/tutorial.rs#getting-started/tutorial/products-6]{meta='title="src/models/category.rs"'}

::include[../../go/examples/shop/docs/getting-started/tutorial/products/models/catalog.go#getting-started/tutorial/products-6]{meta='title="models/catalog.go"'}

::include[../../php/examples/shop/docs/app/Tutorial/Catalog/Category.php#getting-started/tutorial/products-6]{meta='title="app/Models/Category.php"'}

:::rust
Each file also holds a policy and a factory. The policies allow everything until the end of this chapter, where you change them.

Declare `mod product;` and `mod category;` in `src/models/mod.rs`. Export both models with their policies and factories, and `ProductStatus`.
:::

:::go
Add factories for both, which the tests will use:
:::

:::php
Fill in both factories, which the tests will use. This is the product's:
:::

::include[../../go/examples/shop/database/factories/product.go#getting-started/tutorial/products-5]{meta='title="database/factories/product.go"'}

::include[../../php/examples/shop/docs/app/Tutorial/Catalog/ProductFactory.php#getting-started/tutorial/products-5]{meta='title="database/factories/ProductFactory.php"'}

:::php
And this is the category's:
:::

::include[../../php/examples/shop/docs/database/factories/CategoryFactory.php#getting-started/tutorial/products-6]{meta='title="database/factories/CategoryFactory.php"'}

:::php
The policies that the command wrote refuse everyone. In both, return `true` from `viewAny`, `view`, `create`, `update` and `delete`. You change them at the end of this chapter.
:::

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

:::php
Copy [CatalogSeeder.php](https://github.com/halogenhq/halogen/blob/main/php/examples/shop/database/seeders/CatalogSeeder.php) to `database/seeders/`. It holds eight categories and eighteen products. Call it after the team:
:::

::include[../../rust/examples/shop/docs/getting-started/tests/samples/tutorial.rs#getting-started/tutorial/products-7]{meta='title="database/seeders/mod.rs"'}

::include[../../go/examples/shop/database/seeders/seeders.go#getting-started/tutorial/products-7]{meta='title="database/seeders/seeders.go"'}

::include[../../php/examples/shop/docs/app/Tutorial/Catalog/DatabaseSeeder.php#getting-started/tutorial/products-7]{meta='title="database/seeders/DatabaseSeeder.php"'}

Then create everything again. This deletes what you added by hand:

:::rust
```sh
laravel migrate:fresh --seed
```
:::

:::go
```sh
laravel migrate:fresh --seed
```
:::

:::php
```sh
php artisan migrate:fresh --seed
```
:::

### Creating the product resource

This is the largest file of the chapter, and most of it is the form. A wide column holds the details, the price and the photos. A narrow one keeps the status and the category in view. On a small screen, as below, the two are stacked:

:::php
```sh
php artisan make:halogen-resource Product
```

The command writes a form and a table from the columns of the product. Replace the whole class with this one:
:::

::include[../../rust/examples/shop/docs/getting-started/src/tutorial.rs#getting-started/tutorial/products-9]{meta='title="src/admin/resources/products.rs" preview="A product form with sections for the details, the price, the photos, the status and the category."'}

::include[../../go/examples/shop/docs/getting-started/tutorial/admin/products.go#getting-started/tutorial/products-9]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/Tutorial/Catalog/ProductResource.php#getting-started/tutorial/products-9]{meta='title="app/Admin/ProductResource.php"'}

A few parts are worth a closer look:

- The status tells its own label, color and icon. :rust[`enum_options`, `colors` and `icons` read them.]:go[`EnumOptions`, `EnumColors` and `EnumIcons` read them.]:php[`ToggleButtons::enum` offers its cases, and `colors` and `icons` take what the enum's own methods return.]
- :rust[`derive_from`]:go[`DeriveFrom`]:php[`deriveFrom`] writes the slug while Olivia types the name, until she changes the slug herself.
- The [file upload](../forms/file-upload.md) takes up to eight photos, which she may drag into order. They are stored on the `public` disk.:php[ Run `php artisan storage:link` once, so that the browser can open them.]
- The [tree select](../forms/relationship-select.md#tree-selects) shows the categories under their parents.
- A product starts as a draft, until Olivia changes its status.
- The two [filters](../tables/filters.md) narrow the list to a status or a category.

### Creating the category resource

A category has three fields, so it doesn't need pages of its own. Use :rust[`simple`]:go[`Simple`]:php[`isSimple`] to open the create and edit forms in a [modal](../resources/listing-records.md#simple-resources) over the list:

:::php
```sh
php artisan make:halogen-resource Category
```
:::

::include[../../rust/examples/shop/docs/getting-started/src/tutorial.rs#getting-started/tutorial/products-10]{meta='title="src/admin/resources/categories.rs" preview="A category list with parents and product counts, and the open row menu for Headphones."'}

::include[../../go/examples/shop/docs/getting-started/tutorial/admin/categories.go#getting-started/tutorial/products-10]{meta='title="admin/categories.go"'}

::include[../../php/examples/shop/docs/app/Tutorial/Catalog/CategoryResource.php#getting-started/tutorial/products-10]{meta='title="app/Admin/CategoryResource.php"'}

A category can't be its own parent. The :rust[`ignore_record`]:go[`IgnoreRecord`]:php[`ignoreRecord`] method leaves it out of the list of parents, along with everything under it.

### Adding both to the panel

:::rust
Declare `mod products;` and `mod categories;` in `src/admin/resources/mod.rs`, and export both resources. Then register them in the panel, under a group in the sidebar:
:::

:::go
Register both resources in `Panel`, before it returns, under a group in the sidebar. Import `halogenhq.dev/halogen/navigation` and `halogenhq.dev/halogen/schema` for the group and its icon:
:::

:::php
Register both resources in the panel, under a group in the sidebar. Add these calls to the chain in `AdminPanelProvider`, and import `NavigationGroup` from `Halogen\Navigation`, `Icon` from `Halogen\Schema` and both resources:
:::

::include[../../rust/examples/shop/docs/getting-started/src/tutorial.rs#getting-started/tutorial/products-11]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/getting-started/tutorial/admin/panel.go#getting-started/tutorial/products-11]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Tutorial/Catalog/AdminPanelProvider.php#getting-started/tutorial/products-11]{meta='title="app/Providers/AdminPanelProvider.php"'}

Try it out:

1. Open **Products** and search for "Aria".
2. Edit the product, change its price and save.
3. Filter the list by status, and sort it by price.
4. Open **Categories**, edit **Audio** and look at **Parent**. Audio isn't offered, and neither is Headphones, which sits under it.

## Giving each role its permissions [#roles]

At the moment Sam can change a price. Only Olivia should do that, so the rest of the team gets to read the catalog and nothing more.

:::rust
In the category's file, replace only `CategoryPolicy`, and add `Access` to the import from `laravel::auth`:
:::

:::go
Start with the category's abilities:
:::

:::php
Start with the category's policy:
:::

::include[../../rust/examples/shop/docs/getting-started/src/tutorial.rs#getting-started/tutorial/roles-1]{meta='title="src/models/category.rs"'}

::include[../../go/examples/shop/policies/policies.go#getting-started/tutorial/roles-1]{meta='title="policies/policies.go"'}

::include[../../php/examples/shop/docs/app/Tutorial/Roles/CategoryPolicy.php#getting-started/tutorial/roles-1]{meta='title="app/Policies/CategoryPolicy.php"'}

:::rust
Export `keeps_catalog` from `src/models/mod.rs`, and import it in the product's file from `crate::models`. Then replace `ProductPolicy` there in the same way:
:::

:::go
The product's abilities use the same `keepsCatalog` rule:
:::

:::php
The product's policy says the same:
:::

::include[../../rust/examples/shop/docs/getting-started/src/tutorial.rs#getting-started/tutorial/roles-2]{meta='title="src/models/product.rs"'}

::include[../../go/examples/shop/policies/policies.go#getting-started/tutorial/roles-2]{meta='title="policies/policies.go"'}

::include[../../php/examples/shop/docs/app/Tutorial/Roles/ProductPolicy.php#getting-started/tutorial/roles-2]{meta='title="app/Policies/ProductPolicy.php"'}

Sign in as Sam, with `staff@example.com` and `password`. He can search and read both lists, and the buttons to create, edit and delete are gone.

Then let him open `/admin/products/create` directly. The answer is `403`, because the [policy](../users/policies.md) checks every request and not only the buttons.

## Next steps

The store has something to sell. Next, give it [customers and orders](customers-and-orders.md).
