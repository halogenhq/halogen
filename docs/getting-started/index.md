---
title: Introduction
description: Choose a starting point, run the example store and find the Laravel guides behind a Halogen panel.
type: explanation
related:
  - getting-started/installation
  - getting-started/tutorial
  - getting-started/how-it-works
  - getting-started/coming-from-filament
  - getting-started/coding-agents
---

Halogen is an admin panel framework for Laravel Rust and Laravel Go. You describe your forms, tables and actions in Rust or Go, next to the models they belong to, and Halogen turns them into a fast single-page panel for your team. There is no frontend code to write until you want some.

Most panels start with a **resource**: one model, with a page to list its records and a page to create or edit them. This is what a customer list looks like:

::include[../../rust/examples/shop/docs/getting-started/src/index.rs#getting-started/index/1]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/getting-started/index/admin/customers.go#getting-started/index/1]{meta='title="admin/customers.go"'}

From those few lines your team gets a table they can search and sort, a form with validation, and pages that respect your policies. Because the columns come from your model, a typo or a wrong type is caught :rust[when you compile]:go[by the compiler or when the application boots], not by the person using the panel.

## Where to start

- **You have an application already.** [Install Halogen](installation.md), then [add your first resource](tutorial.md#quickstart).
- **You want to learn by building.** The [tutorial](tutorial.md) builds the admin of a small store called Shop, from an empty application to a deployed panel.
- **You know Filament.** Many names will be familiar. [Coming from Filament](coming-from-filament.md) shows what is the same and what isn't.
- **You work with a coding agent.** [Install the skill](coding-agents.md) so that it writes Halogen the way these docs do.

If you'd like to understand what happens behind a page before you build one, read [how a panel works](how-it-works.md).

## Try the example store

![Shop’s orders list with customer names and shipping actions.](../../art/orders-light.webp)

Shop is the application that the tutorial builds, and most examples in these docs come from it. You can run the finished version to see how a real panel feels.

Start by cloning the repository:

```sh
git clone https://github.com/halogenhq/halogen
```

:::rust
Shop needs an empty PostgreSQL database named `halogen_shop`. Copy the example environment file, check that its connection matches your database, then create the tables and start the server:

```sh
cd halogen/rust/examples/shop
cp .env.example .env
cargo run -- key:generate
cargo run -- migrate:fresh --seed --force
cargo run -- serve --port 8080
```
:::

:::go
Shop runs on SQLite, so there is no database to set up. Create the tables with some sample data, then start the server:

```sh
cd halogen/go/examples/shop
export DATABASE_URL=sqlite:storage/database.sqlite
go run . migrate:fresh --seed
go run . serve --port=8080
```
:::

:::warning
`migrate:fresh` drops every table in the database it connects to. Use a database that holds nothing you need.
:::

Now open `http://localhost:8080/admin`. You can log in as Olivia, an admin, with `admin@example.com`, or as Sam, a member of the staff, with `staff@example.com`. The password is `password` for both. Open a product as each of them: Olivia sees what it costs the shop and Sam doesn't, because the policy says so.

For a larger example, look at The Forge, the admin of a software magazine. Its :rust[[README](https://github.com/halogenhq/halogen/blob/main/rust/examples/demo/README.md#serving-the-app)]:go[[README](https://github.com/halogenhq/halogen/blob/main/go/examples/demo/README.md#serving-the-app)] explains how to run it.

## If you're new to Laravel

Halogen builds on Laravel's own models, migrations and policies, so it helps to know those three first. The Laravel documentation covers each one:

:::rust
- [Migrations](https://laravel.com/rust/docs/0.x/migrations) create your tables.
- [Models](https://laravel.com/rust/docs/0.x/models) give you typed columns to build forms and tables from.
- [Policies](https://laravel.com/rust/docs/0.x/authorization) decide who may see and change a record.
:::

:::go
- [Migrations](https://laravel.com/go/docs/0.x/migrations) create your tables.
- [Models](https://laravel.com/go/docs/0.x/models) give you the fields to build forms and tables from.
- [Policies](https://laravel.com/go/docs/0.x/authorization) decide who may see and change a record.
:::
