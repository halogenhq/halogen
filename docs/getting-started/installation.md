---
title: Installation
description: Install Halogen and its renderer, configure panel access, create a user and log in to a Laravel for Rust application.
type: how-to
related:
  - getting-started/quickstart
  - users-and-access/panel-access
  - reference/commands
  - reference/cargo-features
  - tutorial/set-up
---

Install a panel at `/admin` in a Laravel for Rust application and create a user who can enter it.

Before you start: create an application with the [Laravel for Rust installation guide](https://laravel.com/rust/docs/0.x/installation.md) and configure its database. For a walkthrough using Shop, follow [Set up the shop](../tutorial/set-up.md).

## Check the requirements

Use Laravel for Rust 0.3 with Rust 1.99 or later. Enable your application's database driver: `database-postgres`, `database-mysql` or `database-sqlite`. Halogen supports PostgreSQL, MySQL, MariaDB and SQLite. On PostgreSQL, install the `unaccent` extension for table search; [Search a table](../tables/search.md) shows the migration.

The installer expects the starter application's `app` library, `User` model in `src/models/user.rs`, and session authentication in `src/app.rs`. Its generators format the files they write with rustfmt, installed through `rustup component add rustfmt`.

The starter application's `laravel dev` runs Vite and needs Node. `laravel serve` runs the Rust server alone. Halogen's renderer supplies prebuilt panel assets; Node is needed when you build a [Write a custom theme](../extending/themes.md) or [Write a component for every renderer](../extending/custom-elements.md).

## Add the crates

```shell
cargo add halogen halogen-react
```

`halogen` provides the Rust declarations and HTTP layer. `halogen-react` draws the schema in the browser and embeds its assets in your binary. Keep both crates on the same Halogen release.

Halogen enables Laravel for Rust's `database` feature without selecting a driver. Your application's driver completes it, following the framework's [packages guide](https://laravel.com/rust/docs/0.x/packages.md).

Before 1.0, Halogen minor releases may change public APIs. A requirement such as `"0.1"` stays within that minor release. Read the [Upgrade guide](../project/upgrade/index.md) when raising it, then update both crates with `cargo update -p halogen -p halogen-react`.

Excel support, custom components, generators and passkeys are enabled by default. Search-engine integration is opt-in. [Cargo features](../reference/cargo-features.md) lists the flags and dependencies.

## Register Halogen's commands

Add this provider to the existing builder in `src/app.rs`. Its renderer type tells the installer which renderer to put on the panel:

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

Keep your application's migrations, authentication, routes and middleware. The snippet shows the provider registration in context, rather than a replacement for those declarations.

The panel registers these commands itself after installation, so this separate provider is optional once the panel exists. `halogen:doctor` and `halogen:prune` require a registered panel.

## Install the panel

```shell
laravel halogen:install
```

The installer writes the panel in `src/admin/mod.rs`, a dashboard without widgets in `src/admin/dashboard.rs`, and an empty resources module. It also writes:

- `src/policies/admin.rs`, with the panel access rule, exported through `src/policies/mod.rs`;
- declarations for `admin` and `policies` in `src/lib.rs`, and `providers.add(admin::panel());` in `src/app.rs`;
- `tests/panel_boots.rs`, which checks the panel's configuration;
- `src/console/make_halogen_user.rs`, your application's command for creating a panel user through its own `User` model.

Existing files are preserved. Where it can, the installer adds module declarations and provider registration, then formats the files. Where it can't make an edit safely, it prints the code for you to insert. Rerunning an option leaves its existing models and migrations intact.

Choose storage and agent support with these options:

| Option | What it scaffolds | Configuration guide |
|---|---|---|
| `--notifications` | Database notification model and migration | [Database notifications](../notifications/database.md) |
| `--saved-views` | Saved-view model and migration | [Save and share views](../tables/saved-views.md) |
| `--activity-log` | Activity-entry model and migration | [Keep an activity log](../realtime-and-collaboration/activity-log.md) |
| `--discussions` | Discussion-message model and migration | [Discuss records and pages](../realtime-and-collaboration/discussions.md) |
| `--collaboration` | Collaborative-draft model and migration | [Write rich text together](../realtime-and-collaboration/collaborative-editing.md) |
| `--ai` | Personal access token and OAuth storage models and migrations | [Give AI clients access](../ai-and-apis/access.md) |
| `--agents` | `.agents/skills/halogen/SKILL.md` | [Building with coding agents](coding-agents.md) |

Storage options print the panel configuration to add. User keys follow your `User::id` type. Notifications and saved views cascade when their user is deleted; activity entries and discussion messages keep their history with a nullable user key. Collaborative drafts belong to a record field rather than a user.

## Choose who may enter

The installer supplies this access policy when `User` has `email_verified_at`:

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

It admits verified users only under `APP_ENV=local` or `testing`. Without that column, the generated rule checks the environment alone. In either case, it refuses everyone in production until you define your application's rule.

For a user with Shop's `Role` column from [Set up the shop](../tutorial/set-up.md#every-user-has-a-role), an admin-only rule is:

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

Panel access decides who enters. Resource policies decide what each admitted user can do with records. [Decide who may use a panel](../users-and-access/panel-access.md) explains those boundaries.

## Create a user

```shell
laravel migrate
laravel make:halogen-user --name "Olivia Martin" --email admin@example.com --verified
```

The migration must run before the command queries users. The command prompts for missing values and hides password input. `--password` supplies it without a prompt. Email must be valid and unique; the password must pass the application's password rule, whose default minimum is eight characters.

`--name` is available when `User` has a name column; `--verified` requires `email_verified_at`. If another required column needs a value, the installer names it and prints command code for you to complete. You can instead seed the team, as [Set up the shop](../tutorial/set-up.md#the-team-can-log-in) does.

## Log in

```shell
laravel dev
```

Open `/admin` at the printed address. It redirects to `/admin/login`; a successful login opens the dashboard. Continue with the [Quickstart](quickstart.md) to add a products resource.

## Troubleshooting

### The login page says the credentials don't match

“These credentials do not match our records.” can mean the password is wrong or the panel's access rule refuses the user. Check `AdminPolicy::view_panel`. With the generated rule, also check `APP_ENV` and `email_verified_at`.

### Nobody can log in outside development

The generated policy closes the panel outside local development and tests. Set your application's access rule under [Choose who may enter](#choose-who-may-enter).

### The app refuses to start: no renderer draws its pages

```text
no renderer draws its pages: choose one with `.renderer::<R>()`, where `R` is the type that a renderer crate exports
```

Add `.renderer::<halogen_react::React>()` to the panel and include `halogen-react` in your dependencies.

### The renderer was built for another schema version

A version mismatch reports the renderer's schema version and the panel's expected version, for example:

```text
the renderer `react` (React) was built for schema version 2, but this Halogen's is version 1: update it to a release built for version 1
```

Set `halogen` and `halogen-react` to the same release and update them together.

### A resource doesn't compile: no `halogen::columns!` line

```text
`Product` has no `halogen::columns!` line, so Halogen's builders can't reach its columns
```

Add `halogen::columns!(Product);` beneath the model declaration.

### A list's search fails on PostgreSQL

“function unaccent(text) does not exist” means the database lacks the search extension. Run the `unaccent` migration described in the table-search guide above.

### A generator can't find a model

“There's no `#[model] struct Product` in the modules of src/lib.rs” means the generator can't reach the model through module declarations. Declare its module or supply its file with `--path`.

## See also

- How-to: [Create a resource](../resources/create-a-resource.md)
- How-to: [Smoke-test every resource](../testing/smoke-tests.md)
- Reference: [Console commands](../reference/commands.md)
- Concept: [Authorization](../core-concepts/authorization.md)
