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

Install a panel at `/admin`, create a user and sign in. Check the [toolchain requirements](compatibility.md), list your database driver in `laravel.Options.Drivers` and use a `models.User` that implements `auth.Authenticatable`. The Laravel Go skeleton supplies that model.

## Add the dependencies and the commands [#add-the-dependencies-and-command-provider]

From the application root, install Halogen's panel, commands and React renderer as one module.

```shell
go get halogenhq.dev/halogen@v0.5.0
```

The repository tag is `go/v0.5.0` because the module lives under `go/`. Halogen 0.5 and the v0.4.0 application skeleton require `go.laravel.com v0.4.0`. You can keep a later 0.4 patch.

Import `halogenhq.dev/halogen/console` in `bootstrap/app.go`. Alias the import if you also use `go.laravel.com/console`. Set `Packages: []laravel.Package{console.New[models.User]()}` or add the command package to the existing list.

This registers `halogen:install`, the `make:halogen-*` generators, `halogen:doctor` and the other commands. The type argument selects the model for `make:halogen-user`. Resolve the extra dependencies that the console imports before running it.

```shell
go mod tidy
```

## Generate the panel

Pass the renderer package to the installer.

```shell
laravel halogen:install --renderer halogenhq.dev/halogen/react
```

The installer reads your module path from `go.mod` for imports. It writes `admin/panel.go` and `admin/panel_test.go`, preserving existing files. `TestThePanelBoots` reports problems that stop startup. Use `--dir` to choose a different package directory and panel path.

In an interactive terminal, the installer offers to star `halogenhq/halogen` if you're signed in to `gh` and haven't starred it. Enter accepts. A refusal in `~/.halogen/declined-stars` suppresses later prompts. Piped input and `-n` skip the question.

Add `admin.Panel()` beside the commands in either order. Keep your migrations, seeders, routes and middleware. The commands read panels from `Packages`. Each panel registers its renderer and stores. Shop's options show the full registration.

::include[../../../go/examples/shop/bootstrap/app.go#getting-started/installation/2]{meta='title="bootstrap/app.go"'}

Include the dependencies used by the generated test.

```shell
go mod tidy
```

Startup checks the panel and resources together. If any checks fail, the application stops and lists the problems and remedies.

## Define panel entry

The generated package declares the user type, panel and access rule.

::include[../../../go/examples/shop/docs/getting-started/installation/admin/panel.go#getting-started/installation/4]{meta='title="admin/panel.go"'}

Generators and samples use `panels`, `Resource` and `Policy` to specify the user type once per package. For example, `panels.NewResource[models.Product]()` returns a `*Resource[models.Product]` and takes a `Policy[models.Product]`. The resource alias stands for `halogen.Resource[models.Product, models.User]`. A sample can spell out a type it uses once.

Package functions such as `halogen.NewPanel` infer the user type from arguments such as the access ability. The compiler rejects a resource for another user type. Give each user type its own panel package.

The generated `viewPanel` admits signed-in users only when `APP_ENV` is `local` or `testing`. It reads `config.From(ctx).App.Env`. Framework tests use `config.Testing`. Before deployment, define your own rule. Shop's `Role` lets you admit admins.

::include[../../../go/examples/shop/docs/getting-started/installation/policies/admin.go#getting-started/installation/5]{meta='title="policies/admin.go"'}

Pass the function itself as `halogen.NewPanel("admin", policies.ViewPanel)`. The panel calls it at login and on each page. Resource policies then control reads and changes. See [panel access](../../users-and-access/index.md#panel-access).

## Create a user and sign in

Migrate the database before creating the account.

```shell
laravel migrate
laravel make:halogen-user --name "Olivia Martin" --email admin@example.com --verified
```

The command prompts for missing values and hides password input. `--verified` requires an `email_verified_at` column. Only the name, email, password and verification time are set. All other fields keep their Go zero values. Use a seeder or your own command if you need a role or another value. Shop seeds the team.

Start the development server.

```shell
laravel dev
```

Open `/admin` at the printed address. Sign in at `/admin/login` to reach the dashboard. See [panel development](development.md) for the day-to-day workflow.

Run `laravel make:halogen-resource Product --generate` to write `admin/products.go` from the model and table. Add `Resources(Products())` to the panel as in [Build your first resource](quickstart.md).

## Troubleshooting

### Credentials are refused

**These credentials do not match our records.** covers missing accounts, wrong passwords and access denials. Check `APP_ENV` and the function passed to `halogen.NewPanel` before resetting a password.

### The renderer is missing

```text
laravel: the package *halogen.Panel[app/models.User]: halogen: the admin panel has no renderer: set one with Renderer
```

Set `Renderer(react.New())` on the panel so it can serve the embedded bundle.

### A generator cannot find the model

```text
the models package declares no Product struct
```

Export `Product` from the root `models` directory, following the skeleton. Run migrations before `--generate` so the generator can inspect the table.

## See also

- How-to: [Run and develop a panel](development.md)
- Tutorial: [Build your first resource](quickstart.md)
- How-to: [Decide who may use a panel](../../users-and-access/index.md#panel-access)
- Reference: [Requirements and compatibility](compatibility.md)
