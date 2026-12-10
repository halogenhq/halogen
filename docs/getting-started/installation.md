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

Install Halogen at `/admin` in a Laravel for Rust application, then create a user who can enter the panel.

Before you start: create an application with the [Laravel for Rust installation guide](https://laravel.com/rust/docs/0.x/installation.md) and configure its database. For a Shop walkthrough, follow [Set up the shop](../tutorial/set-up.md).

## Check the requirements

Use these minimum toolchain and framework requirements:

```toml {title="Cargo.toml"}
[package]
rust-version = "1.99"

[dependencies]
laravel-rust = { version = "0.3", features = ["database-postgres"] }
```

Select your application's database driver: `database-postgres`, `database-mysql` or `database-sqlite`. Halogen supports PostgreSQL, MySQL, MariaDB and SQLite. PostgreSQL table search needs the `unaccent` extension; [Search a table](../tables/search.md) shows its migration.

The installer expects the starter application's `app` library, `User` model in `src/models/user.rs`, and session authentication in `src/app.rs`. Generators format their output with rustfmt; install it with `rustup component add rustfmt`.

The starter application's `laravel dev` runs Vite and needs Node. `laravel serve` runs the Rust server alone. Halogen's renderer provides prebuilt panel assets. Node is needed when you [Write a custom theme](../extending/themes.md) or [Write a component for every renderer](../extending/custom-elements.md).

## Add the crates

```shell
cargo add halogen halogen-react
```

`halogen` provides Rust declarations and the HTTP layer. `halogen-react` draws the schema and embeds browser assets in your binary. Keep both crates on the same release.

Halogen enables Laravel for Rust's `database` feature without selecting a driver. The application's driver completes it, following the framework's [packages guide](https://laravel.com/rust/docs/0.x/packages.md).

Before 1.0, minor releases may change public APIs. Pin a minor line through Cargo requirements:

```toml {title="Cargo.toml"}
[dependencies]
halogen = "0.2"
halogen-react = "0.2"
```

Read the [Upgrade guide](../project/upgrade/index.md) when raising those requirements, then run `cargo update -p halogen -p halogen-react`.

Excel support, custom components, generators and passkeys are enabled by default. Search-engine integration is opt-in. [Cargo features](../reference/cargo-features.md) lists the flags and dependencies.

## Register Halogen's commands

Add this provider inside the application's existing builder in `src/app.rs`. Its renderer type tells the installer which renderer to put on the panel:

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

Retain existing migrations, authentication, routes and middleware while adding the provider. The panel registers these commands itself after installation, so the separate provider is optional once the panel exists. `halogen:doctor` and `halogen:prune` require a registered panel.

## Install the panel

```shell
laravel halogen:install
```

The installer writes the panel in `src/admin/mod.rs`, a dashboard without widgets in `src/admin/dashboard.rs`, and an empty resources module. It also writes:

- `src/policies/admin.rs`, with the panel access rule, exported through `src/policies/mod.rs`;
- declarations for `admin` and `policies` in `src/lib.rs`, and `providers.add(admin::panel());` in `src/app.rs`;
- `tests/panel_boots.rs`, which checks panel configuration;
- `src/console/make_halogen_user.rs`, an application command that creates panel users through its `User` model.

Existing files are preserved. The installer adds module declarations and provider registration where it can, then formats the files. When it can't make an edit safely, it prints code for you to insert. Rerunning an option preserves its existing models and migrations.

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

Storage options print the panel configuration to add. User keys follow `User::id`'s type. Notifications and saved views cascade when their user is deleted. Activity entries and discussion messages retain history with a nullable user key. Collaborative drafts belong to a record field rather than a user.

## Choose who may enter

When `User` has `email_verified_at`, the installer supplies this policy:

```rust,standalone_crate {title="src/policies/admin.rs"}
# use app::*;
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
# fn main() {}
```

It admits verified users only under `APP_ENV=local` or `testing`. Without that column, the generated rule checks the environment alone. Both forms refuse everyone in production until you define the application's rule.

For Shop's `Role` column from [Set up the shop](../tutorial/set-up.md#every-user-has-a-role), an admin-only policy is:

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

Run migrations before the command queries users. The command prompts for missing values and hides password input; `--password` supplies it without prompting. Email must be valid and unique. The password must pass the application's password rule, whose default minimum is eight characters.

`--name` requires a name column; `--verified` requires `email_verified_at`. For other required columns, the installer names them and prints command code for you to complete. You can instead seed users as [Set up the shop](../tutorial/set-up.md#the-team-can-log-in) does.

## Log in

```shell
laravel dev
```

Open `/admin` at the printed address. It redirects to `/admin/login`; successful login opens the dashboard. Continue with the [Quickstart](quickstart.md) to add a products resource.

## Troubleshooting

### The login page says the credentials don't match

“These credentials do not match our records.” can mean the password is wrong or the panel access rule refuses the user. Check `AdminPolicy::view_panel`. With the generated rule, check `APP_ENV` and `email_verified_at` too.

### Nobody can log in outside development

The generated policy closes the panel outside local development and tests. Define the application's access rule under [Choose who may enter](#choose-who-may-enter).

### The app refuses to start: no renderer draws its pages

```text
no renderer draws its pages: choose one with `.renderer::<R>()`, where `R` is the type that a renderer crate exports
```

Add `.renderer::<halogen_react::React>()` to the panel and include `halogen-react` in the application dependencies.

### The renderer was built for another schema version

A schema mismatch reports the renderer's version and the panel's expected version:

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

“function unaccent(text) does not exist” means the database lacks the search extension. Run the migration described in the table-search guide above.

### A generator can't find a model

“There's no `#[model] struct Product` in the modules of src/lib.rs” means the generator can't reach the model through module declarations. Declare its module or supply its file with `--path`.

## See also

- How-to: [Create a resource](../resources/create-a-resource.md)
- How-to: [Smoke-test every resource](../testing/smoke-tests.md)
- Reference: [Console commands](../reference/commands.md)
- Concept: [Authorization](../core-concepts/authorization.md)
