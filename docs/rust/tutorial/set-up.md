---
title: Set up the shop
description: Create the application, define team roles, install the panel and sign in with two development accounts.
type: tutorial
related:
  - getting-started/installation
  - users-and-access/panel-access
  - panels/branding
  - tutorial/products
prerequisites:
  - tutorial
---

Give Shop a panel at `/admin`. Olivia and Sam will sign in to the same empty dashboard. The [dashboard chapter](dashboard.md) adds the figures in this screenshot.

![Shop's dashboard with its logo and sales summaries.](../../../art/dashboard-light.webp)

## Before you start

Follow [Build the Shop](index.md) to prepare your tools and a disposable database. Start outside the application directory.

## The application connects to its database

Choose Rust when the installer asks for a language.

```shell
laravel new shop
cd shop
```

Point `.env` at the database you set aside for Shop. These settings use PostgreSQL. For another engine, match the connection and driver feature in [Databases](../reference/databases.md).

```ini {title=".env"}
APP_NAME=Shop
DB_CONNECTION=postgres
DATABASE_URL=postgres://postgres@127.0.0.1/shop
```

Install Halogen and its renderer together.

```shell
cargo add halogen halogen-react
```

Check that both dependencies appear in `Cargo.toml`. Wait to run the migrations until you've added the team role.

## Every user has a role

Define `Role` alongside `User`. The panel uses the model for sign-in. Your policies will call `User::is_admin` to decide who can change the catalog.

::include[../../../rust/examples/shop/docs/tutorial/src/set_up.rs#tutorial/set-up/4]{meta='title="src/models/user.rs"'}

Export `Role`, `User` and `UserFactory` from `src/models/mod.rs`. The factory creates an admin by default. Call `staff()` on it to exercise the other side of a policy.

Use this migration for the users and sessions tables. The required `role` string stores `admin` or `staff`.

::include[../../../rust/examples/shop/database/migrations/0001_01_01_000000_create_users_table.rs#tutorial/set-up/5]{meta='title="database/migrations/0001_01_01_000000_create_users_table.rs"'}

Keep the starter's other migrations. Run `cargo check` to catch missing imports before installing the panel.

## The installer registers a team panel

In `configure()`, add the command provider to the application's provider list. Keep the starter's configuration where the comment indicates.

::include[../../../rust/examples/shop/docs/tutorial/src/set_up.rs#tutorial/set-up/6]{meta='title="src/app.rs"'}

```shell
laravel halogen:install
```

Follow the installer's report for any module declarations it leaves to you. Look for `tests/panel_boots.rs` and `providers.add(admin::panel());`. Once the panel is registered, remove the temporary provider. The panel supplies its own commands.

Set the [panel access rule](../users-and-access/panel-access.md) in `AdminPolicy`. Export it from `src/policies/mod.rs`.

::include[../../../rust/examples/shop/src/policies/admin.rs#tutorial/set-up/8]{meta='title="src/policies/admin.rs"'}

:::warning
`view_panel` admits every authenticated user. Shop stores only team members in `users`. If customers can sign in through that table, restrict access to the team before you expose the panel.
:::

## The database has two team accounts

Seed the accounts with their roles so each insert supplies the required column. The `team` seeder gives Olivia Martin and Sam Rivera the same development password.

::include[../../../rust/examples/shop/database/seeders/team.rs#tutorial/set-up/9]{meta='title="database/seeders/team.rs"'}

Declare `mod team;` and `pub use team::team;` in the seeders module. Call `team` from the default seeder.

::include[../../../rust/examples/shop/docs/tutorial/tests/samples/set_up.rs#tutorial/set-up/10]{meta='title="database/seeders/mod.rs"'}

:::warning
The following command drops every table on the configured connection. Check that it points to Shop's disposable database. Keep these accounts out of production.
:::

```shell
laravel migrate:fresh --seed
```

You can use `admin@example.com` for Olivia and `staff@example.com` for Sam. The password for each is `password`.

## The team sees the store's brand

Copy `logo.svg`, `logo-dark.svg` and `favicon.svg` from [Shop's public files](https://github.com/halogenhq/halogen/tree/main/rust/examples/shop/public) into `public/`. Give `ShopDashboard` an empty slug so it opens at the panel root. Its `widgets` method returns the empty collection it receives.

::include[../../../rust/examples/shop/docs/tutorial/src/set_up.rs#tutorial/set-up/12]{meta='title="src/admin/dashboard.rs"'}

Keep `pub mod dashboard;` and `pub mod resources;` in `src/admin/mod.rs`. Leave the resources module empty. Connect the access rule, logos and dashboard in `panel()`.

::include[../../../rust/examples/shop/docs/tutorial/src/set_up.rs#tutorial/set-up/13]{meta='title="src/admin/mod.rs"'}

```shell
laravel dev
```

Visit `/admin` at the address the server prints. Sign in as Olivia, switch colour modes and check the logo. Sign out and repeat as Sam. Both accounts reach the same dashboard.

## What you built

- A Laravel for Rust application connected to Shop's database.
- A team model with admin and staff factory states.
- Two development accounts that pass the panel access check.
- A branded dashboard at `/admin`.

## Next

[Manage products and categories](products.md)
