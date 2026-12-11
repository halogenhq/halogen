---
title: Install Halogen
description: Add Halogen and its renderer to a Laravel Rust application, register the panel and sign in.
type: how-to
related:
  - getting-started/development
  - getting-started/quickstart
  - concepts/request-lifecycle
  - reference/commands
prerequisites:
  - getting-started/compatibility
---

Add a panel at `/admin` to your Laravel Rust application, then create a user and sign in. Before you start, check the [supported toolchain](compatibility.md), configure a database driver and set up a user model with authentication.

## Add the dependencies and command provider

Install Halogen and its renderer:

```shell
cargo add halogen halogen-react
```

Add the command provider to your existing application builder in `src/app.rs`. Keep your migrations, authentication, routing and middleware configuration:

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

The provider makes the installer available before you register a panel. Once registered, the panel supplies its own commands and renderer. Keep your application's database driver feature enabled; Halogen supplies database support without choosing a driver.

## Generate the panel

Run the installer from your application:

```shell
laravel halogen:install
```

The installer writes the panel module, dashboard, access policy and boot test. It adds module declarations and registers the panel where it can edit the source safely. Follow its printed instructions for any registration you need to finish yourself.

In an interactive terminal, the installer then asks whether to star `halogenhq/halogen` on GitHub, when the GitHub CLI `gh` is signed in and you haven't starred the repository yet. Enter means Yes. A No is kept in `~/.halogen/declined-stars` and isn't asked again, and with `-n` or piped input nothing is asked.

Keep `providers.add(admin::panel());` in your application configuration and remove the temporary `HalogenServiceProvider` registration. The generated panel selects its renderer with `.renderer::<halogen_react::React>()`.

Choose installer options for the storage and support your panel needs:

| Installer option | Storage or support supplied |
|---|---|
| `--notifications` | Database notification model and migration |
| `--saved-views` | Saved-view model and migration |
| `--activity-log` | Activity-entry model and migration |
| `--discussions` | Discussion-message model and migration |
| `--collaboration` | Collaborative-draft model and migration |
| `--ai` | Personal-token and OAuth storage |
| `--agents` | Agent skill in `.agents/skills/halogen/SKILL.md` |

Each storage option prints the corresponding panel configuration to add. The [command reference](../reference/commands.md) lists all options.

## Define panel entry

When your user model has `email_verified_at`, the generated policy admits verified users in local development and tests:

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

Without `email_verified_at`, the generated rule checks only the environment. Both forms refuse production entry until you define your application's access rule. For users with Shop's `Role`, you can admit admins with this policy:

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

Panel access decides who may enter. Resource policies decide what admitted users may read and change. Follow [Decide who may use a panel](../users-and-access/panel-access.md) to configure access for your accounts.

## Create a user and sign in

Run migrations before creating a user:

```shell
laravel migrate
laravel make:halogen-user --name "Olivia Martin" --email admin@example.com --verified
```

The command prompts for a password and any omitted values. The `--verified` flag requires an `email_verified_at` column. If your user model has other required columns, complete the application command or supply a seeder. The installer reports those columns; Shop uses a team seeder to supply its required role.

Start the application:

```shell
laravel dev
```

Open `/admin` at the address printed during startup. Guests reach `/admin/login`, and successful authentication opens the dashboard. Follow [Build your first resource](quickstart.md) to add records to manage.

## Troubleshooting

### Credentials are refused

A wrong password and a panel access denial can produce the same credentials message. Check the environment, email verification and `AdminPolicy::view_panel` before changing the password.

### The renderer is missing

A panel without a renderer reports:

```text
no renderer draws its pages: choose one with `.renderer::<R>()`, where `R` is the type that a renderer crate exports
```

Add the renderer crate and select its exported type on the panel. If the error names a schema-version mismatch, use compatible Halogen and renderer releases.

### A generator cannot find the model

Declare the model's module from your application's library root, or pass its path through the generator's supported option. A struct in an undeclared file isn't reachable application source.

## See also

- How-to: [Run and develop a panel](development.md)
- Explanation: [How a panel handles a request](../concepts/request-lifecycle.md)
- Reference: [Console commands](../reference/commands.md)
- Testing: [Smoke-test resources](../testing/smoke-tests.md)
