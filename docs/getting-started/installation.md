---
title: Installation
description: Add Halogen to your application, create a user and sign in to your panel.
---

## Introduction

:::rust
You install Halogen in an existing Laravel Rust application that has a `User` model and a database. An application from `laravel new` has both, and runs on the version of Laravel that Halogen needs.
:::

:::go
You install Halogen in an existing Laravel Go application that has a `models.User` and a database. An application from `laravel new --go` has both, and runs on the version of Laravel that Halogen needs.
:::

:::php
You install Halogen in an existing Laravel application that has a `User` model and a database. An application from `laravel new` has both.
:::

The installer writes the panel for you, and the panel's frontend is already built. Run every command on this page from the root of your application.

## Requirements

Halogen runs on macOS, Linux and Windows. Halogen 0.10 needs:

:::rust
- Rust 1.99 or later
- A C compiler, for the TLS dependencies
- `laravel-rust` 0.7, with the feature of your [database](../reference/databases.md)
- PostgreSQL, MySQL, MariaDB or SQLite

The database features are `database-postgres`, `database-mysql` for MySQL and MariaDB, and `database-sqlite`. Set `DB_CONNECTION` and `DATABASE_URL` to match.
:::

:::go
- Go 1.27.5 or later
- `go.laravel.com` v0.7.0 or a later 0.7 patch
- PostgreSQL, MySQL, MariaDB or SQLite

List the driver of your [database](../reference/databases.md) in `laravel.Options.Drivers`. The drivers are `postgres.Driver`, `mysql.Driver` for MySQL and MariaDB, and `sqlite.Driver`. Set `DATABASE_URL` to match, and start it with `mariadb://` for MariaDB.
:::

:::php
- PHP 8.4 or later
- Laravel 13.49 or a later 13 release
- Inertia 3, if your application uses Inertia. Its [upgrade guide](https://laravel.com/inertia/docs/upgrade-guide) covers the move from Inertia 2
- PostgreSQL, MySQL, MariaDB or SQLite

Set the `DB_` variables of your `.env` to match your database.
:::

:::rust
Each Halogen minor supports one Laravel minor, so stay on Laravel 0.7 while you use Halogen 0.10. The [support policy](../prologue/support-policy.md) lists the versions that go together.
:::

:::go
Each Halogen minor supports one Laravel minor, so stay on Laravel 0.7 while you use Halogen 0.10. The [support policy](../prologue/support-policy.md) lists the versions that go together.
:::

:::php
Stay on Laravel 13 while you use Halogen 0.10. The [support policy](../prologue/support-policy.md) lists the versions that go together.
:::

You don't need Node to run a panel. You need Node 26 or later only if you build frontend code of your own, or [render pages on the server](../production/performance.md#server-rendering).

In production, serve the panel over HTTPS. The panel encrypts the pages that the browser keeps in its history, and browsers only allow that on HTTPS and on `localhost`.

## Choosing a renderer

A renderer is the package that draws your panel in the browser. Halogen has one for React, one for Vue and one for Svelte. All three draw the same panel, so your team won't see a difference.

The choice matters when you write [components](../customization/custom-components.md) or [pages](../panels/custom-pages.md#custom-pages) of your own, because you write them in the renderer's framework. Choose the one that you already know. If you don't plan to write any, choose the one you like.

This table shows how your panel names each one:

:::rust
| Renderer | Crate | In the panel |
|---|---|---|
| React | `halogen-react` | `.renderer::<React>()` |
| Vue | `halogen-vue` | `.renderer::<Vue>()` |
| Svelte | `halogen-svelte` | `.renderer::<Svelte>()` |
:::

:::go
| Renderer | Package | In the panel |
|---|---|---|
| React | `halogenhq.dev/halogen/react` | `.Renderer(react.New())` |
| Vue | `halogenhq.dev/halogen/vue` | `.Renderer(vue.New())` |
| Svelte | `halogenhq.dev/halogen/svelte` | `.Renderer(svelte.New())` |
:::

:::php
| Renderer | Class | In the panel |
|---|---|---|
| React | `Halogen\React\React` | `->renderer(React::class)` |
| Vue | `Halogen\Vue\Vue` | `->renderer(Vue::class)` |
| Svelte | `Halogen\Svelte\Svelte` | `->renderer(Svelte::class)` |
:::

The installer writes this line for you. The samples in these docs use React, so keep your own line when you copy a whole panel.

You may change the renderer later. You then write again only the components and pages that you drew yourself.

## Installing Halogen [#add-the-dependencies-and-command-provider]

:::rust
Add Halogen and the crate of your renderer:

```sh
cargo add halogen@0.10 halogen-{renderer}@0.10
```

Next, register the provider that adds Halogen's commands. It takes the type of your renderer, which is `halogen_react::React`, `halogen_vue::Vue` or `halogen_svelte::Svelte`. The installer writes the same one into your panel. Keep your other providers beside it:
:::

:::go
Add the module:

```sh
go get halogenhq.dev/halogen@v0.10.1
```

Next, import `halogenhq.dev/halogen/console` in `bootstrap/app.go` and add `console.New[models.User]()` to `Packages`. This adds Halogen's commands, and tells them which model your users are. The model must implement `auth.Authenticatable`, as the starter's does. Then run the installer. Its `--renderer` option takes `react`, `vue` or `svelte`, and the command asks if you leave it out:

```sh
go mod tidy
laravel halogen:install --renderer {renderer}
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
:::

:::php
Add Halogen with Composer:

```sh
composer require halogen/halogen
```

Then run the installer. Its `--renderer` option takes `react`, `vue` or `svelte`, and the command asks if you leave it out:

```sh
php artisan halogen:install --renderer={renderer}
```

The installer writes the panel in `app/Providers/AdminPanelProvider.php` and a test in `tests/Feature/AdminPanelTest.php`. It also adds the provider to `bootstrap/providers.php`. It doesn't overwrite files that already exist.

At the end, it prints the steps that are left. This page explains each of them:

```text
Your panel is ready. Next:

  1. php artisan migrate
  2. php artisan make:halogen-user
  3. php artisan serve

  Then open http://localhost:8000/admin
  Docs: https://halogenhq.dev/php/docs/0.x/getting-started/quickstart
```

You don't see the `php artisan migrate` step if your users table exists.

The panel is called `admin`, and you open it at `/admin`. If you would like another name, pass it in kebab case, as in `php artisan halogen:install office`. The name becomes the panel's ID and its address.

The installer offers to install [Larastan](https://github.com/larastan/larastan), and then sets up PHPStan. With both, a wrong column in a form or a table shows up before you run anything. If you say no, you may add it later with `composer require --dev larastan/larastan`.
:::

::include[../../rust/examples/shop/docs/getting-started/src/installation.rs#getting-started/installation/2]{meta='title="src/app.rs"'}

::include[../../go/examples/shop/bootstrap/app.go#getting-started/installation/2]{meta='title="bootstrap/app.go"'}

:::rust
Then run the installer:

```sh
laravel halogen:install
```

The installer writes the panel, a policy, a test and a command that creates users. It also registers the panel in `src/app.rs` and declares the new modules. It doesn't overwrite a panel, policy or test that you already have.

At the end, it prints the steps that are left. This page explains each of them:

```text
Your panel is ready. Next:

  1. laravel migrate
  2. laravel make:halogen-user --verified
  3. laravel dev

Then open http://localhost:8000/admin
Docs: https://halogenhq.dev/rust/docs/0.x/getting-started/quickstart
```

If the installer couldn't add a line to one of your files, it shows the line for you to add. After that, you may remove the provider you added above, because the panel brings the same commands.
:::

:::go
Run `go mod tidy` once more, so that `go.mod` includes what the test needs.
:::

:::rust
If the `gh` tool is signed in, the installer may ask you to star the repository. Press Enter to decline, and it won't ask again.
:::

:::go
If the `gh` tool is signed in, the installer may ask you to star the repository. Press Enter to decline, and it won't ask again.
:::

### Installing optional features

Some features keep their data in your database. Pass their flags to the installer, and it writes the migrations they need:

:::rust
```sh
laravel halogen:install --notifications --saved-views
```
:::

:::go
```sh
laravel halogen:install --notifications --saved-views
```
:::

:::php
```sh
php artisan halogen:install --renderer={renderer} --notifications --saved-views
```

Then run `php artisan migrate`. If you already have the panel, leave out `--renderer`. The installer doesn't change your provider. It prints the line to add to it.
:::

:::rust
Then run `laravel migrate`, and add the lines that the installer prints to your panel.
:::

:::go
The installer lists each migration in `database/migrations/migrations.go`. Run `laravel migrate` to create the tables. If your panel existed already, also add the calls that the installer prints.
:::

:::rust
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
:::

:::go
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
:::

:::php
You may run the installer again at any time to add another feature.

| Flag | Adds |
|---|---|
| `--notifications` | A [bell](../panels/notifications.md) that keeps each user's messages. |
| `--saved-views` | [Views](../tables/tabs-and-saved-views.md) that keep a list's filters and columns. |
| `--dashboard-layouts` | [Dashboards](../widgets/dashboards.md#layouts) that each user arranges. |
| `--activity-log` | A [history](../resources/activity-log.md) of who changed a record. |
| `--discussions` | Messages that your team writes on a record, with the bell that announces them. |
| `--collaboration` | Drafts that several people [edit together](../panels/collaboration.md). |
| `--ai` | Access for [AI clients](../ai-and-api/index.md) and API tokens. |
| `--assistant` | An [assistant](../ai-and-api/assistant.md) inside the panel. It needs the `laravel/ai` package. |
| `--agents` | A skill for your [coding agent](ai-coding-agents.md). It needs no migration. |
:::

## Creating a user

:::rust
The installer writes the `make:halogen-user` command to match your `User`. It takes your enums as options, such as `--role`, and booleans such as `--is-admin`. If the model has another required column, the installer prints the code for you to finish instead.
:::

:::go
The `make:halogen-user` command creates a user. It takes your enums as options, such as `--role`, and booleans such as `--is-admin`. Any other field of your `User` keeps its zero value.
:::

:::php
The `make:halogen-user` command creates a user. It asks for the role if your model casts it to an enum, and for booleans such as `is_admin`. You may pass any other column with `--set`, as in `--set=role=admin`.
:::

Run your migrations and create the user you will sign in with. The command asks for a password:

:::rust
```sh
laravel migrate
laravel make:halogen-user --name "Olivia Martin" --email admin@example.com --verified
```
:::

:::go
```sh
laravel migrate
laravel make:halogen-user --name "Olivia Martin" --email admin@example.com --verified
```
:::

:::php
```sh
php artisan migrate
php artisan make:halogen-user --name="Olivia Martin" --email=admin@example.com --verified
```
:::

The command answers with the address where the user signs in:

:::rust
```text
User admin@example.com created. Log in at http://localhost:8000/admin
```
:::

:::go
```text
User admin@example.com created. Log in at http://localhost:8000/admin
```
:::

:::php
```text
User [admin@example.com] created.

Log in at http://localhost:8000/admin
```
:::

The address comes from `APP_URL` in your `.env`.

If you see "The database has no users table", run the migrations first.

Leave out :rust[`--name` or `--verified` if your `User` has no `name` or `email_verified_at` column]:go[`--verified` if your users table has no `email_verified_at` column]:php[`--verified` if your users table has no `email_verified_at` column].

Start your application:

:::rust
```sh
laravel dev
```
:::

:::go
```sh
laravel dev
```
:::

:::php
```sh
php artisan serve
```
:::

Open the address that the command printed and sign in. Your panel has no pages of its own yet, and the [quickstart](quickstart.md) adds the first one.

### Seeing your changes

:::rust
`laravel dev` builds your application again after each change. With `APP_DEBUG=true`, an open page of the panel reloads when the new build is running.
:::

:::go
`laravel dev` builds your application again after each change. With `APP_DEBUG=true`, an open page of the panel reloads when the new build is running.
:::

:::php
Start your application with `composer run dev` instead, which runs Vite too. With `APP_DEBUG=true`, Vite reloads an open page of the panel when one of your files changes. Laravel's plugin watches your views, routes and translations. Add `app`, which holds your panel:

```js {title="vite.config.js"}
import laravel, { refreshPaths } from 'laravel-vite-plugin';

export default defineConfig({
    plugins: [
        laravel({
            input: ['resources/css/app.css', 'resources/js/app.js'],
            refresh: [...refreshPaths, 'app/**'],
        }),
    ],
});
```
:::

If you have typed into a form, the browser asks before it reloads the page.

## Setting up your editor

Your editor can show a mistake as you type, such as a column that your model doesn't have.

:::rust
Use an editor with [rust-analyzer](https://rust-analyzer.github.io). It needs nothing else, because each column is a constant of your model.
:::

:::go
Use an editor with [gopls](https://go.dev/gopls/), such as VS Code with the Go extension. It needs nothing else, because each column is a field of your model.
:::

:::php
[PHPStan](https://phpstan.org) finds these mistakes. Install [Larastan](https://github.com/larastan/larastan) with Composer, and run the installer again. It writes a `phpstan.neon` that knows Halogen. If your application has one, as Laravel's starter kits do, the installer keeps it and tells you what to add:

```neon title="phpstan.neon"
includes:
    - vendor/larastan/larastan/extension.neon
    - vendor/halogen/halogen/extension.neon

parameters:
    level: 5
    parseModelCastsMethod: true
```

With `phpstan/extension-installer`, PHPStan finds both extensions by itself, so leave them out of `includes`.

- **PhpStorm** finds PHPStan in `vendor/bin`. Its settings are under **PHP**, **Quality Tools**, **PHPStan**.
- **VS Code** needs an extension that runs PHPStan, such as [phpstan-vscode](https://github.com/SanderRonde/phpstan-vscode).
:::

## Choosing who may open the panel

The installer writes a rule that lets users in only while you develop and test:

::include[../../rust/examples/shop/docs/getting-started/src/installation.rs#getting-started/installation/4]{meta='title="src/policies/admin.rs"'}

::include[../../go/examples/shop/docs/getting-started/installation/admin/panel.go#getting-started/installation/4]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Installation/Generated/AdminPanelProvider.php#getting-started/installation/4]{meta='title="app/Providers/AdminPanelProvider.php"'}

:::rust
The rule also asks for a verified email if your `User` has an `email_verified_at` column.
:::

Before you deploy, replace it with a rule of your own. For example, you may admit only the users with an admin role:

::include[../../rust/examples/shop/docs/getting-started/src/installation.rs#getting-started/installation/5]{meta='title="src/policies/admin.rs"'}

::include[../../go/examples/shop/docs/getting-started/installation/policies/admin.go#getting-started/installation/5]{meta='title="policies/admin.go"'}

::include[../../php/examples/shop/docs/app/Installation/AdminPanelProvider.php#getting-started/installation/5]{meta='title="app/Providers/AdminPanelProvider.php"'}

:::go
Then pass it to the panel, as in `halogen.NewPanel("admin", policies.ViewPanel)`.
:::

You may read more about this rule in [Users](../users/index.md).

## Fixing a problem [#development]

This command checks your panel, your database and your settings:

:::rust
```sh
laravel halogen:doctor
```
:::

:::go
```sh
laravel halogen:doctor
```
:::

:::php
```sh
php artisan halogen:doctor
```
:::

It names each problem and what to change. [Health Checks](../production/health-checks.md) explains the findings.

- :rust[**The application doesn't start.**]:go[**The application doesn't start.**]:php[**The panel shows an error.**] :rust[Halogen checks the panel at boot and prints every problem it finds, with what to change. [Error Messages](../reference/error-messages.md) shows how to read them.]:go[Halogen checks the panel at boot and prints every problem it finds, with what to change. [Error Messages](../reference/error-messages.md) shows how to read them.]:php[While `APP_DEBUG` is on, Halogen checks the panel on each request and lists every problem it finds, with what to change. [Error Messages](../reference/error-messages.md) shows how to read them.]
- **You can't sign in.** Check that `APP_ENV` is `local`:rust[, that the user's email is verified] and that the panel's rule admits the user. If the login page comes back without a message, the address starts with `http` while `SESSION_SECURE_COOKIE` is `true`, and the browser refuses the cookie. If nobody knows the password, [set another one](../users/password-reset.md#from-the-server).
- **A record answers `404`.** Check the key in the address. If your panel has [tenants](../users/tenancy.md), check that the record belongs to the current one.
- **Search fails on PostgreSQL.** Install the `unaccent` extension, as [Databases](../reference/databases.md#turning-on-accents-in-postgresql) shows.
- **A resource doesn't show in the sidebar.** Check that :rust[the panel [registers it](../panels/index.md#adding-pages-to-a-panel), and that the `view_any` method]:go[the panel [registers it](../panels/index.md#adding-pages-to-a-panel), and that `ViewAny`]:php[the `viewAny` method] of its policy lets the user in. The policy that Halogen generates refuses everyone.
- **Your own theme or script looks out of date.** Build it again after you change its source.

:::rust
If a generator can't find your files, check that each module is exported from the root of your library.
:::

:::go
If a generator can't find your model, check that `models` exports it. Without the Laravel CLI, run a command through Go, as in `go run . migrate`.
:::

While you develop, you may set `APP_DEBUG=true` to see an error in full. Leave it off in production.

## Removing Halogen [#removing-halogen]

To uninstall Halogen, you remove the panel. Your models, their tables and your policies are plain Laravel, and stay as they are. The history of your records goes with the panel, so first [back up](../production/deployment.md#backing-up) your database. If you have to keep the activity log, export it too.

Then delete what Halogen and you added for the panel:

:::rust
1. The panel in `src/admin`, its line in `src/app.rs`, its tests in `tests/admin`, and the command that creates users. The compiler then finds what is left, such as `halogen::HasLabel` on an enum.
2. The models of the [panel's tables](#dropping-the-tables), such as your `ActivityEntry`.
3. The crates, with your plugins:

```sh
cargo remove halogen halogen-{renderer}
```
:::

:::go
1. The panel in `admin`, and in `bootstrap/app.go` the lines with `admin.Panel()` and `console.New`. The compiler then finds what is left, such as a method of an enum that returns `schema.Color`.
2. The module. This command removes Halogen and your plugins once nothing imports them:

```sh
go mod tidy
```
:::

:::php
1. The provider in `app/Providers`, its line in `bootstrap/providers.php`, its test, and the resources in `app/Admin`.
2. Every other use of `Halogen\` in `app`, such as a color of an enum. Search for it before you remove the package.
3. The folders that start with `halogen-` in `public/vendor`.
4. The package, with your plugins:

```sh
composer remove halogen/halogen
```
:::

In every language, also remove the `@halogenhq` packages from your `package.json`, your theme and components for the panel, and Halogen's skill in `.agents/skills`.

The files that users uploaded stay on their disk, because your records still name them.

### Dropping the tables

Write a migration that drops the tables of the features you turned on:

| Feature | Tables |
|---|---|
| Activity log | :rust[`activity_log`]:go[`activity_log`]:php[`halogen_activity_log`] |
| Saved views | :rust[`saved_views`]:go[`saved_views`]:php[`halogen_saved_views`] |
| Dashboard layouts | :rust[`dashboard_layouts`]:go[`dashboard_layouts`]:php[`halogen_dashboard_layouts`] |
| Imports | :rust[`imported_rows`]:go[`imported_rows`]:php[`halogen_import_rows`] |
| Discussions | `halogen_discussion_mutes`, `halogen_discussion_messages` |
| Shared drafts | `halogen_collaboration_drafts` |
| Assistant | `halogen_screens`, `halogen_conversation_tokens`, `halogen_conversation_messages`, `halogen_conversations` |
| Access tokens | `halogen_access_tokens` |
| Connected apps | :rust[`halogen_oauth_tokens`, `halogen_oauth_authorization_codes`]:go[`halogen_oauth_tokens`, `halogen_oauth_authorization_codes`]:php[`halogen_oauth_tokens`, `halogen_oauth_codes`], `halogen_oauth_consents`, `halogen_oauth_identities`, `halogen_oauth_clients` |

Drop them in this order, since a message belongs to a conversation and a token to an app. Drop `notifications` too, if only the panel uses it.

Look at any other table before you drop it, even if its name starts with `halogen_`. It may belong to a plugin and hold data that your application needs. The Settings plugin, for example, keeps your application's settings in `halogen_settings`.
