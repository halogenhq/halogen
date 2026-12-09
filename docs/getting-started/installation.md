---
title: Installation
description: Add Halogen and its React renderer to a Laravel for Rust app, install the panel, choose who may enter, create a user and log in.
type: how-to
related:
  - getting-started/quickstart
  - users-and-access/panel-access
  - reference/commands
  - reference/cargo-features
  - tutorial/set-up
---

Add a panel at `/admin` to a Laravel for Rust application, and log in to it.

Before you start: you need a Laravel for Rust application, as `laravel new` creates it in the [Laravel for Rust installation guide](https://laravel.com/rust/docs/0.x/installation.md), with its database configured. The tutorial's [Set up the shop](../tutorial/set-up.md) walks through the same steps for Shop.

## Check the requirements

- **Laravel for Rust** 0.3.0 or later, below 0.4: `laravel-rust` with the feature of your database, `database-postgres`, `database-mysql` or `database-sqlite`. Halogen is tested on PostgreSQL, MySQL, MariaDB and SQLite. The starter app has a library crate named `app`, a `User` model in `src/models/user.rs` and session authentication in `src/app.rs`, which the installer builds on.
- **Rust 1.99** or later, the version Laravel for Rust needs, and rustfmt for the code that Halogen's generators write. Install it with `rustup component add rustfmt`.
- **PostgreSQL's `unaccent` extension**, on PostgreSQL. A list's search uses it to match text whatever its accents. A migration creates it, as [Search a table](../tables/search.md) shows.
- **Node for the application's frontend.** The starter app's `laravel dev` starts Vite alongside the Rust server and needs Node. The panel's assets come prebuilt inside its renderer crate. Use `laravel serve` to run the Rust server alone. Node also builds themes and TypeScript components of your own; see [Write a custom theme](../extending/themes.md) and [Write a component for every renderer](../extending/custom-elements.md).

## Add the crates

A panel takes two crates: `halogen`, in which your Rust code describes the panel and which serves it, and a renderer, which draws it in the browser. Halogen's renderer is `halogen-react`, which embeds its React bundle in the crate, so your application's binary serves it.

```shell
cargo add halogen halogen-react
```

`halogen` enables Laravel for Rust's `database` feature and names no driver: the driver feature your application enables completes it, as the framework's [packages guide](https://laravel.com/rust/docs/0.x/packages.md) describes.

Before 1.0, a minor release may change Halogen's public API. A requirement such as `"0.1"` keeps your application on its minor release until you raise it, and the [Upgrade guide](../project/upgrade/index.md) lists what each minor release asks of you. `halogen` and `halogen-react` share one version; upgrade them together, as `cargo update -p halogen -p halogen-react` does.

The `halogen` crate's features that bring dependencies of their own, Excel files, custom components, the generators and passkeys, are on by default, and the search-engine search mode is off. [Cargo features](../reference/cargo-features.md) lists each.

## Register Halogen's commands

Add `HalogenServiceProvider` to `src/app.rs`, in a `with_providers` call at the end of `configure`'s builder. It registers Halogen's console commands and nothing else, and its type parameter names the renderer that `halogen:install` writes the panel for:

```rust,standalone_crate {title="src/app.rs"}
use laravel::Application;
use laravel::foundation::ApplicationBuilder;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        // Keep the existing migrations, authentication, routing and middleware.
        .with_providers(|providers| {
            providers.add(halogen::HalogenServiceProvider::<halogen_react::React>::new());
        })
}
# fn main() {}
```

A registered panel registers the same commands with its own renderer, so once the panel exists the provider is optional. Two commands come only with a panel: `halogen:prune`, which deletes the panel's stale files, and `halogen:doctor`, which checks the panel against its database.

## Install the panel

```shell
laravel halogen:install
```

The installer writes:

- the panel in `src/admin/mod.rs`, drawn by the provider's renderer, with a home dashboard without widgets in `src/admin/dashboard.rs` and an empty `src/admin/resources/mod.rs`;
- `AdminPolicy`, the rule of who may enter, in `src/policies/admin.rs`, exported from `src/policies/mod.rs`;
- the `admin` and `policies` modules in `src/lib.rs`, and the panel's registration in `src/app.rs`, `providers.add(admin::panel());`;
- `tests/panel_boots.rs`, which runs the panel's boot check under `cargo test`, as [Smoke-test every resource](../testing/smoke-tests.md) describes;
- your application's own `make:halogen-user` command, in `src/console/make_halogen_user.rs`, which creates users through your `User` model, so that Halogen itself names no database driver.

It edits existing files in place: each module declaration goes to its sorted place, and rustfmt formats every file it writes. It never overwrites a file that exists, so a second run changes nothing, and it prints any edit it can't make safely, for you to make by hand.

These options write more:

| Option | Writes |
|---|---|
| `--notifications` | The model and migration of the users' notifications, and prints the line that turns them on in the panel: [Database notifications](../notifications/database.md) |
| `--saved-views` | The model and migration of the users' saved views, and prints the line that gives every list its Views menu: [Save and share views](../tables/saved-views.md) |
| `--activity-log` | The model and migration of the panel's activity log, and prints the line that keeps it: [Keep an activity log](../realtime-and-collaboration/activity-log.md) |
| `--discussions` | The model and migration of the discussions of records and pages, and prints the line that keeps them, after the database notifications they notify through: [Discuss records and pages](../realtime-and-collaboration/discussions.md) |
| `--collaboration` | The model and migration of the collaborative fields' drafts, and prints the line that keeps them: [Write rich text together](../realtime-and-collaboration/collaborative-editing.md) |
| `--agents` | The `halogen` skill for coding agents: [Building with coding agents](coding-agents.md) |

Each model's `user_id` takes the type of `User`'s key, as a foreign key that cascades on delete. A later run with the same option leaves the model and the migration as they are.

## Choose who may enter

The panel admits only the users its access rule allows. The rule is a policy method that `Panel::new` takes, and the installer writes this one:

```rust,standalone_crate {title="src/policies/admin.rs"}
# use app::*;
use laravel::auth::policy;
use laravel::config::app::Environment;

use crate::models::User;

pub struct AdminPolicy;

/// Lets users with a verified email address into the panel, in local development and in
/// tests only. Replace it with your own rule, such as an `is_admin` column.
#[policy]
impl AdminPolicy {
    pub fn view_panel(user: &User) -> bool {
        matches!(
            laravel::config().app.env,
            Environment::Local | Environment::Testing
        ) && user.email_verified_at.is_some()
    }
}
# fn main() {}
```

It admits a user whose email is verified while `APP_ENV` is `local` or `testing`, and nobody in any other environment, so a panel you haven't configured stays closed in production. For a `User` without `email_verified_at`, it checks the environment alone. Replace it before you deploy with your application's access rule. For a `User` with the `Role` column from [Set up the shop](../tutorial/set-up.md#every-user-has-a-role), an admin-only rule is:

```rust,standalone_crate {title="src/policies/admin.rs"}
# use app::*;
use laravel::auth::policy;

use crate::models::{Role, User};

pub struct AdminPolicy;

#[policy]
impl AdminPolicy {
    pub fn view_panel(user: &User) -> bool {
        user.role == Role::Admin
    }
}
# fn main() {}
```

The rule decides who enters; each resource's policy then decides what they may do there. [Decide who may use a panel](../users-and-access/panel-access.md) covers both.

## Create a user

Create the database tables before the command checks email uniqueness and inserts the user:

```shell
laravel migrate
laravel make:halogen-user --name "Olivia Martin" --email admin@example.com --verified
```

The command asks for every value that no flag gives, and reads the password without showing it unless `--password` passes it. It validates the input before it creates the user: the email must be an address that no other user has, and the password must pass your application's password rule, at least 8 characters unless you configure it otherwise. A rule that fails prints its message, such as "The email has already been taken.", and the command exits with an error. `--name` exists when `User` has a `name` column, and `--verified`, which marks the email as verified, when it has `email_verified_at`.

When `User` has a required column that the command can't fill, such as a role, the installer prints the command's code for you to finish instead of writing it, and names the column. A seeder works as well, as [Set up the shop](../tutorial/set-up.md#the-team-can-log-in) seeds Shop's team.

## Log in

```shell
laravel dev
```

Open `/admin` at the address that `laravel dev` prints. The panel sends you to its login page at `/admin/login`. Log in with the user you created, and the panel opens on its dashboard.

The renderer's crate serves the panel's scripts and styles, so the panel needs no frontend build: `laravel serve` runs your application without Vite. A panel with a theme of its own is the exception, since the theme compiles into `public/` before the server starts.

Next, give a model its pages: the [Quickstart](quickstart.md) builds a products resource in 15 minutes.

## Troubleshooting

### The login page says the credentials don't match

"These credentials do not match our records." although the password is right: the access rule refuses the user. The login page answers a refused user as it answers a wrong password, so it reveals nothing about who has an account. Check `AdminPolicy::view_panel`, and with the installer's rule, `APP_ENV` and the user's `email_verified_at`.

### Nobody can log in outside development

The installer's rule admits users only while `APP_ENV` is `local` or `testing`. Replace it in `src/policies/admin.rs`, as [Choose who may enter](#choose-who-may-enter) shows.

### The app refuses to start: no renderer draws its pages

```text
no renderer draws its pages: choose one with `.renderer::<R>()`, where `R` is the type that a renderer crate exports
```

The panel has no `.renderer::<React>()`. Add it, with `halogen-react` in your dependencies.

### The renderer was built for another schema version

For example, a renderer built for schema version 2 used with Halogen's schema version 1 reports:

```text
the renderer `react` (React) was built for schema version 2, but this Halogen's is version 1: update it to a release built for version 1
```

`halogen` and `halogen-react` disagree on the schema version. Check both requirements in `Cargo.toml`, set them to the same Halogen release, then run `cargo update -p halogen -p halogen-react`.

### A resource doesn't compile: no `halogen::columns!` line

```text
`Product` has no `halogen::columns!` line, so Halogen's builders can't reach its columns
```

Add `halogen::columns!(Product);` under the model.

### A list's search fails on PostgreSQL

"function unaccent(text) does not exist": the database lacks the `unaccent` extension. Create it in a migration, as [Search a table](../tables/search.md) shows.

### A generator can't find a model

"There's no `#[model] struct Product` in the modules of src/lib.rs": no `mod` declaration leads to the model's file. Declare its module, or point to the file with `--path`.

## See also

- Tutorial: [Set up the shop](../tutorial/set-up.md)
- How-to: [Create a resource](../resources/create-a-resource.md)
- Reference: [Console commands](../reference/commands.md)
- Reference: [Cargo features](../reference/cargo-features.md)
- Concept: [Authorization](../core-concepts/authorization.md)
