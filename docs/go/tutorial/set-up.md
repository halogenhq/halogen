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

Set up `/admin` so Olivia and Sam can sign in. Their empty dashboard will show the store's logo. The [dashboard chapter](dashboard.md) adds the sales figures shown below.

![Shop's dashboard with its logo above the navigation and sales figures beside it.](../../../art/dashboard-light.webp)

## Before you start

Follow [Build the Shop](index.md) to prepare your tools. Create an empty PostgreSQL database called `shop` and choose a directory for the application.

## The application connects to its database

Use Laravel for Go 0.4 and install the module that includes Halogen and its renderer.

```shell
laravel new shop --go
cd shop
go get halogenhq.dev/halogen@v0.5.0
```

Leave the generated application key in place. Set the store's name and PostgreSQL URL.

```ini {title=".env"}
APP_NAME=Shop
DATABASE_URL=postgres://localhost/shop
```

Confirm that `bootstrap/app.go` lists the [PostgreSQL driver](../reference/databases.md). Wait to migrate the users table until it includes the role.

## Every user has a role

In `models/user.go`, define the roles above `User`. Give the struct a `Role` field of type `Role` tagged `json:"role"`. Preserve the skeleton's authentication methods.

::include[../../../go/examples/shop/models/user.go#tutorial/set-up/4]{meta='title="models/user.go"'}

Use this factory for the default admin and the staff state. Keep other states such as `Unverified`.

::include[../../../go/examples/shop/database/factories/user.go#tutorial/set-up/4]{meta='title="database/factories/user.go"'}

Replace the users migration function, retaining the `context` and `go.laravel.com/schema` imports. Leave the sessions, cache and jobs migrations separate.

::include[../../../go/examples/shop/database/migrations/migrations.go#tutorial/set-up/5]{meta='title="database/migrations/0001_01_01_000000_create_users_table.go"'}

## The installer registers a team panel

Import `halogenhq.dev/halogen/console` in `bootstrap/app.go`. In `Options`, assign the options literal to `options`. Append `console.New[models.User]()` to `options.Packages` with `append`, then `return options`.

Resolve the console dependencies and generate the panel.

```shell
go mod tidy
laravel halogen:install --renderer halogenhq.dev/halogen/react
```

The [installer](../getting-started/installation.md) creates `admin/panel.go` and `admin/panel_test.go`. Import your `admin` package and register the panel beside the command package.

::include[../../../go/examples/shop/docs/tutorial/set-up/bootstrap/app.go#tutorial/set-up/6]{meta='title="bootstrap/app.go"'}

Resolve the dependencies of the generated test.

```shell
go mod tidy
```

Create the `policies` package. Both team roles pass the [panel access check](../users-and-access/panel-access.md). Shop stores team members in `users` and buyers separately.

::include[../../../go/examples/shop/policies/policies.go#tutorial/set-up/8]{meta='title="policies/policies.go"'}

:::warning
This rule admits every signed-in user. If buyers can sign in as users too, restrict entry to the team before you expose the panel.
:::

## The database has two team accounts

In package `seeders`, add a file that assigns each role and hashes the local password.

::include[../../../go/examples/shop/database/seeders/team.go#tutorial/set-up/9]{meta='title="database/seeders/team.go"'}

In `database/seeders/seeders.go`, keep `All`. Replace the body of `database` with the following call and `return nil`. Drop the unused model and factory imports.

::include[../../../go/examples/shop/database/seeders/seeders.go#tutorial/set-up/10]{meta='title="database/seeders/seeders.go"'}

:::warning
The following command drops all tables on the configured connection. Check that it points to your disposable Shop database.
:::

```shell
laravel migrate:fresh --seed
```

Use `admin@example.com` for Olivia and `staff@example.com` for Sam. Both local accounts use `password`.

## The team sees the store's brand

Put `logo.svg`, `logo-dark.svg` and `favicon.svg` from [Shop's public directory](https://github.com/halogenhq/halogen/tree/main/go/examples/shop/public) in `public/`. In `admin`, set an empty dashboard slug to serve it at the panel root.

::include[../../../go/examples/shop/docs/tutorial/set-up/admin/dashboard.go#tutorial/set-up/12]{meta='title="admin/dashboard.go"'}

Replace the imports and functions in the generated panel file. Apply the team policy and choose the logo by color scheme.

::include[../../../go/examples/shop/docs/tutorial/set-up/admin/panel.go#tutorial/set-up/13]{meta='title="admin/panel.go"'}

```shell
go test ./admin
laravel dev
```

Visit `/admin` at the address the server prints. Sign in as Olivia, sign out and sign in as Sam. Check that both see the same dashboard.

## What you built

- A users table with a required role and factories for each role.
- Two development accounts with hashed passwords.
- A branded dashboard and a panel boot test.

## Next

[Manage products and categories](products.md)
