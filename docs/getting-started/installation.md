---
title: Installation
description: Check framework and database requirements, register a panel, create a user and sign in locally.
type: how-to
related:
  - getting-started/tutorial
  - getting-started/coding-agents
  - reference/commands
  - reference/databases
  - shared/support-policy
---

:::rust
Install Halogen and its React renderer in an authenticated Laravel Rust application. Run commands from the application root.
:::

:::go
Install Halogen in a Laravel Go application with a `models.User` that implements `auth.Authenticatable`. Run commands from the module root.
:::

## Requirements

:::rust
For Halogen 0.5 use Rust 1.99 or later, a C compiler for the TLS dependencies and `laravel-rust = "0.4.0"`. Stay on Laravel Rust 0.4 patches. Halogen 0.6 targets Laravel 0.5. Check the [support policy](../shared/support-policy.md#laravel-versions) before changing minors.

Enable your [database feature](../rust/reference/databases.md) on `laravel-rust`. Choose `database-postgres`, `database-mysql` for MySQL or MariaDB, or `database-sqlite`. Set `DB_CONNECTION` and `DATABASE_URL`.

Build for the production operating system and architecture.
:::

:::go
For Halogen 0.5 use Go 1.27 or later and `go.laravel.com` v0.4.0 or a later 0.4 patch. Another dependency can select a higher minor. Halogen 0.6 targets Laravel 0.5. Check the [support policy](../shared/support-policy.md#laravel-versions) before changing minors.

List your [database driver](../rust/reference/databases.md) in `laravel.Options.Drivers`. From `go.laravel.com/db` use `postgres.Driver`, `mysql.Driver` for MySQL or MariaDB, or `sqlite.Driver`. Match `DATABASE_URL` to the driver. Use `mariadb://` for MariaDB.

Set `GOOS` and `GOARCH` for the deployment target.
:::

Use a current JavaScript browser and HTTPS or localhost for encrypted history. The binary embeds the panel. Node 26 or later builds Halogen frontend packages and runs [server rendering](../rust/deployment/server-rendering.md).

Check [optional capabilities](../rust/reference/optional-features.md) and test search on your target database. PostgreSQL uses `unaccent` for accent folding. SQLite folds ASCII case.

## Register the commands and generate the panel [#add-the-dependencies-and-command-provider]

:::rust
Install matching releases and commit `Cargo.lock`.

```sh
cargo add halogen@0.5 halogen-react@0.5
```

Add the temporary provider alongside your existing providers. Its type argument selects the renderer for the installer.
:::

:::go
The module includes the commands and renderer. Its repository tag is `go/v0.5.0`.

```sh
go get halogenhq.dev/halogen@v0.5.0
go list -m halogenhq.dev/halogen go.laravel.com
```

In `bootstrap/app.go` import `halogenhq.dev/halogen/console`. Alias it if you already import Laravel's console. Add `console.New[models.User]()` to `Packages` in `laravel.Options`. The model type selects the account for `make:halogen-user`.

```sh
go mod tidy
laravel halogen:install --renderer halogenhq.dev/halogen/react
```

The installer preserves existing files and writes `admin/panel.go` and `admin/panel_test.go`. Use `--dir` to change the package directory and panel path. Add `admin.Panel()` alongside the commands. Shop shows the registration with its own drivers and services.
:::

::include[../../rust/examples/shop/docs/getting-started/src/installation.rs#getting-started/installation/2]{meta='title="src/app.rs"'}

::include[../../go/examples/shop/bootstrap/app.go#getting-started/installation/2]{meta='title="bootstrap/app.go"'}

:::rust
```sh
laravel halogen:install
```
:::

## Check the registration

:::rust
Check the report for any module declarations the installer couldn't add. It generates the panel, dashboard, policy, boot test and user command. Keep `providers.add(admin::panel());` and remove the temporary provider. The panel supplies the commands and selects its renderer with `.renderer::<halogen_react::React>()`.
:::

:::go
Run `go mod tidy` again for the generated test. Commit `go.mod` and `go.sum`. Keep `Renderer(react.New())` on the panel. The generated `panels`, `Resource` and `Policy` declarations share one user type. Use a separate package for another user type.
:::

If prompted to star the repository through `gh`, Enter accepts. A decline is remembered in `~/.halogen/declined-stars`. Piped input and `-n` skip the prompt.

Follow the [installer report](../rust/reference/commands.md) to connect optional storage.

| Option | Rust | Go | Does |
|---|---|---|---|
| Notifications | `--notifications` | `--notifications` | Stores messages for the bell. |
| Saved views | `--saved-views` | `--saved-views` | Saves list settings. |
| Activity log | `--activity-log` | `--activity-log` | Records activity. |
| Discussions | `--discussions` | `--discussions` | Stores discussion messages. |
| Collaboration | `--collaboration` | `--collaboration` | Stores shared drafts. |
| Imports | `--imports` | `--imports` | Adds workflow and imported row tables. |
| AI clients | `--ai` | `--ai` | Adds token and OAuth storage. |
| Assistant | `--assistant` | `--assistant` | Stores conversations and screens. |
| Coding agents | `--agents` | `--agents` | Installs the [skill](coding-agents.md). |

## Define panel entry

:::rust
The generated `AdminPolicy::view_panel` admits users only in local development and tests. If the user has `email_verified_at` it also requires verification.
:::

:::go
The generated `viewPanel` admits signed-in users only when `APP_ENV` is `local` or `testing`.
:::

::include[../../rust/examples/shop/docs/getting-started/src/installation.rs#getting-started/installation/4]{meta='title="src/policies/admin.rs"'}

::include[../../go/examples/shop/docs/getting-started/installation/admin/panel.go#getting-started/installation/4]{meta='title="admin/panel.go"'}

:::rust
Before deployment replace the policy with your [panel access rule](../users-and-access/index.md#panel-access). With Shop's roles this version admits only admins.
:::

:::go
Before deployment define your [panel access rule](../users-and-access/index.md#panel-access) and pass it to `halogen.NewPanel("admin", policies.ViewPanel)`. This example uses Shop's roles.
:::

::include[../../rust/examples/shop/docs/getting-started/src/installation.rs#getting-started/installation/5]{meta='title="src/policies/admin.rs"'}

::include[../../go/examples/shop/docs/getting-started/installation/policies/admin.go#getting-started/installation/5]{meta='title="policies/admin.go"'}

## Create a user and sign in

:::rust
Omit `--verified` without `email_verified_at`. The command prompts for a password. Use a seeder for additional required fields such as a role.

```sh
laravel migrate
laravel make:halogen-user --name "Olivia Martin" --email admin@example.com --verified
laravel dev
```

Open `/admin` and sign in at `/admin/login`. If the credentials fail, check `APP_ENV`, verification and `AdminPolicy::view_panel`.
:::

:::go
Omit `--verified` without `email_verified_at`. The command prompts for a password. Other fields keep their zero values. Use a seeder to assign a role.

```sh
laravel migrate
laravel make:halogen-user --name "Olivia Martin" --email admin@example.com --verified
laravel dev
```

Open `/admin` and sign in at `/admin/login`. If the credentials fail, check `APP_ENV` and the ability passed to `halogen.NewPanel`.
:::

## Develop locally [#development]

:::rust
[Add a product resource](tutorial.md#quickstart). Merge this field into its `form` method, keeping every required column.
:::

:::go
[Add a product resource](tutorial.md#quickstart). Merge this field into its `Form` callback, keeping every required column.
:::

::include[../../rust/examples/shop/docs/getting-started/src/installation.rs#getting-started/installation/development-2]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/getting-started/installation/development/admin/products.go#getting-started/installation/development-2]{meta='title="admin/products.go"'}

:::rust
Wait for the rebuild. Check the required mark and counter on **Name**. Rebuild custom themes and asset modules when their sources change. For generator failures trace the module exports from the library root or pass `--path` where supported.
:::

:::go
Rebuild and check the required mark and counter on **Name**. Rebuild custom themes and asset modules when their sources change. If generation fails, export the model from `models` and migrate before `--generate`. Without the CLI, run commands through `go run .`, as in `go run . migrate`.
:::

If the renderer is missing, check the panel’s renderer declaration and package versions. Read the [boot report](../rust/reference/boot-errors.md) and application logs. Check route keys, tenant and scope for a `404`, submitted keys for validation errors and PostgreSQL's `unaccent` extension for search failures. Use `APP_DEBUG=true` only locally.

```sh
laravel halogen:doctor
```

:::warning
Check `DATABASE_URL` before resetting local data. This drops every table.
:::

```sh
laravel migrate:fresh --seed
```
