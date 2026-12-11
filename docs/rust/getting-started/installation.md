---
title: Install Halogen
description: Add Halogen and its renderer to a Laravel for Rust application, register the panel and sign in.
type: how-to
related:
  - getting-started/development
  - getting-started/quickstart
  - concepts/request-lifecycle
  - reference/commands
prerequisites:
  - getting-started/compatibility
---

Install Halogen into an existing Laravel for Rust application to serve a panel at `/admin`. You need the [supported toolchain](compatibility.md), a configured database driver and a user model with authentication.

## Add the dependencies and command provider

Add the panel and renderer together:

```shell
cargo add halogen halogen-react
```


In the application's existing provider registration, add the command provider. Keep its migrations, authentication and routing configuration:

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


This provider supplies Halogen's installer before a panel exists. After installation, the panel supplies its own commands and renderer. Keep the application driver feature enabled; Halogen's database capability is driver-neutral.

## Generate the panel

```shell
laravel halogen:install
```


The installer writes the panel module, dashboard, panel access policy and boot test. It declares modules and registers the panel when it can make those edits safely. Read its printed instructions for any registration it leaves to you.

Keep `providers.add(admin::panel());` in the application configuration and remove the temporary `HalogenServiceProvider` registration. The panel declaration selects `.renderer::<halogen_react::React>()`.

| Installer option | Storage or support supplied |
|---|---|
| `--notifications` | Database notification model and migration |
| `--saved-views` | Saved-view model and migration |
| `--activity-log` | Activity-entry model and migration |
| `--discussions` | Discussion-message model and migration |
| `--collaboration` | Collaborative-draft model and migration |
| `--ai` | Personal-token and OAuth storage |
| `--agents` | Agent skill in `.agents/skills/halogen/SKILL.md` |

Storage options print the corresponding panel configuration. Choose the features you need rather than adding unused tables. The [command reference](../reference/commands.md) owns the full option list.

## Define panel entry

With `email_verified_at` on the user, the generated policy requires verified email and a local or testing environment:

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


Without that column, the generated rule checks the environment alone. Both forms deny production entry until you supply the application's rule. For a Shop application whose users carry `Role`, an admin-only variant is:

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


A panel access rule controls entry. Resource policies separately control reading and changing records. Follow [panel access](../users-and-access/panel-access.md) when your accounts include people outside the team.

## Create a user and sign in

Migrate before querying the user table:

```shell
laravel migrate
laravel make:halogen-user --name "Olivia Martin" --email admin@example.com --verified
```


The command prompts for a password and omitted values. `--verified` needs an `email_verified_at` column. Additional required user columns need a completed application command or seeder; the installer reports those requirements. Shop uses a team seeder for its required role.

```shell
laravel dev
```


Open `/admin` at the address printed by development startup. A guest reaches `/admin/login`; successful authentication opens the dashboard. Continue with [Build your first resource](quickstart.md) for records to manage.

## Troubleshooting

### Credentials are refused

A wrong password and a panel access denial can produce the same credentials message. Check the configured environment, verified email and `AdminPolicy::view_panel` before changing the password.

### The renderer is missing

```text
no renderer draws its pages: choose one with `.renderer::<R>()`, where `R` is the type that a renderer crate exports
```


Add the renderer crate and select its exported renderer type on the panel. A schema-version mismatch instead requires compatible `halogen` and renderer releases.

### A generator cannot find the model

Declare the model's module from the application's library root, or pass the generator its supported model path. A struct in an undeclared file isn't reachable application source.

## See also

- How-to: [Run and develop a panel](development.md)
- Explanation: [How a panel handles a request](../concepts/request-lifecycle.md)
- Reference: [Console commands](../reference/commands.md)
- Testing: [Smoke-test resources](../testing/smoke-tests.md)
