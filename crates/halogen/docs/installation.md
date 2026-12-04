# Installation

- [Requirements](#requirements)
- [Installing Halogen](#installing-halogen)
- [Installing the panel](#installing-the-panel)
- [Who may enter the panel](#who-may-enter-the-panel)
- [Your first resource](#your-first-resource)
- [Running the panel](#running-the-panel)
- [Troubleshooting](#troubleshooting)

## Requirements

- A Laravel for Rust application on `laravel-rust` 0.2.0 or later, with a database driver feature such as `database-postgres`. The application that `laravel new example-app --rust` creates is the starting point this page assumes: a `User` model in `src/models/user.rs`, its library named `app`, and session authentication configured in `src/app.rs`. The [Laravel for Rust installation guide](https://github.com/laravel/rust-framework/blob/0.x/docs/installation.md) shows how to create one.
- On Postgres, the `unaccent` extension, which the tables' search ignores accents with: a migration creates it, as [Search](columns.md#search) shows.
- Rust 1.99 or later, which Laravel for Rust needs too.
- No Node. The panel's frontend ships inside the crate, so your application needs no Vite config and no frontend build for it. It may still use Node for its own frontend.

## Installing Halogen

Halogen isn't on crates.io yet, so add it to your application from its repository:

```shell
cargo add halogen --git https://github.com/halogenhq/halogen
```

Halogen's commands come with a service provider. Register it in `src/app.rs`, with a `with_providers` call at the end of the builder in `configure`:

```rust
use laravel::Application;
use laravel::foundation::ApplicationBuilder;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        // .with_migrations(..), .with_auth(..), .with_routing(..) and .with_middleware(..)
        // stay as they are.
        .with_providers(|providers| {
            providers.add(halogen::HalogenServiceProvider);
        })
}
# fn main() {}
```

`HalogenServiceProvider` registers `halogen:install` and the `make:halogen-*` generators, and nothing else.

## Installing the panel

```shell
laravel halogen:install
```

The command creates the panel, its policy, a test that it boots and a command to create its users, and registers the panel:

- `src/policies/admin.rs` holds `AdminPolicy`, which `src/policies/mod.rs` exports.
- `src/admin/mod.rs` holds the panel, and `src/admin/resources/mod.rs` its resources, none yet.
- `src/lib.rs` declares the `admin` and `policies` modules.
- `src/app.rs` imports `crate::admin` and adds `providers.add(admin::panel());` to `with_providers`.
- `tests/panel_boots.rs` runs `halogen::testing::assert_panel_boots` on the panel: the checks that its boot runs, so that `cargo test` fails on a slug that two resources share, an empty label or a relationship whose model has no resource, with a list of every problem (see [the boot check](testing.md#the-boot-check)).
- `src/console/make_halogen_user.rs` is your application's own `make:halogen-user`, which `src/console/mod.rs` declares. It creates a user from your `User` model, so Halogen itself needs no database driver: `laravel make:halogen-user --name Ann --email ann@example.com --verified` asks for the password without showing it, or takes `--password`. When your `User` has a required column that the command can't fill, such as a role, it prints the code to finish instead.

It leaves the files that exist as they are, so running it again changes nothing. When it can't edit a file safely, it prints the code to add instead. You can keep `HalogenServiceProvider` registered: the panel registers the same commands, so the two don't conflict.

### Coding agents

```shell
laravel halogen:install --agents
```

`--agents` also writes the `halogen` agent skill to `.agents/skills/halogen/`. It teaches a coding agent Halogen's conventions and the Halogen name of each Filament concept, and its `scripts/docs-path.sh` prints the directory of these pages as they ship with the Halogen version in your `Cargo.lock`. A skill file you have edited is left as it is; delete it and run the command again to take the bundled one.

## Who may enter the panel

Only the users that a policy method allows may enter the panel. `halogen:install` wrote this one in `src/policies/admin.rs`:

```rust
# use app::*;
use laravel::auth::policy;

use crate::models::User;

pub struct AdminPolicy;

/// Lets users with a verified email address into the panel, in the local environment only.
/// Replace it with your own rule, such as an `is_admin` column.
#[policy]
impl AdminPolicy {
    pub fn view_panel(user: &User) -> bool {
        laravel::config().app.env.is_local() && user.email_verified_at.is_some()
    }
}
# fn main() {}
```

It lets in every user with a verified email address while `APP_ENV` is `local`, which is enough to try the panel, and nobody in any other environment. If your `User` model has no `email_verified_at` column, it checks only the environment. Before you deploy, replace it with your own rule. The Forge lets in every staff member, and its panel's [email verification](panel.md#authentication-pages) keeps those who haven't verified their address on a prompt.

The panel is in `src/admin/mod.rs`. A panel is a [service provider](https://github.com/laravel/rust-framework/blob/0.x/docs/packages.md) that mounts its pages, its login page and its assets at `/admin`:

```rust
# use app::*;
use halogen::Panel;

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
}
# fn main() {}
```

The panel brings its own routes and middleware stack, so don't add it to your `web` routes. It logs users in through your application's session guard, by the user model's login field (`email` in the skeleton) and password. [Panel configuration](panel.md) lists what else it takes.

## Your first resource

A resource gives a model a list page, a create page and an edit page. The Forge's first is its staff, the users of the panel:

```shell
laravel make:halogen-resource User --generate
```

The command reads the `User` struct in `src/models/user.rs` and:

- adds `halogen::columns!(User);` below the struct, which binds the model's typed columns to Halogen's builders. Every model with a resource needs this line once.
- writes `UserPolicy` in `src/policies/user.rs`, unless the model has a policy already, and exports it from `src/policies/mod.rs`.
- writes `UserResource` in `src/admin/resources/users.rs`, exports it from `src/admin/resources/mod.rs`, and adds it to the panel in `src/admin/mod.rs`.

With `--generate` (`-G`), the resource gets a form field, a table column and a filter for each column that Halogen can show, chosen from its Rust type: `String` gets a `TextInput` and a searchable `TextColumn`, `bool` a `Toggle`, an `IconColumn::new(..).boolean()` and a `TernaryFilter`, a `Timestamp` a `DateTimePicker` and a `TextColumn::new(..).date_time()`, and a `*_id` column named after another model, such as `user_id`, a `Select::relationship`, and a `SelectFilter::relationship` through the model's `#[belongs_to]` relation on it when it has one. The password gets a password input that the create page requires, and the remember token is left out. Without `--generate`, the form and the table start empty. A text column such as `name` or `title` labels the records unless `--record-title-attribute email` names another, and `--view` authorizes the View page with the policy's own `view` method rather than `update`. Without a model, the command asks for one. It never overwrites a resource unless you pass `--force` (`-F`).

### The policy

A resource's policy needs four methods: `view_any` for the list, `create`, `update` for the edit page and its writes, and `delete`. The generated `UserPolicy` lets every panel user do everything, as the command warns, so narrow it. At The Forge, staff edit their own record, nobody deletes themselves, and only admins delete staff or decide their roles:

```rust
# use app::*;
use laravel::auth::{Access, policy};

use crate::models::{Role, User};

pub struct UserPolicy;

#[policy]
impl UserPolicy {
    pub fn view_any(user: &User) -> Access {
        match user.role {
            Role::Moderator => Access::deny("Moderators have no staff list."),
            _ => Access::allow(),
        }
    }

    pub fn create(user: &User) -> bool {
        user.role == Role::Admin
    }

    pub fn update(user: &User, record: &User) -> bool {
        user.role == Role::Admin || user.id == record.id
    }

    pub fn delete(user: &User, record: &User) -> Access {
        if user.id == record.id {
            Access::deny("You can't delete yourself.")
        } else if user.role == Role::Admin {
            Access::allow()
        } else {
            Access::deny("Only admins delete staff.")
        }
    }

    pub fn assign_role(user: &User) -> bool {
        user.role == Role::Admin
    }
}
# fn main() {}
```

A method returns a `bool`, or a `laravel::auth::Access`, whose denial's message the panel shows. A policy may hold more methods than the four, such as `assign_role`, which the resource below gives the role field.

### The resource

The generated resource is a starting point to edit. Here is The Forge's staff resource, cut down to its profile fields, with a minimum password length and a filter on verified staff. Since staff may edit their own record, the role field is `editable_by(UserPolicy::assign_role)`: fields are editable by every user who may update the record, so without it a writer could make themselves an admin. Anyone else sees the role read-only, and the server ignores a role that their save sends:

```rust
# use app::*;
use halogen::Icon;
use halogen::form::{Form, Operation, Select, TextInput};
use halogen::table::{Table, TernaryFilter, TextColumn};
use halogen::HasOptions;

use crate::models::{Role, User, UserPolicy};

#[halogen::resource(
    model = User,
    policy = UserPolicy,
    slug = "staff",
    model_label = "staff member",
    plural_model_label = "staff",
    navigation_icon = Icon::Users,
    record_title_attribute = "name"
)]
impl StaffResource {
    fn form(form: Form<User>) -> Form<User> {
        form.components((
            TextInput::new(User::name).required().max_length(255),
            TextInput::new(User::email).email().required().unique(),
            Select::new(User::role)
                .enum_options()
                .required()
                .default(Role::Author)
                .editable_by(UserPolicy::assign_role),
            TextInput::new(User::password)
                .password()
                .required_on(Operation::Create)
                .min_length(8),
        ))
    }

    fn table(table: Table<User>) -> Table<User> {
        table
            .columns((
                TextColumn::new(User::name).sortable().searchable(),
                TextColumn::new(User::email).sortable().searchable(),
                TextColumn::new(User::role).badge().labels(Role::options()),
                TextColumn::new(User::created_at).date_time().sortable().toggleable(),
            ))
            .filters([TernaryFilter::new(User::email_verified_at)
                .name("verified")
                .label("Email verified")])
    }
}
# fn main() {}
```

`#[halogen::resource]` declares `pub struct StaffResource` and implements the list, create, edit and delete endpoints for it. Each endpoint checks the policy, and only the table's sortable and searchable columns may be sorted and searched. Writes go through the model's own setters, so your model hooks and events run, and the password field writes through `PasswordHash`, which hashes it. A blank password on the edit page keeps the current one. [Resources](resources.md) covers the macro's arguments and what else a resource may declare.

Add the resource to the panel:

```rust
# use app::*;
use halogen::Panel;

use crate::admin::resources::StaffResource;
use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel).resource(StaffResource::new())
}
# fn main() {}
```

## Running the panel

Create your database tables and a user to log in with. The skeleton's seeder creates `test@example.com`, whose password is `password` and whose email is verified:

```shell
laravel migrate
laravel db:seed
laravel dev
```

Visit `/admin` on the address that `laravel dev` prints. The panel sends you to its login page; log in as `test@example.com` with `password`, and choose "Staff" in the sidebar. You can search, sort and filter the list, create and edit users, and select several users to delete them at once.

To serve the application without Vite, or on another port, run `laravel serve --port 8001` instead of `laravel dev`. The panel's assets come from the crate, so it works without building your frontend.

## Troubleshooting

- **"`laravel::model::Column<Post, String>` isn't a column of `_`"** on every builder: the model is missing its `halogen::columns!(Post);` line.
- **"a boolean component can't show a column of type `String`"**, or "a text field can't edit a column of type `bool`": the field or column doesn't fit the column's type. The error's note names the ones that do, such as `Toggle` for a `bool`.
- **The application fails to boot with "the panel at `/admin` can't boot"**, followed by a list such as "PostResource: a create could leave out `title`, whose column the model requires": the panel reports every problem of its resources and pages at once. Here, a column that is neither an `Option` nor `#[default]` needs a field that the create page requires, with `required()` or `required_on(Operation::Create)`, or that has a `default(..)`, so the mistake can't reach a user as a failed INSERT. The `panel_boots` test that `halogen:install` writes runs the same checks with `cargo test`.
- **A missing policy method** is a compile error that names it.
- **The login page says the credentials don't match** for a user whose password is right: the user is denied by `AdminPolicy::view_panel`. The panel doesn't tell a denied user apart from a wrong password.
- **Nobody can log in outside local development**: the `view_panel` that `halogen:install` writes lets verified users in only when `APP_ENV` is `local`. Edit it in `src/policies/admin.rs` to say who may use the panel.
- **A relationship select has no options**: the related model has no resource in the panel, or its policy's `view_any` denies the user.
