---
title: Install Halogen
description: Add Halogen and its renderer to a Laravel Go application, register the panel and sign in.
type: how-to
related:
  - getting-started/development
  - getting-started/quickstart
  - concepts/request-lifecycle
  - reference/commands
prerequisites:
  - getting-started/compatibility
---

Add a panel at `/admin` to your Laravel Go application, then create a user and sign in. Before you start, check the [supported toolchain](compatibility.md) and configure a database driver in `laravel.Options.Drivers`. Your `models.User` must implement `auth.Authenticatable`, as it does in the Laravel Go starter application.

## Add the dependencies and command provider

Install the module containing Halogen's panel, console commands and React renderer:

```shell
go get halogenhq.dev/halogen
```

Add `console.Commands[models.User]()` to your application's options in `bootstrap/app.go`. The user type tells `make:halogen-user` which model to create. Shop's options include the commands, its installed panel and the store behind the panel's notification bell:

::include[../../../go/examples/shop/bootstrap/app.go#getting-started/installation/2]{meta='title="bootstrap/app.go"'}

Keep your migrations, seeders, routes and middleware configuration. Leave the `Commands` entry in place after installation: it supplies `halogen:install`, `make:halogen-resource` and `make:halogen-user`. Panels don't register these commands themselves because an application can have several panels, and Laravel Go rejects duplicate command names.

The `console` import is `halogenhq.dev/halogen/console`. Give it an alias if your file also imports Laravel Go's `go.laravel.com/console`.

## Generate the panel

Run the installer from your application, naming the renderer's package:

```shell
laravel halogen:install --renderer halogenhq.dev/halogen/react
```

The installer writes `admin/panel.go`, using the module path from your `go.mod` for application imports. It preserves an existing file. Use `--dir` to choose another package directory, which also determines the panel's path.

In an interactive terminal, the installer then asks whether to star `halogenhq/halogen` on GitHub, when the GitHub CLI `gh` is signed in and you haven't starred the repository yet. Enter means Yes. A No is kept in `~/.halogen/declined-stars` and isn't asked again, and with `-n` or piped input nothing is asked.

Follow the printed registration instructions in `bootstrap/app.go`. List the renderer before the panel in `Packages`, as in `Packages: []laravel.Package{react.New(), admin.Panel()}`. Shop also lists `admin.Notifications`, the table its panel's bell reads, which [Keep database notifications](../notifications/database.md) sets up.

At startup, the panel checks its declaration and its resources. If it finds configuration problems, the application stops with an error listing the problems and their fixes.

## Define panel entry

The generated access ability admits signed-in users when `APP_ENV` is `local` or `testing`. It refuses everyone in other environments:

::include[../../../go/examples/shop/docs/getting-started/installation/admin/panel.go#getting-started/installation/4]{meta='title="admin/panel.go"'}

`config.From(ctx).App.Env` holds the environment, and Laravel Go tests run in `config.Testing`. Define your application's access rule before deploying to production. For users with Shop's `Role`, you can admit admins with this ability:

::include[../../../go/examples/shop/docs/getting-started/installation/policies/admin.go#getting-started/installation/5]{meta='title="policies/admin.go"'}

Pass the ability to `halogen.NewPanel` in place of `viewPanel()`: `halogen.NewPanel("admin", policies.ViewPanel())`. Panel access is checked at login and on every panel page. Resource policies decide what admitted users may read and change. Follow [Decide who may use a panel](../users-and-access/panel-access.md) to configure access for your accounts.

## Create a user and sign in

Run migrations before creating a user:

```shell
laravel migrate
laravel make:halogen-user --name "Olivia Martin" --email admin@example.com --verified
```

The command prompts for a password and any values omitted from its flags. It hides the password as you type. The `--verified` flag requires an `email_verified_at` column.

The command fills only the name, email, password and verification time. Other user fields keep their Go zero values. Use your own command or seeder for fields that need a different value, such as Shop's `role`. Shop seeds its team.

Start the application:

```shell
laravel dev
```

Open `/admin` at the address printed during startup. Guests reach `/admin/login`, and successful authentication opens the dashboard. Add records to manage with `laravel make:halogen-resource Product --generate`, which writes `admin/products.go` from the model and its table. Register the resource with `Resources(Products())` on the panel.

## Troubleshooting

### Credentials are refused

A missing account, wrong password or panel access denial produces the same login message: **These credentials do not match our records.** Check `APP_ENV` and the ability passed to `halogen.NewPanel` before changing the password.

### The renderer is missing

A panel without a renderer reports:

```text
laravel: the package *halogen.Panel[app/models.User]: halogen: the admin panel has no renderer: set one with Renderer, and list the same renderer in the application's packages
```

Call `Renderer(react.New())` on the panel and list `react.New()` before it in `Packages`. The renderer package serves the bundle that the panel's pages load.

### A generator cannot find the model

A missing product model produces:

```text
the models package declares no Product struct
```

Declare the model as an exported struct in your application's root `models` directory, where the Laravel Go starter keeps models. With `--generate`, the resource generator also reads the model's database table, so run migrations first.

## See also

- How-to: [Decide who may use a panel](../users-and-access/panel-access.md)
- Explanation: [Laravel foundations](new-to-laravel.md)
- Reference: [Requirements and compatibility](compatibility.md)
