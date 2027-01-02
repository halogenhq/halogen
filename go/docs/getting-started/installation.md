# Installation

Add Halogen to your application, create a user and sign in to your panel.

## Introduction

You install Halogen in an existing Laravel Go application that has a `models.User` and a database. An application from `laravel new --go` has both, and runs on the version of Laravel that Halogen needs.

The installer writes the panel for you, and the panel's frontend is already built. Run every command on this page from the root of your application.

## Requirements

Halogen runs on macOS, Linux and Windows. Halogen 0.10 needs:

- Go 1.27.5 or later
- `go.laravel.com` v0.7.0 or a later 0.7 patch
- PostgreSQL, MySQL, MariaDB or SQLite

List the driver of your [database](../reference/databases.md) in `laravel.Options.Drivers`. The drivers are `postgres.Driver`, `mysql.Driver` for MySQL and MariaDB, and `sqlite.Driver`. Set `DATABASE_URL` to match, and start it with `mariadb://` for MariaDB.

Each Halogen minor supports one Laravel minor, so stay on Laravel 0.7 while you use Halogen 0.10. The [support policy](../prologue/support-policy.md) lists the versions that go together.

You don't need Node to run a panel. You need Node 26 or later only if you build frontend code of your own, or [render pages on the server](../production/performance.md#server-rendering).

In production, serve the panel over HTTPS. The panel encrypts the pages that the browser keeps in its history, and browsers only allow that on HTTPS and on `localhost`.

## Choosing a renderer

A renderer is the package that draws your panel in the browser. Halogen has one for React, one for Vue and one for Svelte. All three draw the same panel, so your team won't see a difference.

The choice matters when you write [components](../customization/custom-components.md) or [pages](../panels/custom-pages.md#custom-pages) of your own, because you write them in the renderer's framework. Choose the one that you already know. If you don't plan to write any, choose the one you like.

This table shows how your panel names each one:

| Renderer | Package | In the panel |
|---|---|---|
| React | `halogenhq.dev/halogen/react` | `.Renderer(react.New())` |
| Vue | `halogenhq.dev/halogen/vue` | `.Renderer(vue.New())` |
| Svelte | `halogenhq.dev/halogen/svelte` | `.Renderer(svelte.New())` |

The installer writes this line for you. The samples in these docs use React, so keep your own line when you copy a whole panel.

You may change the renderer later. You then write again only the components and pages that you drew yourself.

## Installing Halogen

Add the module:

```sh
go get halogenhq.dev/halogen@v0.10.1
```

Next, import `halogenhq.dev/halogen/console` in `bootstrap/app.go` and add `console.New[models.User]()` to `Packages`. This adds Halogen's commands, and tells them which model your users are. The model must implement `auth.Authenticatable`, as the starter's does. Then run the installer. Its `--renderer` option takes `react`, `vue` or `svelte`, and the command asks if you leave it out:

```sh tab="React" tab-group="renderer"
go mod tidy
laravel halogen:install --renderer react
```

```sh tab="Svelte" tab-group="renderer"
go mod tidy
laravel halogen:install --renderer svelte
```

```sh tab="Vue" tab-group="renderer"
go mod tidy
laravel halogen:install --renderer vue
```

The installer writes the panel and a test, and lists the panel in `Packages`. It then prints the steps that are left. This page explains each of them:

```text
Panel created at `admin/panel.go`.
Test created at `admin/panel_test.go`.
Listed it in `bootstrap/app.go`.
Your panel is ready. Next:

  1. go mod tidy
  2. laravel migrate
  3. laravel make:halogen-user
  4. laravel dev

Then open http://localhost:8000/admin
Docs: https://halogenhq.dev/go/docs/0.x/getting-started/quickstart
```

It doesn't overwrite files that already exist. If your `bootstrap/app.go` is laid out in another way, the installer leaves it alone and prints the line for you to add. You don't see the `laravel migrate` step if your users table exists.

The panel is called `admin`, and you open it at `/admin`. If you would like another name, pass it with `--dir`, as in `--dir office`. The name becomes the package, the panel's ID and its address, so it has to be a valid package name. Pass the same `--dir` each time you run the installer.

This is how `bootstrap/app.go` looks in our example store:

```go title="bootstrap/app.go"
import (
	laravel "go.laravel.com"
	"go.laravel.com/db"
	"go.laravel.com/db/mysql"
	"go.laravel.com/db/postgres"
	"go.laravel.com/db/sqlite"

	"halogenhq.dev/halogen/console"

	"shop/admin"
	"shop/database/migrations"
	"shop/database/seeders"
	"shop/models"
)

// Options returns Shop's application: PostgreSQL, MySQL, MariaDB or SQLite,
// as DATABASE_URL says, Halogen's commands for its users, the admin panel at
// /admin, and the tasks that its scheduler runs.
func Options() laravel.Options {
	return laravel.Options{
		Routes:     laravel.Routes{Health: "/up"},
		Drivers:    []db.Driver{postgres.Driver, mysql.Driver, sqlite.Driver},
		Migrations: migrations.All,
		Seeders:    seeders.All,
		Packages:   []laravel.Package{console.New[models.User](), admin.Panel()},
		Schedule:   Schedule,
	}
}

```

Run `go mod tidy` once more, so that `go.mod` includes what the test needs.

If the `gh` tool is signed in, the installer may ask you to star the repository. Press Enter to decline, and it won't ask again.

### Installing optional features

Some features keep their data in your database. Pass their flags to the installer, and it writes the migrations they need:

```sh
laravel halogen:install --notifications --saved-views
```

The installer lists each migration in `database/migrations/migrations.go`. Run `laravel migrate` to create the tables. If your panel existed already, also add the calls that the installer prints.

You may run the installer again at any time to add another feature.

| Flag | Adds |
|---|---|
| `--notifications` | A [bell](../panels/notifications.md) that keeps each user's messages. |
| `--saved-views` | [Views](../tables/tabs-and-saved-views.md) that keep a list's filters and columns. |
| `--dashboard-layouts` | [Dashboards](../widgets/dashboards.md#layouts) that each user arranges. |
| `--activity-log` | A [history](../resources/activity-log.md) of who changed a record. |
| `--discussions` | Messages that your team writes on a record. |
| `--collaboration` | Drafts that several people [edit together](../panels/collaboration.md). |
| `--imports` | [Imports](../resources/importing.md) that run in the background. |
| `--ai` | Access for [AI clients](../ai-and-api/index.md) and API tokens. |
| `--assistant` | An [assistant](../ai-and-api/assistant.md) inside the panel. |
| `--agents` | A skill for your [coding agent](ai-coding-agents.md). It needs no migration. |

## Creating a user

The `make:halogen-user` command creates a user. It takes your enums as options, such as `--role`, and booleans such as `--is-admin`. Any other field of your `User` keeps its zero value.

Run your migrations and create the user you will sign in with. The command asks for a password:

```sh
laravel migrate
laravel make:halogen-user --name "Olivia Martin" --email admin@example.com --verified
```

The command answers with the address where the user signs in:

```text
User admin@example.com created. Log in at http://localhost:8000/admin
```

The address comes from `APP_URL` in your `.env`.

If you see "The database has no users table", run the migrations first.

Leave out `--verified` if your users table has no `email_verified_at` column.

Start your application:

```sh
laravel dev
```

Open the address that the command printed and sign in. Your panel has no pages of its own yet, and the [quickstart](quickstart.md) adds the first one.

### Seeing your changes

`laravel dev` builds your application again after each change. With `APP_DEBUG=true`, an open page of the panel reloads when the new build is running.

If you have typed into a form, the browser asks before it reloads the page.

## Setting up your editor

Your editor can show a mistake as you type, such as a column that your model doesn't have.

Use an editor with [gopls](https://go.dev/gopls/), such as VS Code with the Go extension. It needs nothing else, because each column is a field of your model.

## Choosing who may open the panel

The installer writes a rule that lets users in only while you develop and test:

```go title="admin/panel.go"
import (
	"context"

	"go.laravel.com/auth"
	"go.laravel.com/config"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
)

// panels declares what this package's panel shows its users.
var panels = halogen.For[models.User]()

type (
	// Resource is a resource of the records M in this package's panel.
	Resource[M any] = halogen.Resource[M, models.User]
	// Policy is what the panel's users may do with the records M.
	Policy[M any] = halogen.Policy[M, models.User]
)

// Panel returns the admin panel at /admin, which react draws.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", viewPanel).
		Renderer(react.New())
}

// viewPanel lets signed-in users in while the application runs locally or
// in its tests, and nobody in any other environment. Replace it with the
// application's own rule, such as an admin role, before deploying.
func viewPanel() auth.Ability[models.User] {
	return func(ctx context.Context, _ *models.User) error {
		switch config.From(ctx).App.Env {
		case config.Local, config.Testing:
			return nil
		default:
			return auth.Deny("The admin panel admits nobody outside local development and tests until the application sets its access rule.")
		}
	}
}

```

Before you deploy, replace it with a rule of your own. For example, you may admit only the users with an admin role:

```go title="policies/admin.go"
import (
	"context"

	"go.laravel.com/auth"

	"shop/models"
)

// ViewPanel lets the shop's admins into the panel.
func ViewPanel() auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		return auth.Allow(user.Role == models.RoleAdmin)
	}
}

```

Then pass it to the panel, as in `halogen.NewPanel("admin", policies.ViewPanel)`.

You may read more about this rule in [Users](../users/index.md).

## Fixing a problem

This command checks your panel, your database and your settings:

```sh
laravel halogen:doctor
```

It names each problem and what to change. [Health Checks](../production/health-checks.md) explains the findings.

- **The application doesn't start.** Halogen checks the panel at boot and prints every problem it finds, with what to change. [Error Messages](../reference/error-messages.md) shows how to read them.
- **You can't sign in.** Check that `APP_ENV` is `local` and that the panel's rule admits the user.
- **A record answers `404`.** Check the key in the address. If your panel has [tenants](../users/tenancy.md), check that the record belongs to the current one.
- **Search fails on PostgreSQL.** Install the `unaccent` extension, as [Databases](../reference/databases.md) shows.
- **Your own theme or script looks out of date.** Build it again after you change its source.

If a generator can't find your model, check that `models` exports it. Without the Laravel CLI, run a command through Go, as in `go run . migrate`.

While you develop, you may set `APP_DEBUG=true` to see an error in full. Leave it off in production.

## Removing Halogen

To uninstall Halogen, you remove the panel. Your models, their tables and your policies are plain Laravel, and stay as they are. The history of your records goes with the panel, so first [back up](../production/deployment.md#backing-up) your database. If you have to keep the activity log, export it too.

Then delete what Halogen and you added for the panel:

1. The panel in `admin`, and in `bootstrap/app.go` the lines with `admin.Panel()` and `console.New`. The compiler then finds what is left, such as a method of an enum that returns `schema.Color`.
2. The module. This command removes Halogen and your plugins once nothing imports them:

```sh
go mod tidy
```

In every language, also remove the `@halogenhq` packages from your `package.json`, your theme and components for the panel, and Halogen's skill in `.agents/skills`.

The files that users uploaded stay on their disk, because your records still name them.

### Dropping the tables

Write a migration that drops the tables of the features you turned on:

| Feature | Tables |
|---|---|
| Activity log | `activity_log` |
| Saved views | `saved_views` |
| Dashboard layouts | `dashboard_layouts` |
| Imports | `imported_rows` |
| Discussions | `halogen_discussion_mutes`, `halogen_discussion_messages` |
| Shared drafts | `halogen_collaboration_drafts` |
| Assistant | `halogen_screens`, `halogen_conversation_tokens`, `halogen_conversation_messages`, `halogen_conversations` |
| Access tokens | `halogen_access_tokens` |
| Connected apps | `halogen_oauth_tokens`, `halogen_oauth_authorization_codes`, `halogen_oauth_consents`, `halogen_oauth_identities`, `halogen_oauth_clients` |

Drop them in this order, since a message belongs to a conversation and a token to an app. Drop `notifications` too, if only the panel uses it.

Look at any other table before you drop it, even if its name starts with `halogen_`. It may belong to a plugin and hold data that your application needs. The Settings plugin, for example, keeps your application's settings in `halogen_settings`.
