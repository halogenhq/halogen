# Installation

Add Halogen to your application, create a user and sign in to your panel.

## Introduction

You install Halogen in an existing Laravel Rust application that has a `User` model and a database. An application from `laravel new` has both, and runs on the version of Laravel that Halogen needs.

The installer writes the panel for you, and the panel's frontend is already built. Run every command on this page from the root of your application.

## Requirements

Halogen runs on macOS, Linux and Windows. Halogen 0.10 needs:

- Rust 1.99 or later
- A C compiler, for the TLS dependencies
- `laravel-rust` 0.7, with the feature of your [database](../reference/databases.md)
- PostgreSQL, MySQL, MariaDB or SQLite

The database features are `database-postgres`, `database-mysql` for MySQL and MariaDB, and `database-sqlite`. Set `DB_CONNECTION` and `DATABASE_URL` to match.

Each Halogen minor supports one Laravel minor, so stay on Laravel 0.7 while you use Halogen 0.10. The [support policy](../prologue/support-policy.md) lists the versions that go together.

You don't need Node to run a panel. You need Node 26 or later only if you build frontend code of your own, or [render pages on the server](../production/performance.md#server-rendering).

In production, serve the panel over HTTPS. The panel encrypts the pages that the browser keeps in its history, and browsers only allow that on HTTPS and on `localhost`.

## Choosing a renderer

A renderer is the package that draws your panel in the browser. Halogen has one for React, one for Vue and one for Svelte. All three draw the same panel, so your team won't see a difference.

The choice matters when you write [components](../customization/custom-components.md) or [pages](../panels/custom-pages.md#custom-pages) of your own, because you write them in the renderer's framework. Choose the one that you already know. If you don't plan to write any, choose the one you like.

This table shows how your panel names each one:

| Renderer | Crate | In the panel |
|---|---|---|
| React | `halogen-react` | `.renderer::<React>()` |
| Vue | `halogen-vue` | `.renderer::<Vue>()` |
| Svelte | `halogen-svelte` | `.renderer::<Svelte>()` |

The installer writes this line for you. The samples in these docs use React, so keep your own line when you copy a whole panel.

You may change the renderer later. You then write again only the components and pages that you drew yourself.

## Installing Halogen

Add Halogen and the crate of your renderer:

```sh tab="React" tab-group="renderer"
cargo add halogen@0.10 halogen-react@0.10
```

```sh tab="Svelte" tab-group="renderer"
cargo add halogen@0.10 halogen-svelte@0.10
```

```sh tab="Vue" tab-group="renderer"
cargo add halogen@0.10 halogen-vue@0.10
```

Next, register the provider that adds Halogen's commands. It takes the type of your renderer, which is `halogen_react::React`, `halogen_vue::Vue` or `halogen_svelte::Svelte`. The installer writes the same one into your panel. Keep your other providers beside it:

```rs title="src/app.rs"
use laravel::Application;
use laravel::foundation::ApplicationBuilder;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        // Keep the existing migrations, authentication, routing and middleware.
        .with_providers(|providers| {
            providers
                .add(halogen::HalogenServiceProvider::<halogen_react::React>::new());
        })
}
```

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

If the `gh` tool is signed in, the installer may ask you to star the repository. Press Enter to decline, and it won't ask again.

### Installing optional features

Some features keep their data in your database. Pass their flags to the installer, and it writes the migrations they need:

```sh
laravel halogen:install --notifications --saved-views
```

Then run `laravel migrate`, and add the lines that the installer prints to your panel.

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

The installer writes the `make:halogen-user` command to match your `User`. It takes your enums as options, such as `--role`, and booleans such as `--is-admin`. If the model has another required column, the installer prints the code for you to finish instead.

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

Leave out `--name` or `--verified` if your `User` has no `name` or `email_verified_at` column.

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

Use an editor with [rust-analyzer](https://rust-analyzer.github.io). It needs nothing else, because each column is a constant of your model.

## Choosing who may open the panel

The installer writes a rule that lets users in only while you develop and test:

```rs title="src/policies/admin.rs"
use laravel::auth::policy;
use laravel::config::app::Environment;

use crate::models::User;

pub struct AdminPolicy;

/// Admits verified users in local development and tests. Replace this with the
/// application's access rule before production deployment.
#[policy]
impl AdminPolicy {
    pub fn view_panel(user: &User) -> bool {
        matches!(
            laravel::config().app.env,
            Environment::Local | Environment::Testing
        ) && user.email_verified_at.is_some()
    }
}
```

The rule also asks for a verified email if your `User` has an `email_verified_at` column.

Before you deploy, replace it with a rule of your own. For example, you may admit only the users with an admin role:

```rs title="src/policies/admin.rs"
use laravel::auth::policy;

use crate::models::{Role, User};

pub struct AdminPolicy;

#[policy]
impl AdminPolicy {
    pub fn view_panel(user: &User) -> bool {
        user.role == Role::Admin
    }
}
```

You may read more about this rule in [Users](../users/index.md).

## Fixing a problem

This command checks your panel, your database and your settings:

```sh
laravel halogen:doctor
```

It names each problem and what to change. [Health Checks](../production/health-checks.md) explains the findings.

- **The application doesn't start.** Halogen checks the panel at boot and prints every problem it finds, with what to change. [Error Messages](../reference/error-messages.md) shows how to read them.
- **You can't sign in.** Check that `APP_ENV` is `local`, that the user's email is verified and that the panel's rule admits the user.
- **A record answers `404`.** Check the key in the address. If your panel has [tenants](../users/tenancy.md), check that the record belongs to the current one.
- **Search fails on PostgreSQL.** Install the `unaccent` extension, as [Databases](../reference/databases.md) shows.
- **Your own theme or script looks out of date.** Build it again after you change its source.

If a generator can't find your files, check that each module is exported from the root of your library.

While you develop, you may set `APP_DEBUG=true` to see an error in full. Leave it off in production.

## Removing Halogen

To uninstall Halogen, you remove the panel. Your models, their tables and your policies are plain Laravel, and stay as they are. The history of your records goes with the panel, so first [back up](../production/deployment.md#backing-up) your database. If you have to keep the activity log, export it too.

Then delete what Halogen and you added for the panel:

1. The panel in `src/admin`, its line in `src/app.rs`, its tests in `tests/admin`, and the command that creates users. The compiler then finds what is left, such as `halogen::HasLabel` on an enum.
2. The `halogen:prune` task in your schedule.
3. The models of the [panel's tables](#dropping-the-tables), such as your `ActivityEntry`.
4. The crates, with your plugins:

```sh tab="React" tab-group="renderer"
cargo remove halogen halogen-react
```

```sh tab="Svelte" tab-group="renderer"
cargo remove halogen halogen-svelte
```

```sh tab="Vue" tab-group="renderer"
cargo remove halogen halogen-vue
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
