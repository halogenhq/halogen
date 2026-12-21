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

Halogen builds admin panels for Laravel Rust and Laravel Go. [Install a panel](installation.md) in your application or [build Shop](tutorial.md) from scratch. For a shorter exercise, [add one resource](tutorial.md#quickstart) to an installed panel.

A [resource](../resources/index.md) connects a model and its policy to the pages your team uses. Shop's customer list lets staff search by name, distinguish namesakes by email and sort by order count.

::include[../../rust/examples/shop/docs/getting-started/src/index.rs#getting-started/index/1]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/getting-started/index/admin/customers.go#getting-started/index/1]{meta='title="admin/customers.go"'}

The [panel](../panels/index.md) serves the pages and their browser assets. [How a panel works](how-it-works.md) follows a request from the browser to the policy and database. If you know Filament, start with the [concepts and names](coming-from-filament.md). For an editor assistant, [install the coding skill](coding-agents.md).

## Example apps

![Shop’s orders list with customer names and shipping actions.](../../art/orders-light.webp)

[Shop](tutorial.md) takes you from a product catalog through [customer orders](tutorial-orders.md), [shipping and the dashboard](tutorial-actions.md) and [tests and deployment](tutorial-ship.md). The finished example also includes customer imports, product costs visible only to admins, second factors and a Stock alerts plugin.

:::warning
Use a disposable database for each example. The reset drops every table on the configured connection.
:::

```sh
git clone https://github.com/halogenhq/halogen
```

:::rust
Create an empty PostgreSQL database named `halogen_shop`. Check the connection in `.env` and any exported `DATABASE_URL` before migrating.

```sh
cd halogen/rust/examples/shop
cp .env.example .env
cargo run -- key:generate
cargo run -- migrate:fresh --seed --force
cargo run -- serve --port 8080
```
:::

:::go
```sh
cd halogen/go/examples/shop
export DATABASE_URL=sqlite:storage/database.sqlite
go run . migrate:fresh --seed
go run . serve --port=8080
```
:::

Open `http://localhost:8080/admin`. Use `admin@example.com` for Olivia or `staff@example.com` for Sam, both with `password`. Compare what each can change in **Products**, then open **Orders** as Sam and ship a pending order.

The Forge is a software magazine. Use its :rust[[setup instructions](https://github.com/halogenhq/halogen/blob/main/rust/examples/demo/README.md#serving-the-app)]:go[[setup instructions](https://github.com/halogenhq/halogen/blob/main/go/examples/demo/README.md#serving-the-app)] to try the publishing workflow. The [coverage map](https://github.com/halogenhq/halogen/blob/main/rust/examples/demo/README.md#coverage-map) links each feature to its declarations and tests.

## New to Laravel

:::rust
Start with [Laravel Rust installation](https://laravel.com/rust/docs/0.x/installation). [Migrations](https://laravel.com/rust/docs/0.x/migrations) define storage, [models](https://laravel.com/rust/docs/0.x/models) expose typed columns and [policies](https://laravel.com/rust/docs/0.x/authorization) decide who can act. Register the panel as a [provider](https://laravel.com/rust/docs/0.x/packages).
:::

:::go
Start with [Laravel Go installation](https://laravel.com/go/docs/0.x/installation). [Migrations](https://laravel.com/go/docs/0.x/migrations) define storage, [models](https://laravel.com/go/docs/0.x/models) expose fields and [policies](https://laravel.com/go/docs/0.x/authorization) decide who can act. Register the panel as a [package](https://laravel.com/go/docs/0.x/packages).
:::

[Inertia](how-it-works.md#request-lifecycle) carries page data to the renderer. Use [queue workers](../test-and-deploy/workers.md) for background jobs and [application tests](../test-and-deploy/set-up-tests.md) to check requests as different users.
