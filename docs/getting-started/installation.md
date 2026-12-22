---
title: Installation
description: Add Halogen to your application, create a user and sign in to your panel.
type: how-to
related:
  - getting-started/quickstart
  - getting-started/ai-coding-agents
  - reference/commands
  - reference/databases
  - prologue/support-policy
---

## Introduction

:::rust
You install Halogen in an existing Laravel Rust application that has a `User` model and a database. If you don't have one, [create it](#creating-an-application) first.
:::

:::go
You install Halogen in an existing Laravel Go application that has a `models.User` and a database. If you don't have one, [create it](#creating-an-application) first.
:::

The installer writes the panel for you, and the panel's frontend is already built. Run every command on this page from the root of your application.

## Requirements

Halogen 0.5 needs:

:::rust
- Rust 1.99 or later
- A C compiler, for the TLS dependencies
- `laravel-rust` 0.4, with the feature of your [database](../reference/databases.md)
- PostgreSQL, MySQL, MariaDB or SQLite

The database features are `database-postgres`, `database-mysql` for MySQL and MariaDB, and `database-sqlite`. Set `DB_CONNECTION` and `DATABASE_URL` to match.
:::

:::go
- Go 1.27 or later
- `go.laravel.com` v0.4.0 or a later 0.4 patch
- PostgreSQL, MySQL, MariaDB or SQLite

List the driver of your [database](../reference/databases.md) in `laravel.Options.Drivers`. The drivers are `postgres.Driver`, `mysql.Driver` for MySQL and MariaDB, and `sqlite.Driver`. Set `DATABASE_URL` to match, and start it with `mariadb://` for MariaDB.
:::

Each Halogen minor supports one Laravel minor, so stay on Laravel 0.4 while you use Halogen 0.5. The [support policy](../prologue/support-policy.md) lists the versions that go together.

You don't need Node to run a panel. Node 26 or later is only needed to build frontend code of your own, or to [render pages on the server](../production/performance.md#server-rendering).

In production, serve the panel over HTTPS. Browsers only allow the encryption that protects the panel's history on HTTPS and on `localhost`.

## Creating an application

Skip this section if you have a Laravel 0.4 application.

The `laravel new` command makes a Laravel 0.5 application, which [Halogen 0.5 doesn't support](../prologue/support-policy.md#laravel-versions). To start on Laravel 0.4, copy Laravel's starter at its `v0.4.0` tag. You need Git, Node and the :rust[[Laravel CLI](https://laravel.com/rust/docs/installation#installing-the-laravel-cli)]:go[[Laravel CLI](https://laravel.com/go/docs/installation#installing-the-laravel-cli)]:

:::rust
```sh
git clone --depth 1 --branch v0.4.0 https://github.com/laravel/rust my-app
cd my-app
rm -rf .git
npm install
laravel key:generate
```
:::

:::go
```sh
git clone --depth 1 --branch v0.4.0 https://github.com/laravel/go my-app
cd my-app
rm -rf .git
npm install
laravel key:generate
```
:::

The last command creates your `.env` file with an application key. The starter uses PostgreSQL, and `DATABASE_URL` in `.env` holds the connection. For another database, change the :rust[feature in `Cargo.toml`]:go[driver in `bootstrap/app.go`] too, as the [requirements](#requirements) describe.

## Installing Halogen [#add-the-dependencies-and-command-provider]

:::rust
Add Halogen and its React renderer, which draws the panel in the browser:

```sh
cargo add halogen@0.5 halogen-react@0.5
```

Next, register the provider that adds Halogen's commands. Its type, `React`, is the renderer that the installer gives your panel. Keep your other providers beside it:
:::

:::go
Add the module, which also holds the React renderer that draws the panel in the browser:

```sh
go get halogenhq.dev/halogen@v0.5.1
```

Next, import `halogenhq.dev/halogen/console` in `bootstrap/app.go` and add `console.New[models.User]()` to `Packages`. This adds Halogen's commands, and tells them which model your users are. The model must implement `auth.Authenticatable`, as the starter's does. Then run the installer:

```sh
go mod tidy
laravel halogen:install --renderer halogenhq.dev/halogen/react
```

The installer writes `admin/panel.go` and a test, `admin/panel_test.go`. It doesn't overwrite files that already exist.

The panel is called `admin`, and you open it at `/admin`. If you would like another name, pass it with `--dir`, as in `--dir office`. The name becomes the package, the panel's ID and its address, so it has to be a valid package name. Pass the same `--dir` each time you run the installer.

Add `admin.Panel()` to `Packages` to make the panel available. This is how it looks in our example store:
:::

::include[../../rust/examples/shop/docs/getting-started/src/installation.rs#getting-started/installation/2]{meta='title="src/app.rs"'}

::include[../../go/examples/shop/bootstrap/app.go#getting-started/installation/2]{meta='title="bootstrap/app.go"'}

:::rust
Then run the installer:

```sh
laravel halogen:install
```

The installer writes the panel, an empty dashboard, a policy, a test and a command that creates users. It also registers the panel in `src/app.rs` and declares the new modules. It doesn't overwrite a panel, policy or test that you already have.

Read what the command prints. If it couldn't add a line to one of your files, it shows the line for you to add. After that, you may remove the provider you added above, because the panel brings the same commands.
:::

:::go
Run `go mod tidy` once more, so that `go.mod` includes what the test needs.
:::

If the `gh` tool is signed in, the installer may ask you to star the repository. Press Enter to accept, or decline and it won't ask again.

### Installing optional features

Some features keep their data in your database. Pass their flags to the installer, and it writes the migrations they need:

```sh
laravel halogen:install --notifications --saved-views
```

:::rust
Then run `laravel migrate`, and add the lines that the installer prints to your panel.
:::

:::go
Add each migration to `All` in `database/migrations/migrations.go`, as the installer tells you, and run `laravel migrate`. If your panel existed already, also add the calls that the installer prints.
:::

You may run the installer again at any time to add another feature.

| Flag | Adds |
|---|---|
| `--notifications` | A [bell](../panels/notifications.md) that keeps each user's messages. |
| `--saved-views` | [Views](../tables/tabs-and-saved-views.md) that keep a list's filters and columns. |
| `--activity-log` | A [history](../resources/activity-log.md) of who changed a record. |
| `--discussions` | Messages that your team writes on a record. |
| `--collaboration` | Drafts that several people [edit together](../panels/collaboration.md). |
| `--imports` | [Imports](../resources/importing.md) that run in the background. |
| `--ai` | Access for [AI clients](../ai-and-api/index.md) and API tokens. |
| `--assistant` | An [assistant](../ai-and-api/assistant.md) inside the panel. |
| `--agents` | A skill for your [coding agent](ai-coding-agents.md). It needs no migration. |

## Creating a user

:::rust
The installer writes the `make:halogen-user` command to match your `User`. If the model has other required columns, such as a role, it prints the code for you to finish instead. You may also create the user in a seeder.
:::

:::go
The `make:halogen-user` command creates a user. Any other field of your `User`, such as a role, keeps its zero value. If your panel depends on one, create the user in a seeder instead.
:::

Run your migrations and create the user you will sign in with. The command asks for a password:

```sh
laravel migrate
laravel make:halogen-user --name "Olivia Martin" --email admin@example.com --verified
```

Leave out :rust[`--name` or `--verified` if your `User` has no `name` or `email_verified_at` column]:go[`--verified` if your users table has no `email_verified_at` column].

Start your application:

```sh
laravel dev
```

Open `/admin` on your application's address and sign in. You will see an empty panel, ready for its first [resource](quickstart.md).

## Choosing who may open the panel

The installer writes a rule that lets users in only while you develop and test:

::include[../../rust/examples/shop/docs/getting-started/src/installation.rs#getting-started/installation/4]{meta='title="src/policies/admin.rs"'}

::include[../../go/examples/shop/docs/getting-started/installation/admin/panel.go#getting-started/installation/4]{meta='title="admin/panel.go"'}

:::rust
The rule also asks for a verified email if your `User` has an `email_verified_at` column.
:::

Before you deploy, replace it with a rule of your own. For example, you may admit only the users with an admin role:

::include[../../rust/examples/shop/docs/getting-started/src/installation.rs#getting-started/installation/5]{meta='title="src/policies/admin.rs"'}

::include[../../go/examples/shop/docs/getting-started/installation/policies/admin.go#getting-started/installation/5]{meta='title="policies/admin.go"'}

:::go
Then pass it to the panel, as in `halogen.NewPanel("admin", policies.ViewPanel)`.
:::

You may read more about this rule in [Users](../users/index.md).

## Fixing a problem [#development]

Halogen comes with a command that checks your panel, your database and your settings:

```sh
laravel halogen:doctor
```

It names each problem and what to change. [Health Checks](../production/health-checks.md) explains the findings.

- **The application doesn't start.** Halogen checks the panel at boot and prints every problem it finds. You may look a message up in [Error Messages](../reference/error-messages.md).
- **You can't sign in.** Check that `APP_ENV` is `local`:rust[, that the user's email is verified] and that the panel's rule admits the user.
- **A record answers `404`.** Check the key in the address. If your panel has [tenants](../users/tenancy.md), check that the record belongs to the current one.
- **Search fails on PostgreSQL.** Install the `unaccent` extension, as [Databases](../reference/databases.md) shows.
- **Your own theme or script looks out of date.** Build it again after you change its source.

:::rust
If a generator can't find your files, check that each module is exported from the root of your library.
:::

:::go
If `--generate` fails, check that the model is exported from `models` and that its table is migrated. Without the Laravel CLI, run a command through Go, as in `go run . migrate`.
:::

While you develop, you may set `APP_DEBUG=true` to see an error in full. Leave it off in production.
