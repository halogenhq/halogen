# Installation

- [Requirements](#requirements)
- [Installing Halogen](#installing-halogen)
  - [Cargo features](#cargo-features)
- [Installing the panel](#installing-the-panel)
  - [Creating users](#creating-users)
  - [Coding agents](#coding-agents)
- [Who may enter the panel](#who-may-enter-the-panel)
- [Your first resource](#your-first-resource)
  - [The policy](#the-policy)
  - [The resource](#the-resource)
- [Running the panel](#running-the-panel)
- [Generators](#generators)
  - [The flags they share](#the-flags-they-share)
  - [Components and custom pages](#components-and-custom-pages)
  - [Actions](#actions)
  - [Plugins](#plugins)
  - [Customizing what they write](#customizing-what-they-write)
- [Troubleshooting](#troubleshooting)

## Requirements

- **Laravel for Rust**: `laravel-rust` from 0.3.0 up to, but not including, 0.4, built with the feature of one of the supported databases, PostgreSQL, MySQL, MariaDB or SQLite, such as `database-postgres` for PostgreSQL. This guide starts from the application that `laravel new example-app --rust` creates, as the [Laravel for Rust installation guide](https://github.com/laravel/rust-framework/blob/0.x/docs/installation.md) describes it: a library crate named `app`, with a `User` model in `src/models/user.rs` and session authentication configured in `src/app.rs`.
- **Rust 1.99** or later, the version that Laravel for Rust itself needs, and **rustfmt**, which every Rust installation includes and which formats the code that the generators write.
- **PostgreSQL's `unaccent` extension**, on PostgreSQL. A list's search uses it to match text regardless of its accents, and a migration of the application creates it, as [Case and accents](columns.md#case-and-accents) shows. A list that searches through a trigram or a full-text index needs that index too, which [Search modes](columns.md#search-modes) describes.
- **Node, only to build frontend code of your own.** The panel's frontend comes prebuilt inside its renderer's crate, so the panel needs no Vite and no frontend build. Node builds a [custom theme](panel.md#custom-theme), which the Tailwind CLI compiles, and components written in TypeScript. A component written as a [custom element](plugins.md#custom-elements) in plain JavaScript needs no build.

## Installing Halogen

A panel is made of two crates, both on crates.io:

- `halogen`, in which Rust code describes the panel, and which serves it;
- a [renderer](renderers.md), which draws the panel in the browser. Halogen's renderer is `halogen-react`, which carries the panel's React bundle inside the crate, so that the application's own binary serves it.

```shell
cargo add halogen --features database
cargo add halogen-react
```

The `database` feature lets the panel's fields, columns and entries work on the application's JSON columns, as the [Cargo features](#cargo-features) below describe.

Halogen's releases are 0.x, and before 1.0 a minor release, such as 0.2, may change Halogen's public API. A requirement such as `"0.1"` keeps the application on its minor release until you raise it, and the [upgrade guide](upgrade.md) lists the changes that each minor release asks for.

Then register `HalogenServiceProvider` in `src/app.rs`, in a `with_providers` call at the end of the builder in `configure`. The provider registers Halogen's console commands, and nothing else. Its type parameter names the renderer, for which `halogen:install` writes the panel and the generators write their frontend code:

```rust,standalone_crate
use laravel::Application;
use laravel::foundation::ApplicationBuilder;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        // .with_migrations(..), .with_auth(..), .with_routing(..) and .with_middleware(..)
        // stay as they are.
        .with_providers(|providers| {
            providers.add(halogen::HalogenServiceProvider::<halogen_react::React>::new());
        })
}
# fn main() {}
```

A registered panel registers the same commands, with its own renderer, so once the panel exists the provider is optional, and keeping it does no harm. Two commands come only with a registered panel: `halogen:prune`, which deletes the panel's stale files, and [`halogen:doctor`](deployment.md#checking-a-release), which checks the panel against its database.

### Cargo features

Some parts of the `halogen` crate bring dependencies or generated code of their own, and each sits behind a feature:

| Feature | Default | What it adds |
|---|---|---|
| `xlsx` | On | `ExportFormat::Xlsx`, which writes [exports](resources.md#exports-and-imports) as Excel workbooks, and the reading of the `.xlsx` files that an import takes |
| `custom-components` | On | The [fields, columns, entries, pages, widgets and render hooks](plugins.md) whose components are your own, and `halogen::TS`, which types their props |
| `generators` | On | `halogen:install`, `halogen:stubs` and every `make:halogen-*` command |
| `passkeys` | On | `PasskeyAuthentication`, which lets users pass the panel's [multi-factor authentication](panel.md#multi-factor-authentication) with a passkey, on WebAuthn |
| `database` | Off | The fields, columns, entries and filters over JSON columns, `laravel::db::Json`, such as a `Repeater`, a `Builder`, a `KeyValue`, a multiple `Select` or a `RepeatableEntry`. It turns on laravel-rust's `database` feature, whose types compile only beside the driver feature that the application enables, which is why it is off until the application turns it on with its driver |
| `search` | Off | `SearchMode::Engine`, which hands a list's [search](columns.md#search-modes) to the search engine of a `#[model(searchable)]` model. It works with laravel-rust's own `search` feature, which the application enables beside it |

An application that wants fewer crates to compile turns the defaults off and names the features it uses. One with JSON columns in its forms, tables or View pages keeps `database`, and one whose lists search through a search engine adds `search`. `halogen-react` has no features of its own:

```toml
[dependencies]
halogen = { version = "0.1", default-features = false, features = ["database", "xlsx"] }
halogen-react = "0.1"
```

## Installing the panel

```shell
laravel halogen:install
```

The installer writes the panel and its home page, the rule that decides who may enter it, a test that it boots, and a command that creates its users:

- `AdminPolicy`, the access rule, in `src/policies/admin.rs`, exported from `src/policies/mod.rs`.
- The panel in `src/admin/mod.rs`, drawn by the renderer that the provider names, with a home [dashboard](panel.md#dashboards) without widgets in `src/admin/dashboard.rs`, and an empty list of resources in `src/admin/resources/mod.rs`.
- `src/lib.rs`'s declarations of the `admin` and `policies` modules.
- `src/app.rs`'s `use crate::admin`, and the panel's registration, `providers.add(admin::panel());`, in its `with_providers`.
- `tests/panel_boots.rs`, which runs [the boot check](testing.md#the-boot-check) under `cargo test` and lists every problem that would stop the panel from booting, such as two resources with the same slug, an empty label, a relationship to a model without a resource, or a renderer whose bundle is missing a file.
- The application's own `make:halogen-user` command, in `src/console/make_halogen_user.rs` and declared in `src/console/mod.rs`. It creates users through your `User` model, which keeps Halogen itself free of any database driver.

The installer edits existing files in place. Each module declaration goes to its sorted place among the others, and rustfmt formats every Rust file that it writes, with your `rustfmt.toml`. It never overwrites a file that exists, so running it twice changes nothing, and it prints any edit that it can't make safely, for you to make by hand. If `User` has a required column that `make:halogen-user` can't fill in, such as a role, the installer prints the command's code for you to complete rather than writing it.

Four options write more:

- `--notifications` writes the model and the migration of the users' [database notifications](panel.md#database-notifications), and prints the line that enables them in the panel.
- `--saved-views` writes the model and the migration of the users' [saved views](panel.md#saved-views) of the lists, and prints the line that gives every list its Views menu.
- `--activity-log` writes the model and the migration of the panel's [activity log](activity-log.md), and prints the line that keeps it.
- `--agents` writes the agent skill for coding agents that [Coding agents](#coding-agents) describes.

The models go in `src/models/database_notification.rs`, `src/models/saved_view.rs` and `src/models/activity_entry.rs`, exported from `src/models/mod.rs`, and their migrations in `database/migrations`. Each model's `user_id` has the type of `User`'s key, and its column is a foreign key that cascades on delete, so a user's rows go with the user. When the installer can't read `User`, the key is an `i64`, and the installer says so. A later run with the same option leaves the model and the migration as they are.

### Creating users

```shell
laravel make:halogen-user --name Ann --email ann@example.com --verified
```

The command asks for every value that no flag gives, and reads the password without echoing it, unless `--password` passes it. It validates the input with Laravel for Rust's own rules before it creates the user: the email must be a valid address that no other user has, and the password must pass the application's password rule, at least 8 characters unless the application configures it otherwise. When a rule fails, the command prints its message, such as "The email has already been taken.", and exits with an error. `--name` exists when `User` has a `name` column, and `--verified`, which marks the email address as verified, when it has an `email_verified_at` column.

### Coding agents

```shell
laravel halogen:install --agents
```

This writes the `halogen` agent skill into `.agents/skills/halogen/`. The skill teaches a coding agent Halogen's conventions and the Halogen name of each Filament concept. Its `scripts/docs-path.sh` prints where these pages are for the Halogen version that your `Cargo.lock` resolves, so the agent reads the documentation of the release you build with. A file of the skill that you have edited stays as it is. To restore the bundled one, delete the file and run the command again.

## Who may enter the panel

The panel admits only the users that its access rule allows. The rule is a policy method, and `halogen:install` writes this one in `src/policies/admin.rs`:

```rust,standalone_crate
# use app::*;
use laravel::auth::policy;
use laravel::config::app::Environment;

use crate::models::User;

pub struct AdminPolicy;

/// Lets users with a verified email address into the panel, in local development and in tests only.
/// Replace it with your own rule, such as an `is_admin` column.
#[policy]
impl AdminPolicy {
    pub fn view_panel(user: &User) -> bool {
        matches!(laravel::config().app.env, Environment::Local | Environment::Testing)
            && user.email_verified_at.is_some()
    }
}
# fn main() {}
```

It admits a user whose email address is verified, and only while `APP_ENV` is `local`, for trying the panel out, or `testing`, where feature tests run, so that a test's verified user can reach the panel. In every other environment it admits nobody. For a `User` without an `email_verified_at` column, the rule checks the environment alone. Replace it with your own rule before you deploy. The Forge, Halogen's reference app, lets in every member of its staff, and holds anyone whose address isn't verified yet at the panel's [email verification](panel.md#authentication-pages) prompt.

The panel itself is in `src/admin/mod.rs`. A panel is a [service provider](https://github.com/laravel/rust-framework/blob/0.x/docs/packages.md) that mounts its pages, its login page and its renderer's bundle under `/admin`. The installer writes the file with the declarations of its two modules, `pub mod dashboard;` and `pub mod resources;`, followed by the panel, drawn by the renderer that the provider names and opening on the dashboard:

```rust,standalone_crate
# use app::*;
# use crate::admin::dashboard;
use halogen::Panel;

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<halogen_react::React>()
        .dashboard::<dashboard::AdminDashboard>()
}
# fn main() {}
```

`.renderer::<halogen_react::React>()` chooses the renderer that draws the panel's pages, and the panel serves that renderer's bundle under `/vendor/halogen-react/`. A panel without a renderer fails to boot, and so does one whose renderer was built for another schema version than its `halogen`. The dashboard, whose slug is empty, is the panel's home page at `/admin`, and `make:halogen-widget` adds each widget that it writes to it. The panel brings its own routes and its own middleware stack, so it stays out of the application's `web` routes. Users log in through the application's session guard, with their password and the user model's login field, `email` in the skeleton. [Panel configuration](panel.md) covers everything else that a panel accepts.

## Your first resource

A resource gives a model its pages in the panel: a list, a create page, an edit page and a View page. The Forge's first resource is its staff, the people who work in the panel:

```shell
laravel make:halogen-resource User --generate
```

The command finds the `User` struct by following your crate's `mod` declarations from `src/lib.rs`. Then it:

- adds `halogen::columns!(User);` under the struct. This line binds the model's typed columns to Halogen's builders, and every model with a resource needs it once.
- writes `UserPolicy` in `src/policies/user.rs` and exports it from `src/policies/mod.rs`, unless the crate has a `UserPolicy` already.
- writes `UserResource` in `src/admin/resources/users.rs`, exports it from `src/admin/resources/mod.rs`, and adds it to the panel's chain in `src/admin/mod.rs`.

`--generate` (`-G`) fills the resource in: every model column that Halogen can show gets a form field, a table column and a filter, chosen by the column's Rust type and the model's relations:

| Model column | Form field | Table column | Filter |
|---|---|---|---|
| `String` | `TextInput`, with `email()` when the column is `email` | `TextColumn`, sortable and searchable | |
| `bool` that isn't an `Option` | `Toggle` | `IconColumn::new(..).boolean()` | `TernaryFilter` |
| `Timestamp` or `civil::Date` | `DateTimePicker` | `TextColumn` with `date_time()` or `date()`, sortable | |
| `civil::Time` | `TimePicker` | `TextColumn`, sortable | |
| `i16`, `i32` or `i64` | `TextInput` as a number input | `TextColumn::numeric(0)`, sortable | |
| `f32` or `f64` | `TextInput` as a number input | `TextColumn::numeric(2)`, sortable | |
| `Json<Vec<String>>` or `Vec<String>` | `TagsInput` | `TextColumn` with `badge()` | |
| An enum of your crate with data-free variants, such as `Role` | `Select` of the variants, with `enum_options()` if the enum derives `HasOptions` | `TextColumn` with `badge()` and the variants' labels, sortable | `SelectFilter` of the variants |
| The key of a `#[belongs_to]` relation, such as `user_id` | `Select::relationship`, labelling each related record by its text column | | `SelectFilter::relationship` through the relation |
| `PasswordHash` | `TextInput` with `password().revealable()`, required on the create page | | |

Every field is `required()` unless its column is an `Option` or `#[default]`. Columns that the framework manages, such as `id` and the timestamps, get a table column but no field, and the remember token gets neither. The command lists each column that it leaves without a field, for you to add one yourself. Without `--generate`, the form and the table both start empty.

`--generate` also writes:

- a [relation manager](resources.md#relation-managers) for each `#[has_many]` or `#[belongs_to_many]` relation to another model of your crate, as `make:halogen-relation-manager` writes it, listed in the resource's `fn relation_managers`. A manager whose file exists is left alone, and the command says so.
- `tests/users_resource.rs`, with the resource's [smoke test and schema snapshot](testing.md#smoke-tests). Both run as a user that `User::factory()` makes, on records from the model's factory, and the command warns when the model has no factory. The snapshot test writes the snapshot on its first run, for you to review and commit.

Besides [the flags that every generator shares](#the-flags-they-share), the command takes:

- `--record-title-attribute email`, the column whose value labels each record. Without it, a text column such as `name` or `title` does.
- `--view`, which authorizes the View page with the policy's own `view` method rather than with `update`.
- `--simple`, which writes a [simple resource](resources.md#simple-resources), whose list creates and edits its records in modals, with no create or edit page.
- `--all`, which writes a resource for every model of your crate that has none, with `--generate`, `--view`, `--simple` and `--force` applying to each when given. It names every model that it skips and why, such as Halogen's database notifications, whose slug is one of the panel's own paths. It takes no model, no `--path` and no `--record-title-attribute`.

Given no model, no `--model` and no `--all`, the command asks for the model. It overwrites an existing resource, its test and its relation managers only with `--force`.

### The policy

A resource's policy needs four methods: `view_any` for the list, `create`, `update` for the edit page and its writes, and `delete`. Each returns a `bool` or a `laravel::auth::Access`, whose denial message the panel shows the user. The `UserPolicy` that the command writes allows every panel user everything, and the command warns about it, so narrow it. At The Forge, staff edit their own record, nobody deletes themselves, and only admins delete staff or decide who has which role:

```rust,standalone_crate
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

The four methods are the minimum, and a policy may have more. `assign_role` here decides who may change a staff member's role, which the resource below relies on.

### The resource

The generated resource is a draft to shape. The Forge's staff resource, reduced to its profile fields, with a minimum length for passwords and a filter of verified staff, reads:

```rust,standalone_crate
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
    record_title_attribute = User::name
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

`#[halogen::resource]` declares `pub struct StaffResource` and implements its list, create, edit and delete endpoints. Every endpoint asks the policy first, and the list sorts and searches by the columns that the table marks sortable and searchable, and by no others. A user whom the policy lets update a record may change all of its fields, unless a field restricts it. `editable_by(UserPolicy::assign_role)` restricts the role: without it, a writer editing their own record could make themselves an admin. Everyone else sees the role read-only, and the server drops any role that their save sends.

Writes go through the model's own setters, so its hooks and events run. The password field writes through `PasswordHash`, which hashes the value, and an edit page saved with the password left blank keeps the current one. [Resources](resources.md) covers the macro's arguments and everything else that a resource can declare.

Finally, the resource joins the panel as `.resource::<resources::StaffResource>()`, which the generator adds after the panel's last resource:

```rust,standalone_crate
# use app::*;
use halogen::Panel;
use halogen_react::React;

use crate::admin::{dashboard, resources};
use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .dashboard::<dashboard::AdminDashboard>()
        .resource::<resources::StaffResource>()
}
# fn main() {}
```

## Running the panel

The panel needs its database tables and a user to log in with. The skeleton's seeder creates `test@example.com`, with the password `password` and a verified email address:

```shell
laravel migrate
laravel db:seed
laravel dev
```

Open `/admin` at the address that `laravel dev` prints. The panel sends you to its login page. Log in as `test@example.com` with `password`, and the panel opens on its dashboard. Choose "Staff" in the sidebar to search, sort and filter the list, create and edit users, and select several users to delete them at once.

The renderer's crate serves the panel's script and stylesheets, so the panel needs no frontend build: `laravel serve --port 8001` runs the application without Vite, on any free port. A panel with a [custom theme](panel.md#custom-theme) is the exception, since its theme must be compiled into `public` before the server starts.

## Generators

A generator writes a starting point, which then becomes your code to change. The generators of frontend code, such as a component, a custom page or the theme, write it for the panel's renderer, from that renderer's own templates: for `halogen-react`, a component is a React component in TypeScript, and the theme imports `@halogenhq/react/app.css`. With `--element`, the component and page generators write a framework-free [custom element](plugins.md#custom-elements) instead, from Halogen's own templates, which needs no build and runs under every renderer.

| Command | What it writes |
|---|---|
| `make:halogen-resource Post` | A resource, a policy if the model has none, and the resource's place in the panel, as in [Your first resource](#your-first-resource); with `--simple`, a resource that edits its records in modals, and with `--all`, one for each model that lacks one |
| `make:halogen-relation-manager Post tags` | A [relation manager](resources.md#relation-managers) of a `#[has_many]`, `#[has_one]` or `#[belongs_to_many]` relation, added to the model's resource |
| `make:halogen-exporter Post` | The resource's [`fn export`](resources.md#exports-and-imports) of the table's columns; with `--generate`, the model's other columns as well, and with `--xlsx`, an Excel workbook |
| `make:halogen-importer Post` | The resource's [`fn import`](resources.md#exports-and-imports), with a column for each model column that a form field writes, the fields of the functions that `fn form` calls included |
| `make:halogen-page Settings` | A [schema page](panel.md#schema-pages) and its test; with `--form`, one that edits its data, with `mount`, `submit` and a test that saves it, and with `--read-only`, one that shows it; with `--custom`, a [custom page](plugins.md#custom-pages) and its component, with `--custom --element` its custom element, and with `--profile` the user's profile |
| `make:halogen-cluster Website` | A [cluster](panel.md#clusters) in `src/admin/clusters/website.rs`, which resources and pages join with `cluster = WebsiteCluster` |
| `make:halogen-widget PostsOverview` | A stats overview [widget](panel.md#writing-a-widget), added to the home dashboard; with `--chart`, a line chart, with `--table --resource PostResource`, a table, with `--model Post`, a count or a trend of the model's records, and with `--without-dashboard`, a widget that the dashboard leaves out |
| `make:halogen-component MapPicker` | A [custom field](plugins.md#custom-fields-columns-and-entries) and its component, or a column or an entry with `--column` or `--entry`; with `--element`, its custom element, and with `--element --widget` or `--element --hook`, a widget's content or a render hook's component |
| `make:halogen-action Publish --resource PostResource` | An [action](actions.md) of the resource's rows, of its selected records with `--bulk`, or of a schema or custom page's header with `--page Settings`, and the action's test |
| `make:halogen-theme` | A [custom theme](panel.md#custom-theme): its Tailwind entry `resources/css/halogen/theme.css`, which compiles the renderer's stylesheet together with your components' utilities, and `.theme("/build/halogen/theme.css")` on the panel. It prints the commands that install the Tailwind CLI and the renderer's package from npm and build the theme |
| `make:halogen-plugin Redirects` | A [plugin](plugins.md#writing-a-plugin) of the application, with an embedded asset module for the panel's renderer; with `--element`, a module of custom elements and a notice; with `--crate`, a plugin crate under `packages/`; and the plugin's conformance test |

### The flags they share

Every generator that takes one of these flags reads it the same way:

- `--model Post` names the model that the generated code is for. When the command also takes the model as its argument, the two must match.
- `--path src/domain/post.rs` reads the model from a file outside the reach of your crate's modules.
- `--generate` (`-G`) fills in the generated code from the model's columns.
- `--force` (`-F`) overwrites the files that the command writes, which it otherwise leaves untouched.

A generator that reads no model, such as `make:halogen-page`, `make:halogen-cluster` or `make:halogen-theme`, rejects `--model`, `--path` and `--generate` with an error rather than ignoring them. `make:halogen-action`, `make:halogen-importer` and `make:halogen-widget` reject `--generate` too: an action's modal asks for input of its own, an import takes its columns from the form, and a widget writes from the model's name alone. A table widget reads its resource's model, so it also rejects `--model` and `--path`.

The generators find models, resources, pages and policies the way the compiler does, through the `mod` declarations from `src/lib.rs`, or `src/main.rs`, and the `pub use` lines that re-export them. A model in `src/domain/`, or a policy re-exported from `crate::policies`, is imported from wherever your own code imports it. Rustfmt formats every Rust file that they write or edit, with your `rustfmt.toml`, and the module declarations and exports that they add go to their sorted places, so `cargo fmt --check` passes on the result.

### Components and custom pages

```shell
laravel make:halogen-component MapPicker
laravel make:halogen-page Calendar --custom
```

`make:halogen-component MapPicker` writes the field's Rust type, with its typed props, in `src/admin/components/map_picker.rs`, and its component in `resources/js/halogen/components/map-picker.tsx`. `make:halogen-page Calendar --custom` writes the `CustomPage` in `src/admin/pages/calendar.rs`, adds it to the panel with `.custom_page::<pages::CalendarPage>()`, and writes its component in `resources/js/halogen/pages/calendar.tsx`. Every component takes its props' types from `@halogenhq/core` and from the `.gen.ts` file that `cargo test` exports beside it from the Rust props type.

Both commands register the component in `resources/js/halogen-extensions.ts`, the application's asset module for the panel's renderer, through the register functions of `@halogenhq/core/registry`. They register a loader, which the renderer calls the first time a page shows the component, as in `registerHalogenComponent('MapPicker', () => import('./halogen/components/map-picker'))`. When the module doesn't exist yet, the command creates it together with what builds and loads it:

- `vite.halogen.config.ts`, from the renderer's template, which builds the module into `public/build/halogen-extensions.js` with every module of the panel's import map left external, unless the project has that file already;
- the `build:halogen` and `watch:halogen` scripts in `package.json`, which it creates when the project has none, and otherwise edits in place, keeping its other keys, their order and its indentation;
- `.asset_module(halogen::AssetModule::new::<halogen_react::React>("/build/halogen-extensions.js"))` in the panel, unless the panel loads that URL already.

It then prints two commands: `npm install --save-dev @halogenhq/react @vitejs/plugin-react vite`, which installs the renderer's package and the packages that the configuration imports and lets npm record the versions that it resolves, and `npm run build:halogen`, which builds the module.

```shell
laravel make:halogen-component MapPicker --element
laravel make:halogen-page Calendar --custom --element
```

With `--element`, the component is a custom element in plain JavaScript, written to `public/halogen/components/map-picker.js` or `public/halogen/pages/calendar.js` under a tag with the `app-` prefix, such as `app-map-picker` or `app-calendar-page`. The command registers it with `registerHalogenElement` in `public/halogen/elements.js`, a module that needs no build. When that module doesn't exist yet, the command adds the line that loads it under any renderer to the panel, `.asset_module(halogen::AssetModule::new::<halogen::CustomElements>("/halogen/elements.js"))`. `--widget` and `--hook`, which go only with `--element`, write a widget's content or a render hook's component. [Plugins and custom components](plugins.md) covers the components' props, the element contract and the asset modules.

### Actions

```shell
laravel make:halogen-action Feature --resource PostResource --input
```

This writes `Feature` in `src/admin/actions/feature.rs`, exports it from `src/admin/actions/mod.rs`, and writes its test in `tests/feature_action.rs`. The command reads the model and the policy from the resource's `#[halogen::resource(..)]`, so the action runs on a `Post` for the users whom `PostPolicy::update` allows.

- `--bulk` writes a `BulkAction` of the records selected in the resource's table.
- `--page Settings` writes a `PageAction` of a page's header, which on a schema page the page's own policy authorizes, and on a custom page the page's `authorize`, as `--page CalendarPage` writes it.
- `--input` gives the action an input struct, which its modal asks for with a `Textarea`.

The test runs the action as a user from `User::factory()`, on a record from `Post::factory()`, and expects the action's success notification. The command warns when the model has no factory. Where the action sits among the others is for you to decide, so the command prints the method that lists it, such as the resource's `record_actions` or the page's `header_actions`, rather than adding it there.

### Plugins

```shell
laravel make:halogen-plugin Redirects
laravel make:halogen-plugin LinkChecker --crate --element
```

`make:halogen-plugin Redirects` writes the `Redirects` plugin and its config section in `src/admin/plugins/redirects.rs`, exports it from `src/admin/plugins/mod.rs`, and adds it to the panel with `.plugin::<plugins::Redirects>()`. With `--crate`, the command writes a library crate in `packages/link-checker` instead, whose service provider discovers its config section and whose plugin serves a panel of any user type. It then prints the commands that add the crate to the application, register its provider and add the plugin to the panel. Either way, it writes `tests/<name>_plugin.rs`, which runs [`assert_plugin_conforms`](plugins.md#what-the-boot-checks) on the plugin with the panel's renderer.

Next to its code, the plugin embeds a `dist` directory with its asset module, `redirects.js` or `link-checker.js`. Without `--element`, the module is written for the panel's renderer, as `AssetModule::embedded::<halogen_react::React>(..)`, and registers nothing at first: build the plugin's components into the directory, register each in the module, and list it in `.components([..])`. With `--element`, the module is `AssetModule::embedded::<CustomElements>(..)`, and the plugin starts with a notice at the end of the sidebar's navigation, a render hook whose custom element the module registers, so the plugin runs under every renderer.

### Customizing what they write

```shell
laravel halogen:stubs
```

The generators write from templates, and this command copies each of them into `stubs/halogen/` as a file of its own. Halogen's templates write Rust and custom elements, such as `resource.rs.stub`, `action.rs.stub`, `cluster.rs.stub` and `element.field.js.stub`. The renderer's templates write its components and pages, the asset module's Vite config and the theme, such as `component.field.tsx.stub`, `page.custom.tsx.stub`, `extensions.vite.config.stub` and `theme.css.stub`. A generator uses your copy of a template in place of the original, so edit the templates that you want to change and delete the copies that you don't. Each `{{ key }}` in a template marks a value that the generator fills in. A second run copies only the templates that you don't have yet, and `--force` replaces your copies with the originals.

## Troubleshooting

- **"`Post` has no `halogen::columns!` line, so Halogen's builders can't reach its columns"** at the resource's `model = Post`, followed on each of its columns by "`laravel::model::Column<Post, String>` isn't a column of `_`": add `halogen::columns!(Post);` under the model.
- **"a text input can't edit a column of type `bool`"**, or "a boolean component can't show a column of type `String`": the field or the column doesn't fit the column's type. The error's note lists the ones that do, such as `Toggle` for a `bool`.
- **"the panel at `/admin` can't boot"** as the application starts, followed by a list such as "PostResource: a create could leave out `title`, whose column the model requires": the panel reports the problems of all its resources and pages at once. In this case, a column that is neither an `Option` nor `#[default]` needs a field that the create page requires, with `required()` or `required_on(Operation::Create)`, or one with a `default(..)`, so that the mistake never reaches a user as a failed `INSERT`. The `panel_boots` test runs the same checks under `cargo test`.
- **"no renderer draws its pages"** in that list: the panel has no `.renderer::<React>()`. Add it, and add `halogen-react` to the application's dependencies.
- **"the renderer `react` (React) was built for schema version …"** in that list: `halogen` and `halogen-react` come from different releases. Bring them to the same release, as `cargo update -p halogen -p halogen-react` does.
- **"the asset module `/build/halogen-extensions.js` is written for the renderer …"** in that list: the module's `AssetModule::new::<..>` names another renderer than the panel's. Build the module for the panel's renderer, or write its components as custom elements.
- **"the theme `/build/halogen/theme.css` isn't in the public directory"** in that list: the panel loads a [custom theme](panel.md#custom-theme) that hasn't been compiled. Build it with the Tailwind CLI command that `make:halogen-theme` printed, and build it again whenever Halogen or your components change.
- **"`PostPolicy` lacks a method that `#[halogen::resource]` authorizes with"**: the policy needs `view_any`, `create`, `update` and `delete`, as [The policy](#the-policy) shows.
- **A list's search fails with "function unaccent(text) does not exist"** on PostgreSQL: the database lacks the `unaccent` extension. Create it in a migration, as [Case and accents](columns.md#case-and-accents) shows.
- **The login page says that the credentials don't match** although the password is right: `AdminPolicy::view_panel` refuses the user. The login page answers a refused user exactly as it answers a wrong password.
- **Nobody can log in outside local development and tests**: the `view_panel` that the installer wrote admits users only while `APP_ENV` is `local` or `testing`. Replace it with your own rule in `src/policies/admin.rs`.
- **"There's no `#[model] struct Post` in the modules of src/lib.rs"** from a generator: none of the `mod` declarations leads to the model's file. Declare its module, or point to the file with `--path`.
- **A relationship select offers no options**: the panel has no resource for the related model, or that resource's policy refuses the user `view_any`.
