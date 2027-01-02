# Installation

Add Halogen to your application, create a user and sign in to your panel.

## Introduction

You install Halogen in an existing Laravel application that has a `User` model and a database. An application from `laravel new` has both.

The installer writes the panel for you, and the panel's frontend is already built. Run every command on this page from the root of your application.

## Requirements

Halogen runs on macOS, Linux and Windows. Halogen 0.10 needs:

- PHP 8.4 or later
- Laravel 13.49 or a later 13 release
- PostgreSQL, MySQL, MariaDB or SQLite

Set the `DB_` variables of your `.env` to match your database.

Stay on Laravel 13 while you use Halogen 0.10. The [support policy](../prologue/support-policy.md) lists the versions that go together.

You don't need Node to run a panel. You need Node 26 or later only if you build frontend code of your own, or [render pages on the server](../production/performance.md#server-rendering).

In production, serve the panel over HTTPS. The panel encrypts the pages that the browser keeps in its history, and browsers only allow that on HTTPS and on `localhost`.

## Choosing a renderer

A renderer is the package that draws your panel in the browser. Halogen has one for React, one for Vue and one for Svelte. All three draw the same panel, so your team won't see a difference.

The choice matters when you write [components](../customization/custom-components.md) or [pages](../panels/custom-pages.md#custom-pages) of your own, because you write them in the renderer's framework. Choose the one that you already know. If you don't plan to write any, choose the one you like.

This table shows how your panel names each one:

| Renderer | Class | In the panel |
|---|---|---|
| React | `Halogen\React\React` | `->renderer(React::class)` |
| Vue | `Halogen\Vue\Vue` | `->renderer(Vue::class)` |
| Svelte | `Halogen\Svelte\Svelte` | `->renderer(Svelte::class)` |

The installer writes this line for you. The samples in these docs use React, so keep your own line when you copy a whole panel.

You may change the renderer later. You then write again only the components and pages that you drew yourself.

## Installing Halogen

Add Halogen with Composer:

```sh
composer require halogen/halogen
```

Then run the installer. Its `--renderer` option takes `react`, `vue` or `svelte`, and the command asks if you leave it out:

```sh tab="React" tab-group="renderer"
php artisan halogen:install --renderer=react
```

```sh tab="Svelte" tab-group="renderer"
php artisan halogen:install --renderer=svelte
```

```sh tab="Vue" tab-group="renderer"
php artisan halogen:install --renderer=vue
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

### Installing optional features

Some features keep their data in your database. Pass their flags to the installer, and it writes the migrations they need:

```sh tab="React" tab-group="renderer"
php artisan halogen:install --renderer=react --notifications --saved-views
```

```sh tab="Svelte" tab-group="renderer"
php artisan halogen:install --renderer=svelte --notifications --saved-views
```

```sh tab="Vue" tab-group="renderer"
php artisan halogen:install --renderer=vue --notifications --saved-views
```

Then run `php artisan migrate`. If you already have the panel, leave out `--renderer`. The installer doesn't change your provider. It prints the line to add to it.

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

## Creating a user

The `make:halogen-user` command creates a user. It asks for the role if your model casts it to an enum, and for booleans such as `is_admin`. You may pass any other column with `--set`, as in `--set=role=admin`.

Run your migrations and create the user you will sign in with. The command asks for a password:

```sh
php artisan migrate
php artisan make:halogen-user --name="Olivia Martin" --email=admin@example.com --verified
```

The command answers with the address where the user signs in:

```text
User [admin@example.com] created.

Log in at http://localhost:8000/admin
```

The address comes from `APP_URL` in your `.env`.

If you see "The database has no users table", run the migrations first.

Leave out `--verified` if your users table has no `email_verified_at` column.

Start your application:

```sh
php artisan serve
```

Open the address that the command printed and sign in. Your panel has no pages of its own yet, and the [quickstart](quickstart.md) adds the first one.

### Seeing your changes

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

If you have typed into a form, the browser asks before it reloads the page.

## Setting up your editor

Your editor can show a mistake as you type, such as a column that your model doesn't have.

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

## Choosing who may open the panel

The installer writes a rule that lets users in only while you develop and test:

```php title="app/Providers/AdminPanelProvider.php"
use App\Models\User;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;
use Illuminate\Support\Facades\Gate;

class AdminPanelProvider extends PanelProvider
{
    public function register(): void
    {
        // Opens the panel to every user in local development and in tests only. Replace it with your own rule, such as a role.
        $this->booting(fn () => Gate::define('open-admin', fn (User $user): bool => $this->app->environment('local', 'testing')));
    }

    public function panel(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            ->discover(app_path('Admin'));
    }
}
```

Before you deploy, replace it with a rule of your own. For example, you may admit only the users with an admin role:

```php title="app/Providers/AdminPanelProvider.php"
use App\Enums\Role;

public function register(): void
{
    $this->booting(fn () => Gate::define('open-admin', fn (User $user): bool => $user->role === Role::Admin));
}
```

You may read more about this rule in [Users](../users/index.md).

## Fixing a problem

This command checks your panel, your database and your settings:

```sh
php artisan halogen:doctor
```

It names each problem and what to change. [Health Checks](../production/health-checks.md) explains the findings.

- **The panel shows an error.** While `APP_DEBUG` is on, Halogen checks the panel on each request and lists every problem it finds, with what to change. [Error Messages](../reference/error-messages.md) shows how to read them.
- **You can't sign in.** Check that `APP_ENV` is `local` and that the panel's rule admits the user.
- **A record answers `404`.** Check the key in the address. If your panel has [tenants](../users/tenancy.md), check that the record belongs to the current one.
- **Search fails on PostgreSQL.** Install the `unaccent` extension, as [Databases](../reference/databases.md) shows.
- **A resource doesn't show in the sidebar.** Check that the `viewAny` method of its policy lets the user in. The policy that Halogen generates refuses everyone.

While you develop, you may set `APP_DEBUG=true` to see an error in full. Leave it off in production.

## Removing Halogen

To uninstall Halogen, you remove the panel. Your models, their tables and your policies are plain Laravel, and stay as they are. The history of your records goes with the panel, so first [back up](../production/deployment.md#backing-up) your database. If you have to keep the activity log, export it too.

Then delete what Halogen and you added for the panel:

1. The provider in `app/Providers`, its line in `bootstrap/providers.php`, its test, and the resources in `app/Admin`.
2. Every other use of `Halogen\` in `app`, such as a color of an enum. Search for it before you remove the package.
3. The `halogen:prune` task in `routes/console.php`, and the folders that start with `halogen-` in `public/vendor`.
4. The package, with your plugins:

```sh
composer remove halogen/halogen
```

In every language, also remove the `@halogenhq` packages from your `package.json`, your theme and components for the panel, and Halogen's skill in `.agents/skills`.

The files that users uploaded stay on their disk, because your records still name them.

### Dropping the tables

Write a migration that drops the tables of the features you turned on:

| Feature | Tables |
|---|---|
| Activity log | `halogen_activity_log` |
| Saved views | `saved_views` |
| Dashboard layouts | `dashboard_layouts` |
| Imports | `halogen_import_rows` |
| Discussions | `halogen_discussion_mutes`, `halogen_discussion_messages` |
| Shared drafts | `halogen_collaboration_drafts` |
| Assistant | `halogen_screens`, `halogen_conversation_tokens`, `halogen_conversation_messages`, `halogen_conversations` |
| Access tokens | `halogen_access_tokens` |
| Connected apps | `halogen_oauth_tokens`, `halogen_oauth_codes`, `halogen_oauth_consents`, `halogen_oauth_identities`, `halogen_oauth_clients` |

Drop them in this order, since a message belongs to a conversation and a token to an app. Drop `notifications` too, if only the panel uses it.

Look at any other table before you drop it, even if its name starts with `halogen_`. It may belong to a plugin and hold data that your application needs. The Settings plugin, for example, keeps your application's settings in `halogen_settings`.
