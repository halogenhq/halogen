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

Install Halogen into an existing Laravel for Go application to serve a panel at `/admin`. You need the [supported toolchain](compatibility.md), a database driver in `laravel.Options.Drivers` and a `models.User` that implements `auth.Authenticatable`, as Laravel for Go's starter application has.

## Add the dependencies and command provider

Add the module, which holds the panel, its console commands and the React renderer:

```shell
go get halogenhq.dev/halogen
```

List Halogen's commands in your application's options, in `bootstrap/app.go`. `console.Commands` takes your user model as its type argument, so `make:halogen-user` creates users of it. Shop's options, with its panel already installed, are:

::include[../../../go/examples/shop/bootstrap/app.go#getting-started/installation/2]{meta='title="bootstrap/app.go"'}

Keep the existing migrations, seeders, routes and middleware. The `Commands` entry stays after installation: it gives the application `halogen:install`, `make:halogen-resource` and `make:halogen-user`, and the panel doesn't add them itself, since an application may hold several panels and Laravel for Go refuses two packages' commands of one name. `console` here is `halogenhq.dev/halogen/console`; import it under another name if the file already uses Laravel for Go's `go.laravel.com/console`.

## Generate the panel

```shell
laravel halogen:install --renderer halogenhq.dev/halogen/react
```

`--renderer` names the import path of the renderer's package. The installer writes the panel's package, `admin/panel.go`, under the module path that your `go.mod` declares, and never overwrites a file that's already there. `--dir` writes it to another package directory, which is also the panel's path.

The installer prints the line that registers the panel. List the renderer and the panel in `Packages`, the renderer first, as `Packages: []laravel.Package{react.New(), admin.Panel()}` in Shop's options above.

The panel checks its declaration and its resources' as the application starts. A misconfigured panel stops the application with one error that lists every problem, each with its fix, rather than serving pages that fail later.

## Define panel entry

The generated access ability admits signed-in users while `APP_ENV` is `local` or `testing`, and refuses everyone in any other environment:

::include[../../../go/examples/shop/docs/getting-started/installation/admin/panel.go#getting-started/installation/4]{meta='title="admin/panel.go"'}

`config.From(ctx).App.Env` holds `APP_ENV`, and Laravel for Go's tests always run in `config.Testing`. The rule denies production entry until you supply the application's own. For a Shop application whose users carry `Role`, an admin-only ability is:

::include[../../../go/examples/shop/docs/getting-started/installation/policies/admin.go#getting-started/installation/5]{meta='title="policies/admin.go"'}

Pass it to `halogen.NewPanel` in place of `viewPanel()`, as `halogen.NewPanel("admin", policies.ViewPanel())`. A panel access rule controls entry, at login and on every page of the panel. Resource policies separately control reading and changing records. Follow [panel access](../users-and-access/panel-access.md) when your accounts include people outside the team.

## Create a user and sign in

Migrate before querying the user table:

```shell
laravel migrate
laravel make:halogen-user --name "Olivia Martin" --email admin@example.com --verified
```

The command asks for the password and for any value its flags leave out, and hides the password as you type it. `--verified` needs an `email_verified_at` column. The command fills the name, email address, password and verification time alone; every other column of the user takes its Go zero value, so a column that needs a real value, such as Shop's `role`, needs your own command or seeder. Shop seeds its team.

```shell
laravel dev
```

Open `/admin` at the address that `laravel dev` prints. A guest reaches `/admin/login`; successful authentication opens the dashboard. Add records to manage with `laravel make:halogen-resource Product --generate`, which writes `admin/products.go` from the model and its table, and list the resource with `Resources(Products())` on the panel.

## Troubleshooting

### Credentials are refused

A missing account, a wrong password and a user whom the panel's access ability refuses receive the same message at login, **These credentials do not match our records.** Check `APP_ENV` and the ability that `halogen.NewPanel` takes before changing the password.

### The renderer is missing

```text
laravel: the package *halogen.Panel[app/models.User]: halogen: the admin panel has no renderer: set one with Renderer, and list the same renderer in the application's packages
```

Call `Renderer(react.New())` on the panel, and list `react.New()` in `Packages` before the panel, so that the application serves the bundle that the panel's pages load.

### A generator cannot find the model

```text
the models package declares no Product struct
```

`make:halogen-resource` reads the model from the `models` directory at the application's root, where Laravel for Go's starter keeps its models. Declare the model as an exported struct there. With `--generate`, it also reads the model's table from the database, so run the migrations first.

## See also

- Reference: [Requirements and compatibility](compatibility.md)
- How-to: [Decide who may use a panel](../users-and-access/panel-access.md)
- Explanation: [Laravel foundations](new-to-laravel.md)
