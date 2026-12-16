---
title: Install Halogen
description: Add Halogen and its renderer to a Laravel for Go application, register the panel and sign in.
type: how-to
related:
  - getting-started/development
  - getting-started/quickstart
  - concepts/request-lifecycle
  - reference/commands
prerequisites:
  - getting-started/compatibility
---

Add a panel at `/admin` to your Laravel for Go application, then create a user and sign in. Before you start, check the [supported toolchain](compatibility.md) and configure a database driver in `laravel.Options.Drivers`. Your `models.User` must implement `auth.Authenticatable`, as it does in Laravel for Go's application skeleton.

## Add the dependencies and command provider

Install the module that holds Halogen's panel, console commands and React renderer:

```shell
go get halogenhq.dev/halogen
```

Add `console.Commands[models.User]()` to your application's options in `bootstrap/app.go`. The user type tells `make:halogen-user` which model to create. The commands supply `halogen:install`, the `make:halogen-*` generators, `make:halogen-user` and `halogen:doctor`. Panels don't register them themselves, because an application can have several panels and Laravel for Go rejects duplicate command names.

Once `halogen:install` has written your panel, pass it to `Commands` as well, so that `halogen:doctor` checks it against your database. Keep the panel in a variable that both `Packages` and `Commands` take, as Shop's options do beside its renderer and the store behind its notification bell:

::include[../../../go/examples/shop/bootstrap/app.go#getting-started/installation/2]{meta='title="bootstrap/app.go"'}

Keep your migrations, seeders, routes and middleware configuration. The `console` import is `halogenhq.dev/halogen/console`. Give it an alias if your file also imports Laravel for Go's `go.laravel.com/console`.

## Generate the panel

Run the installer from your application, naming the renderer's package:

```shell
laravel halogen:install --renderer halogenhq.dev/halogen/react
```

The installer writes `admin/panel.go`, using the module path from your `go.mod` for application imports, and `admin/panel_test.go`, whose `TestThePanelBoots` fails on anything that would stop the panel from booting. It keeps an existing file. Use `--dir` to choose another package directory, which also determines the panel's path.

In an interactive terminal, the installer then asks whether to star `halogenhq/halogen` on GitHub, when the GitHub CLI `gh` is signed in and you haven't starred the repository yet. Enter means Yes. A No is kept in `~/.halogen/declined-stars` and isn't asked again, and with `-n` or piped input nothing is asked.

Follow the printed registration instructions in `bootstrap/app.go`. List the renderer before the panel in `Packages`, as in `Packages: []laravel.Package{react.New(), admin.Panel()}`, then hand the same panel to `Commands` as shown above. Shop also lists `admin.Notifications`, the table its panel's bell reads, which [Keep database notifications](../notifications/database.md) sets up.

Then add the modules that the panel's test imports, which `go get` leaves out because only tests need them:

```shell
go mod tidy
```

At startup, the panel checks its declaration and its resources. If it finds configuration problems, the application stops with an error that lists each problem and its fix.

## Define panel entry

The generated access ability admits signed-in users when `APP_ENV` is `local` or `testing`. It refuses everyone in other environments. The panel takes the function that returns it, `viewPanel`, and calls it on each check:

::include[../../../go/examples/shop/docs/getting-started/installation/admin/panel.go#getting-started/installation/4]{meta='title="admin/panel.go"'}

`config.From(ctx).App.Env` holds the environment, and Laravel for Go's tests run in `config.Testing`. Define your application's access rule before deploying to production. For users with Shop's `Role`, this ability admits the admins:

::include[../../../go/examples/shop/docs/getting-started/installation/policies/admin.go#getting-started/installation/5]{meta='title="policies/admin.go"'}

Pass that function to `halogen.NewPanel` in place of `viewPanel`, without calling it: `halogen.NewPanel("admin", policies.ViewPanel)`. The panel calls it at login and on every panel page. Resource policies decide what admitted users may read and change. Follow [Decide who may use a panel](../users-and-access/panel-access.md) to configure access for your accounts.

## Create a user and sign in

Run migrations before creating a user:

```shell
laravel migrate
laravel make:halogen-user --name "Olivia Martin" --email admin@example.com --verified
```

The command prompts for a password and any values omitted from its flags, and hides the password as you type. The `--verified` flag requires an `email_verified_at` column.

The command fills only the name, email, password and verification time. Other user fields keep their Go zero values. Use your own command or seeder for fields that need a different value, such as Shop's `role`. Shop seeds its team.

Start the application:

```shell
laravel dev
```

Open `/admin` at the address printed during startup. Guests reach `/admin/login`, and a successful sign-in opens the dashboard. [Run and develop a panel](development.md) covers the loop from here. To manage records, `laravel make:halogen-resource Product --generate` writes `admin/products.go` from the model and its table, and you list it with `Resources(Products())` on the panel. [Build your first resource](quickstart.md) walks through it.

## Troubleshooting

### Credentials are refused

A missing account, a wrong password and a panel access denial produce the same login message: **These credentials do not match our records.** Check `APP_ENV` and the ability function passed to `halogen.NewPanel` before changing the password.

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

Declare the model as an exported struct in your application's root `models` directory, where Laravel for Go's application skeleton keeps models. With `--generate`, the resource generator also reads the model's database table, so run migrations first.

## See also

- How-to: [Run and develop a panel](development.md)
- Tutorial: [Build your first resource](quickstart.md)
- How-to: [Decide who may use a panel](../users-and-access/panel-access.md)
- Reference: [Requirements and compatibility](compatibility.md)
