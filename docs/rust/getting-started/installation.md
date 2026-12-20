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

Install a panel at `/admin` and sign in with your application's user model. Check [compatibility](compatibility.md) first. Configure authentication and enable the Laravel for Rust driver for your database. Choose `database-postgres`, `database-mysql` for MySQL or MariaDB, or `database-sqlite`.

## Add the dependencies and command provider

Add the server and renderer crates from the application root.

```shell
cargo add halogen halogen-react
```

Halogen 0.5 requires `laravel-rust` 0.4, as the application skeleton's v0.4.0 does. An application on a later 0.4 patch keeps it.

In `src/app.rs`, keep the builder returned by `configure()`. Add the command provider to its `with_providers` block alongside your existing providers. Preserve your migrations, authentication, routes and middleware.

::include[../../../rust/examples/shop/docs/getting-started/src/installation.rs#getting-started/installation/2]{meta='title="src/app.rs"'}

The type argument selects the renderer for the installer. This provider makes the command available before you have a panel. Your application supplies the database driver throughout.

## Generate the panel

Run the installer from the same directory.

```shell
laravel halogen:install
```

It writes the panel module, dashboard, access policy and boot test. Check its output for module declarations or registrations it couldn't add automatically.

Keep `providers.add(admin::panel());` in the builder and remove the temporary `HalogenServiceProvider`. The panel supplies the commands and selects its renderer with `.renderer::<halogen_react::React>()`.

Choose the [installer options](../reference/commands.md) for your application. For storage options, follow the printed instructions to connect the generated model and migration to your panel.

| Option | Adds |
|---|---|
| `--notifications` | Database notifications |
| `--saved-views` | Saved list views |
| `--activity-log` | Activity entries |
| `--discussions` | Discussion messages |
| `--collaboration` | Shared drafts |
| `--ai` | Personal tokens and OAuth storage |
| `--agents` | The coding skill at `.agents/skills/halogen/SKILL.md` |

If you're signed in to `gh` and haven't starred `halogenhq/halogen`, the installer can ask whether to star it. Pressing `Enter` accepts. It remembers a decline in `~/.halogen/declined-stars`. Piped input and `-n` skip the prompt.

## Define panel entry

For a model with `email_verified_at`, the generated `AdminPolicy::view_panel` checks both the environment and verification. It imports `Environment` from `laravel::config::app`.

::include[../../../rust/examples/shop/docs/getting-started/src/installation.rs#getting-started/installation/4]{meta='title="src/policies/admin.rs"'}

Without that column the generated rule checks the environment alone. Both variants deny entry in production. Define your [panel access rule](../users-and-access/panel-access.md) before deployment.

For an admin-only panel with Shop's roles, replace the policy file with this version. It imports `Role` alongside `User` and checks the role in every environment.

::include[../../../rust/examples/shop/docs/getting-started/src/installation.rs#getting-started/installation/5]{meta='title="src/policies/admin.rs"'}

The panel rule governs entry. Resource policies decide what admitted users can read and change.

## Create a user and sign in

Apply migrations before creating the account. Use `--verified` only with an `email_verified_at` column.

```shell
laravel migrate
laravel make:halogen-user --name "Olivia Martin" --email admin@example.com --verified
```

The command prompts for a password and missing values. If the installer lists other required user columns, supply them through your application command or a seeder. Shop uses its team seeder to assign roles.

Start the development server.

```shell
laravel dev
```

Open `/admin` at the printed address. The panel sends guests to `/admin/login`. Sign in to reach the dashboard, then [add your first resource](quickstart.md).

## Troubleshooting

### Credentials are refused

A policy denial can give the same message as an incorrect password. Check `APP_ENV`, the account's verification time and `AdminPolicy::view_panel`.

### The renderer is missing

If the panel has no renderer, boot reports the missing declaration.

```text
no renderer draws its pages: choose one with `.renderer::<R>()`, where `R` is the type that a renderer crate exports
```

Install the renderer crate and select its exported type on the panel. For a schema version error, check that the two crate releases support the same version.

### A generator cannot find the model

Follow the module declarations from your library root to the model. A file alone doesn't make the struct reachable. If the generator accepts a model path, pass the path to the declared type.

## See also

- **How-to** [Run and develop a panel](development.md)
- **Explanation** [How a panel handles a request](../concepts/request-lifecycle.md)
- **Reference** [Console commands](../reference/commands.md)
- **Testing** [Smoke-test resources](../testing/smoke-tests.md)
