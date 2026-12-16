---
title: Set up the shop
description: Create a Laravel for Go application, register the store panel and sign in as each member of the team.
type: tutorial
related:
  - getting-started/installation
  - users-and-access/panel-access
  - tutorial/products
prerequisites:
  - tutorial
---

Give Olivia and Sam a place to sign in at `/admin`. You'll see the store logo on an empty dashboard. The [dashboard chapter](dashboard.md) adds the sales figures in this screenshot.

![Shop's dashboard with its logo above the navigation and sales figures beside it.](../../../art/dashboard-light.webp)

## Before you start

Start with the tools in [Build the Shop](index.md) and an empty PostgreSQL database named `shop`. Use a directory where you can create an application.

## The application connects to its database

Create the application and install Halogen, including its renderer.

```shell
laravel new shop --go
cd shop
go get halogenhq.dev/halogen
```

Keep the application key the installer generated. Set the store name and your database connection in the application's environment.

```ini {title=".env"}
APP_NAME=Shop
DATABASE_URL=postgres://localhost/shop
```

Check that `bootstrap/app.go` lists the [driver for your connection](../reference/databases.md). Leave the users table migration unapplied until you've added the role.

## Every user has a role

In `models/user.go`, keep the starter's authentication methods. Declare the roles above `User` and add a field named `Role` of type `Role` with the tag `json:"role"` inside the struct.

::include[../../../go/examples/shop/models/user.go#tutorial/set-up/4]{meta='title="models/user.go"'}

Replace the starter's user factory and keep its other states, including `Unverified`. The default creates an admin. Tests can select the staff state.

::include[../../../go/examples/shop/database/factories/user.go#tutorial/set-up/4]{meta='title="database/factories/user.go"'}

Replace the users migration function. Keep its `context` and `go.laravel.com/schema` imports and the separate sessions, cache and jobs migrations.

::include[../../../go/examples/shop/database/migrations/migrations.go#tutorial/set-up/5]{meta='title="database/migrations/0001_01_01_000000_create_users_table.go"'}

## The installer registers a team panel

In `bootstrap/app.go`, import `halogenhq.dev/halogen/console`. In `Options`, assign the existing options literal to `options` and finish with `return options`. Before that return, append `console.Commands[models.User]()...` to `options.Commands` with Go's `append`. Keep the starter's commands.

```shell
laravel halogen:install --renderer halogenhq.dev/halogen/react
```

The [installer](../getting-started/installation.md) writes `admin/panel.go` and `admin/panel_test.go`. Import your application's `admin` package and `halogenhq.dev/halogen/react`. Replace the temporary command registration with these lines so the doctor checks the same panel that serves requests.

::include[../../../go/examples/shop/docs/tutorial/set-up/bootstrap/app.go#tutorial/set-up/6]{meta='title="bootstrap/app.go"'}

Add the modules that the panel's test imports.

```shell
go mod tidy
```

Create a `policies` package. Shop keeps team members in `users` and buyers in a separate table. Both team roles pass the [panel access check](../users-and-access/panel-access.md).

::include[../../../go/examples/shop/policies/policies.go#tutorial/set-up/8]{meta='title="policies/policies.go"'}

:::warning
This rule admits every signed-in user. If buyers can sign in as users too, restrict entry to the team before you expose the panel.
:::

## The database has two team accounts

Add a file in package `seeders`. The seeder hashes the development password and assigns each user a role.

::include[../../../go/examples/shop/database/seeders/team.go#tutorial/set-up/9]{meta='title="database/seeders/team.go"'}

Keep `All` in the starter's `database/seeders/seeders.go`. Replace the body of `database` with this call followed by `return nil`. Remove the unused factory and model imports.

::include[../../../go/examples/shop/database/seeders/seeders.go#tutorial/set-up/10]{meta='title="database/seeders/seeders.go"'}

:::warning
The following command drops all tables on the configured connection. Check that it points to your disposable Shop database.
:::

```shell
laravel migrate:fresh --seed
```

Olivia uses `admin@example.com` and Sam uses `staff@example.com`. Both use `password` for local development.

## The team sees the store's brand

Copy `logo.svg`, `logo-dark.svg` and `favicon.svg` from [Shop's public directory](https://github.com/halogenhq/halogen/tree/main/go/examples/shop/public) to `public/`. In package `admin`, give the dashboard the empty slug so it opens at the panel root.

::include[../../../go/examples/shop/docs/tutorial/set-up/admin/dashboard.go#tutorial/set-up/12]{meta='title="admin/dashboard.go"'}

Replace the generated panel file's imports and functions. The panel uses the team policy and switches logos with the colour scheme.

::include[../../../go/examples/shop/docs/tutorial/set-up/admin/panel.go#tutorial/set-up/13]{meta='title="admin/panel.go"'}

```shell
go test ./admin
laravel dev
```

Open `/admin` at the printed address. Sign in as Olivia, sign out and repeat as Sam. Both reach the same dashboard.

## What you built

- A users table with a required role and factories for each role.
- Two development accounts with hashed passwords.
- A branded dashboard and a panel boot test.

## Next

[Manage products and categories](products.md)
