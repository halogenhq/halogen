# Installation

- [Requirements](#requirements)
- [Installing Halogen](#installing-halogen)
- [Installing the panel](#installing-the-panel)
- [Who may enter the panel](#who-may-enter-the-panel)
- [Your first resource](#your-first-resource)
- [Running the panel](#running-the-panel)
- [Generators](#generators)
- [Troubleshooting](#troubleshooting)

## Requirements

- **A Laravel for Rust application** on `laravel-rust` 0.2.0 or later, below 0.3, with the database driver feature of PostgreSQL, MySQL, MariaDB or SQLite, such as `database-postgres`. This page starts from the application that `laravel new example-app --rust` creates, as described in the [Laravel for Rust installation guide](https://github.com/laravel/rust-framework/blob/0.x/docs/installation.md): a library named `app`, a `User` model in `src/models/user.rs`, and session authentication configured in `src/app.rs`.
- **Rust 1.99** or later, the version that Laravel for Rust requires too, with **rustfmt**, which ships with Rust and formats the code that the generators write.
- **On PostgreSQL, the `unaccent` extension**, which lets the tables' search ignore accents. A migration of the application creates it, as [Search](columns.md#search) shows.
- **No Node for the panel itself.** The panel's frontend is built into its renderer's crate, so it needs no Vite configuration and no frontend build. Node is needed only for frontend code of your own that needs a build: a [custom theme](panel.md#custom-theme), which the Tailwind CLI compiles, and components written in TypeScript. Components written as [custom elements](plugins.md#custom-elements) in plain JavaScript need none.

## Installing Halogen

Halogen comes in two crates. `halogen` describes the panel in Rust and serves it, and a [renderer](renderers.md) draws it in the browser. Halogen's renderer is `halogen-react`, which embeds the panel's bundle, built with React, so the application serves the panel from its binary. Both are installed from Halogen's repository, as they aren't published on crates.io yet:

```shell
cargo add --git https://github.com/halogenhq/halogen halogen halogen-react
```

Then register `HalogenServiceProvider` in `src/app.rs`, with a `with_providers` call at the end of the builder in `configure`. The provider registers Halogen's console commands and nothing else, and its type parameter names the renderer that `halogen:install` scaffolds the panel with and the generators write their frontend code for:

```rust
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

A registered panel registers the same commands with its own renderer, so the provider becomes optional once the panel exists, and keeping both does no harm. Two commands need a registered panel: `halogen:prune`, which deletes the panel's stale files, and [`halogen:doctor`](deployment.md#checking-a-release), which checks the panel against its database.

### Cargo features

The `halogen` crate has three features, all on by default, each covering a part of Halogen that brings dependencies of its own:

| Feature | What it adds |
|---|---|
| `xlsx` | `ExportFormat::Xlsx`, the Excel workbooks of [exports](resources.md#exports-and-imports) |
| `custom-components` | The [fields, columns, entries, pages, widgets and render hooks](plugins.md) that components of your own render, and `halogen::TS`, which types their props |
| `generators` | `halogen:install`, `halogen:stubs` and the `make:halogen-*` commands |

An application that doesn't use all three compiles fewer crates by turning the defaults off and naming the features it uses. `halogen-react` has no features of its own:

```toml
[dependencies]
halogen = { git = "https://github.com/halogenhq/halogen", default-features = false, features = ["xlsx"] }
halogen-react = { git = "https://github.com/halogenhq/halogen" }
```

## Installing the panel

```shell
laravel halogen:install
```

The command scaffolds the panel with its access rule, a test that it boots, and a command that creates its users:

- `src/policies/admin.rs` holds `AdminPolicy`, which `src/policies/mod.rs` exports.
- `src/admin/mod.rs` holds the panel, drawn by the renderer that the provider names, and `src/admin/resources/mod.rs` its resources, of which there are none yet.
- `src/lib.rs` declares the `admin` and `policies` modules.
- `src/app.rs` imports `crate::admin` and adds `providers.add(admin::panel());` to `with_providers`.
- `tests/panel_boots.rs` runs [the boot check](testing.md#the-boot-check) under `cargo test`. It lists every problem it finds, such as a slug that two resources share, an empty label, a relationship whose model has no resource, or a renderer whose bundle is missing a file.
- `src/console/make_halogen_user.rs` is the application's own `make:halogen-user` command, declared in `src/console/mod.rs`. It creates users with your `User` model, which is how Halogen itself stays free of any database driver.

The installer edits existing files in place: a module declaration joins the others in sorted order, and every Rust file it writes is formatted with rustfmt and your `rustfmt.toml`. It never overwrites a file that exists, so running it twice changes nothing, and when it can't edit a file safely it prints the code to add by hand. When `User` has a required column that `make:halogen-user` can't fill, such as a role, the installer prints the command's code for you to complete rather than writing it.

Two options write more:

- `--notifications` writes the model and the migration of the users' [database notifications](panel.md#database-notifications), and prints the line that shows them in the panel.
- `--agents` writes the coding agent skill described [below](#coding-agents).

### Creating users

```shell
laravel make:halogen-user --name Ann --email ann@example.com --verified
```

The command prompts for every value that its flags leave out, and for the password without echoing it unless `--password` gives it. It validates the input with Laravel for Rust's own rules before creating the user: the email must be a valid address that no other user has, and the password must pass the application's password rule, at least 8 characters unless configured otherwise. On failure it prints each failing rule's message, such as "The email has already been taken.", and exits with an error. `--name` exists when `User` has a `name` column, and `--verified`, which marks the email address as verified, when it has an `email_verified_at` column.

### Coding agents

```shell
laravel halogen:install --agents
```

The command writes the `halogen` agent skill to `.agents/skills/halogen/`. The skill teaches a coding agent Halogen's conventions and the Halogen name of each Filament concept. Its `scripts/docs-path.sh` prints the directory of these pages as shipped with the Halogen version in your `Cargo.lock`, so the agent reads the documentation of the version you compile against. A skill file that you have edited is left as it is; delete it and run the command again to get the bundled version.

## Who may enter the panel

Only the users whom the panel's access rule allows can enter it. The rule is a policy method, and `halogen:install` writes this one in `src/policies/admin.rs`:

```rust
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

The installed rule admits every user with a verified email address, but only while `APP_ENV` is `local`, which is enough to try the panel out, or `testing`, which feature tests run in, so a test's verified user can reach the panel. In every other environment it admits no one. When `User` has no `email_verified_at` column, the rule checks the environment alone. Replace it with your own rule before you deploy. The Forge admits every staff member, and holds those who haven't verified their address on the panel's [email verification](panel.md#authentication-pages) prompt.

The panel itself lives in `src/admin/mod.rs`. A panel is a [service provider](https://github.com/laravel/rust-framework/blob/0.x/docs/packages.md) that mounts its pages, its login page and its renderer's bundle at `/admin`, and the installer writes it with the renderer that the provider names:

```rust
# use app::*;
use halogen::Panel;

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel).renderer::<halogen_react::React>()
}
# fn main() {}
```

`.renderer::<halogen_react::React>()` chooses the renderer that draws the panel's pages. The panel serves its bundle at `/vendor/halogen-react/`, and won't boot without a renderer, or with one built for another schema version than its `halogen`. The panel brings its own routes and middleware stack, so it doesn't belong in the application's `web` routes. It logs users in through the application's session guard, with the user model's login field (`email` in the skeleton) and password. [Panel configuration](panel.md) covers everything else that a panel takes.

## Your first resource

A resource gives a model a list page, a create page and an edit page. The Forge's first resource is its staff, who are the panel's users:

```shell
laravel make:halogen-resource User --generate
```

The command finds the `User` struct by following your crate's modules from `src/lib.rs` through each `mod` declaration, and then:

- adds `halogen::columns!(User);` below the struct. The line binds the model's typed columns to Halogen's builders, and every model with a resource needs it once.
- writes `UserPolicy` in `src/policies/user.rs`, unless the crate already has a `UserPolicy`, and exports it from `src/policies/mod.rs`.
- writes `UserResource` in `src/admin/resources/users.rs`, exports it from `src/admin/resources/mod.rs`, and adds it to the panel in `src/admin/mod.rs`.

`--generate` (`-G`) fills the resource in: a form field, a table column and a filter for each model column that Halogen can show, chosen by the column's Rust type and the model's relations:

| Model column | Form field | Table column | Filter |
|---|---|---|---|
| `String` | `TextInput`, with `email()` on `email` | sortable, searchable `TextColumn` | |
| `bool`, not an `Option` | `Toggle` | `IconColumn::new(..).boolean()` | `TernaryFilter` |
| `Timestamp` or `civil::Date` | `DateTimePicker` | sortable `TextColumn`, with `date_time()` or `date()` | |
| `civil::Time` | `TimePicker` | sortable `TextColumn` | |
| `i16`, `i32` or `i64` | `TextInput`, a number input | sortable `TextColumn::numeric(0)` | |
| `f32` or `f64` | `TextInput`, a number input | sortable `TextColumn::numeric(2)` | |
| `Json<Vec<String>>` or `Vec<String>` | `TagsInput` | `TextColumn` with `badge()` | |
| An enum of your crate whose variants hold no data, such as `Role` | `Select` of its variants, with `enum_options()` when it derives `HasOptions` | sortable `TextColumn` with `badge()` and the variants' labels | `SelectFilter` of its variants |
| The key of a `#[belongs_to]` relation, such as `user_id` | `Select::relationship`, which labels the related records by their text column | | `SelectFilter::relationship` through the relation |
| `PasswordHash` | `TextInput` with `password().revealable()`, which the create page requires | | |

A field is `required()` when its column is neither an `Option` nor `#[default]`. The columns that the framework manages, such as `id` and the timestamps, get a table column but no field, and the remember token gets neither. The command names each column it leaves without a field, so you can add one by hand. Without `--generate`, the form and the table start empty.

`--generate` writes two more things:

- A [relation manager](resources.md#relation-managers) for each `#[has_many]` or `#[belongs_to_many]` relation to another model of your crate, written as `make:halogen-relation-manager` writes it and listed in the resource's `fn relation_managers`. A relation manager file that already exists stays as it is, and the command says so.
- `tests/users_resource.rs`, the resource's [smoke test and schema snapshot](testing.md#smoke-tests), which run as a user from `User::factory()` on records from the model's factory; the command warns when a model has no factory. The snapshot test's first run writes the snapshot, for you to review and commit.

Besides the [flags that every generator shares](#the-flags-they-share), the command takes these:

- `--record-title-attribute email` names the column that labels each record. A text column such as `name` or `title` does unless set.
- `--view` authorizes the View page with the policy's own `view` method rather than `update`.
- `--all` writes a resource for every model of your crate that has none, applying `--generate`, `--view` and `--force` to each when given. It names each model it skips and why, such as Halogen's database notifications, whose slug is one of the panel's own paths. It takes no model, `--path` or `--record-title-attribute`.

Given no model, `--model` or `--all`, the command asks which model to use. It never overwrites an existing resource, its test or its relation managers unless `--force` says so.

### The policy

A resource's policy needs four methods: `view_any` for the list, `create`, `update` for the edit page and its writes, and `delete`. Each returns a `bool`, or a `laravel::auth::Access`, whose denial message the panel shows to the user. The generated `UserPolicy` lets every panel user do everything, as the command warns, so narrow it. At The Forge, staff edit their own record, nobody deletes themselves, and only admins delete staff or decide their roles:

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

A policy may hold more methods than the four it needs. `assign_role` decides who may change a staff member's role, and the resource below uses it.

### The resource

The generated resource is a starting point to edit. This is The Forge's staff resource, cut down to its profile fields, with a minimum password length and a filter for verified staff:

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

`#[halogen::resource]` declares `pub struct StaffResource` and implements its list, create, edit and delete endpoints. Every endpoint checks the policy, and the list may be sorted and searched only by the columns that the table marks so. A user who may update a record may edit all of its fields unless a field says otherwise, which is why the role field is `editable_by(UserPolicy::assign_role)`: without it, a writer editing their own record could make themselves an admin. Every other user sees the role read-only, and the server ignores a role that their save sends.

Writes go through the model's own setters, so the model's hooks and events run. The password field writes through `PasswordHash`, which hashes it, and a blank password on the edit page keeps the current one. [Resources](resources.md) covers the macro's arguments and everything else that a resource may declare.

Finally, add the resource to the panel:

```rust
# use app::*;
use halogen::Panel;
use halogen_react::React;

use crate::admin::resources::StaffResource;
use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .resource::<StaffResource>()
}
# fn main() {}
```

## Running the panel

Create the database tables and a user to log in with. The skeleton's seeder creates `test@example.com`, with the password `password` and a verified email address:

```shell
laravel migrate
laravel db:seed
laravel dev
```

Open `/admin` at the address that `laravel dev` prints. The panel redirects to its login page; log in as `test@example.com` with `password`, and choose "Staff" in the sidebar. The list can be searched, sorted and filtered, users can be created and edited, and several users can be selected and deleted at once.

The panel's script and stylesheets come from the renderer's crate, so the panel needs no frontend build: `laravel serve --port 8001` serves the application without Vite, on any free port. A panel with a [custom theme](panel.md#custom-theme) is the exception, as its theme must be compiled into `public` before the server starts.

## Generators

Each generator writes a starting point that becomes your own code to edit. A generator that writes frontend code, such as a component, a custom page or the theme, writes it for the panel's renderer, from the renderer's own templates: with `halogen-react`, a component is a React component in TypeScript, and the theme imports `@halogenhq/react/app.css`. With `--element`, the component and page generators write a framework-free [custom element](plugins.md#custom-elements) instead, from Halogen's own templates, which runs on every renderer and needs no build.

| Command | What it writes |
|---|---|
| `make:halogen-resource Post` | A resource, its policy when the model has none, and its place in the panel, as [above](#your-first-resource), or with `--all` one for each model that has none |
| `make:halogen-relation-manager Post tags` | A [relation manager](resources.md#relation-managers) of the model's relation, added to its resource |
| `make:halogen-exporter Post` | The resource's [`fn export`](resources.md#exports-and-imports), with `--xlsx` for an Excel workbook |
| `make:halogen-importer Post` | The resource's [`fn import`](resources.md#exports-and-imports), with a column for each model column that a field of the form writes, including the fields of the functions that `fn form` calls |
| `make:halogen-page Settings` | A [schema page](panel.md#schema-pages), or with `--custom` a [custom page](plugins.md#custom-pages) and its component, with `--custom --element` its custom element, or with `--profile` the user's profile |
| `make:halogen-widget PostsOverview` | A stats overview [widget](panel.md#widgets), or with `--chart` a chart, or with `--table --resource PostResource` a table |
| `make:halogen-component MapPicker` | A [custom field](plugins.md#custom-fields-columns-and-entries) and its component, or with `--column` or `--entry` a column or an entry; with `--element`, its custom element, and with `--element --widget` or `--element --hook` a widget's content or a render hook's component |
| `make:halogen-action Publish --resource PostResource` | An [action](actions.md) of the resource's rows, or with `--bulk` of its selected records, or with `--page Settings` of a schema or custom page's header, and its test |
| `make:halogen-theme` | A [custom theme](panel.md#custom-theme): its Tailwind entry, `resources/css/halogen/theme.css`, which compiles the renderer's stylesheet with your components' utilities, and `.theme("/build/halogen/theme.css")` in the panel. It prints the commands that install the Tailwind CLI and the renderer's package and build the theme |
| `make:halogen-plugin Redirects` | A [plugin](plugins.md#writing-a-plugin) of the application with its embedded asset module for the panel's renderer, or with `--element` a module of custom elements and a notice, or with `--crate` a plugin crate under `packages/`, and its conformance test |

### The flags they share

The generators share these flags, which mean the same in each:

- `--model Post` names the model that the generated code is for. A command that also takes the model as its argument requires the two to agree.
- `--path src/domain/post.rs` reads the model from a file that your crate's modules don't lead to.
- `--generate` (`-G`) fills the generated code in from the model's columns.
- `--force` (`-F`) overwrites the files that the command writes, which it otherwise leaves as they are.

A generator that reads no model, such as `make:halogen-page` or `make:halogen-theme`, refuses `--model`, `--path` and `--generate` with an error rather than ignoring them. `make:halogen-action` and `make:halogen-importer` refuse `--generate` too: an action's modal asks for its own input, and an import's columns are those of the form.

The generators find your models, resources, pages and policies the way the compiler does, through the `mod` declarations from `src/lib.rs`, or `src/main.rs`, and the `pub use` lines that re-export them, so a model in `src/domain/` or a policy re-exported from `crate::policies` is imported from where your code imports it. Every Rust file they write or edit is formatted with rustfmt and your `rustfmt.toml`, and the module declarations and exports they add join the others in sorted order, so `cargo fmt --check` passes on what they leave.

### Components and custom pages

```shell
laravel make:halogen-component MapPicker
laravel make:halogen-page Calendar --custom
```

The first command writes the field's Rust type, with its typed props, in `src/admin/components/map_picker.rs`, and its component in `resources/js/halogen/components/map-picker.tsx`. The second writes the `CustomPage` in `src/admin/pages/calendar.rs`, adds it to the panel with `.custom_page::<pages::CalendarPage>()`, and writes its component in `resources/js/halogen/pages/calendar.tsx`. The components take their props' types from `@halogenhq/core`, beside the `.gen.ts` file that `cargo test` exports for each Rust props type.

Both register the component in `resources/js/halogen-extensions.ts`, the application's asset module for the panel's renderer, by a loader that the renderer calls the first time a page shows it, as in `registerHalogenComponent('MapPicker', () => import('./halogen/components/map-picker'))`, with the register functions from `@halogenhq/core/registry`. When the module doesn't exist yet, the command creates it and prints a Vite config that builds it into `public/build` with every module of the panel's import map left external, and the line that loads it in the panel, `.asset_module(halogen::AssetModule::new::<halogen_react::React>("/build/halogen-extensions.js"))`.

```shell
laravel make:halogen-component MapPicker --element
laravel make:halogen-page Calendar --custom --element
```

With `--element`, the component is a custom element in plain JavaScript, in `public/halogen/components/map-picker.js` or `public/halogen/pages/calendar.js`, under a tag with the `app-` prefix, such as `app-map-picker` and `app-calendar-page`. The command registers it with `registerHalogenElement` in `public/halogen/elements.js`, a module that needs no build, and when that module doesn't exist yet, prints the line that loads it on any renderer, `.asset_module(halogen::AssetModule::new::<halogen::CustomElements>("/halogen/elements.js"))`. `--widget` and `--hook`, which need `--element`, write the content of a widget or the component of a render hook. [Plugins and custom components](plugins.md) covers the components' props, the element contract and the asset modules.

### Actions

```shell
laravel make:halogen-action Feature --resource PostResource --input
```

The command writes `Feature` in `src/admin/actions/feature.rs`, exports it from `src/admin/actions/mod.rs`, and writes its test in `tests/feature_action.rs`. It reads the model and the policy from the resource's `#[halogen::resource(..)]`, so the action runs on a `Post` for the users whom `PostPolicy::update` allows. `--bulk` writes a `BulkAction` of the records selected in the resource's table, and `--page Settings` a `PageAction` of the page's header: a schema page's, which the page's own policy authorizes, or a custom page's, which the page's `authorize` does, as `--page CalendarPage` writes. `--input` gives the action an input struct, which its modal asks for with a `Textarea`.

The test runs the action as a user that `User::factory()` creates, on a record from `Post::factory()`, and expects the action's success notification; the command warns when a model has no factory. Only you know where the action belongs among the others, so the command prints the method to list it in, such as the resource's `record_actions` or the page's `header_actions`, rather than adding it.

### Plugins

```shell
laravel make:halogen-plugin Redirects
laravel make:halogen-plugin LinkChecker --crate --element
```

The first command writes the `Redirects` plugin, with its config section, in `src/admin/plugins/redirects.rs`, exports it from `src/admin/plugins/mod.rs`, and adds it to the panel with `.plugin::<plugins::Redirects>()`. The second writes a library crate in `packages/link-checker`, whose service provider discovers its config section and whose plugin serves a panel of any user type; it prints the commands that add the crate to the application, register its provider and add the plugin to the panel. Both write `tests/<name>_plugin.rs`, which runs [`assert_plugin_conforms`](plugins.md#what-the-boot-checks) on the plugin with the panel's renderer.

The plugin embeds a `dist` directory beside its code, which holds its asset module, `redirects.js` or `link-checker.js`. By default, the module is written for the panel's renderer, as `AssetModule::embedded::<halogen_react::React>(..)`, and registers nothing yet: build the plugin's components into the directory, register each in the module and list it in `.components([..])`. With `--element`, the module is `AssetModule::embedded::<CustomElements>(..)`, and the plugin starts with a notice at the end of the sidebar's navigation, a render hook whose custom element the module registers, so the plugin runs on every renderer.

### Customizing what they write

```shell
laravel halogen:stubs
```

The command copies the templates that the generators write from into `stubs/halogen/`, one file each. Halogen's own write Rust and custom elements, such as `resource.rs.stub`, `action.rs.stub` and `element.field.js.stub`. The renderer's write its components and pages, the asset module's Vite config and the theme, such as `component.field.tsx.stub`, `page.custom.tsx.stub`, `extensions.vite.config.stub` and `theme.css.stub`. A generator uses your copy of a template when there is one and the original otherwise, so edit the templates you want to change and delete the copies you don't. A `{{ key }}` in a template is a value that the generator fills in. Running the command again copies only the templates you don't have, and `--force` replaces your copies with the originals.

## Troubleshooting

- **"`Post` has no `halogen::columns!` line, so Halogen's builders can't reach its columns"**, at the resource's `model = Post`, followed by "`laravel::model::Column<Post, String>` isn't a column of `_`" on each of its columns: add `halogen::columns!(Post);` below the model.
- **"a text input can't edit a column of type `bool`"**, or "a boolean component can't show a column of type `String`": the field or column doesn't suit the column's type. The error's note names the ones that do, such as `Toggle` for a `bool`.
- **"the panel at `/admin` can't boot"** when the application starts, followed by a list such as "PostResource: a create could leave out `title`, whose column the model requires": the panel reports every problem of its resources and pages at once. In this example, a column that is neither an `Option` nor `#[default]` needs a field that the create page requires, with `required()` or `required_on(Operation::Create)`, or that has a `default(..)`, so the mistake can't reach a user as a failed `INSERT`. The `panel_boots` test runs the same checks under `cargo test`.
- **"no renderer draws its pages"** in that list: the panel has no `.renderer::<React>()`. Add it, with `halogen-react` among the application's dependencies.
- **"the renderer `react` (React) was built for schema version …"** in that list: `halogen` and `halogen-react` come from different releases. Update both to the same one, as `cargo update -p halogen -p halogen-react` does.
- **"the asset module `/build/halogen-extensions.js` is written for the renderer …"** in that list: the module's `AssetModule::new::<..>` names another renderer than the panel's. Build it for the panel's renderer, or write its components as custom elements.
- **"the theme `/build/halogen/theme.css` isn't in the public directory"** in that list: the panel loads a [custom theme](panel.md#custom-theme) that hasn't been compiled. Build it with the Tailwind CLI command that `make:halogen-theme` printed, and build it again whenever Halogen or your components change.
- **"`PostPolicy` lacks a method that `#[halogen::resource]` authorizes with"**: the policy needs `view_any`, `create`, `update` and `delete`, as [the policy](#the-policy) shows.
- **The login page says the credentials don't match** for a user whose password is right: `AdminPolicy::view_panel` denies the user. The login page doesn't distinguish a denied user from a wrong password.
- **Nobody can log in outside local development and tests**: the installed `view_panel` admits users only while `APP_ENV` is `local` or `testing`. Write your own rule in `src/policies/admin.rs`.
- **"There's no `#[model] struct Post` in the modules of src/lib.rs"** from a generator: no `mod` declaration leads to the model's file. Declare its module, or pass the file with `--path`.
- **A relationship select has no options**: the related model has no resource in the panel, or that resource's policy denies the user `view_any`.
