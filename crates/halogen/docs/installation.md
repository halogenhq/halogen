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

- **Laravel for Rust**, as `laravel-rust` 0.2.0 up to but not including 0.3, built with the feature of a supported database driver: PostgreSQL, MySQL, MariaDB or SQLite, as `database-postgres` is for the first. This guide begins where `laravel new example-app --rust` leaves off, as the [Laravel for Rust installation guide](https://github.com/laravel/rust-framework/blob/0.x/docs/installation.md) describes it: a library crate named `app`, a `User` model in `src/models/user.rs`, and session authentication set up in `src/app.rs`.
- **Rust 1.99** or later, which Laravel for Rust requires as well, and **rustfmt**, part of every Rust installation, which formats what the generators write.
- **The `unaccent` extension on PostgreSQL.** Table search uses it to match text whatever its accents, and one of the application's migrations creates it, as [Search](columns.md#search) shows.
- **Node only for frontend code of your own that needs a build.** The panel's frontend ships prebuilt inside its renderer's crate, so the panel itself needs neither Vite nor a frontend build. A [custom theme](panel.md#custom-theme), which the Tailwind CLI compiles, and components written in TypeScript are what need Node. Components written as [custom elements](plugins.md#custom-elements) in plain JavaScript need no build at all.

## Installing Halogen

A panel takes two crates:

- `halogen`, in which Rust code describes the panel and which serves it;
- a [renderer](renderers.md), which draws the panel in the browser. Halogen's renderer is `halogen-react`, which carries the panel's React bundle inside the crate, so the application's binary serves it.

Neither crate is on crates.io yet, so both come from Halogen's repository:

```shell
cargo add --git https://github.com/halogenhq/halogen halogen halogen-react
```

Next, add `HalogenServiceProvider` to `src/app.rs`, in a `with_providers` call that ends the builder in `configure`. All the provider does is register Halogen's console commands. Its type parameter is the renderer: `halogen:install` writes the panel for it, and the generators write their frontend code for it.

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

Once the panel is registered, it registers the same commands, with its own renderer, so the provider is optional from then on, and keeping it is harmless. `halogen:prune`, which removes the panel's stale files, and [`halogen:doctor`](deployment.md#checking-a-release), which checks the panel against its database, are the two commands that only a registered panel provides.

### Cargo features

Each of the `halogen` crate's three features covers a part of Halogen that pulls in dependencies of its own, and all three are on by default:

| Feature | What it adds |
|---|---|
| `xlsx` | `ExportFormat::Xlsx`, which writes [exports](resources.md#exports-and-imports) as Excel workbooks |
| `custom-components` | The [fields, columns, entries, pages, widgets and render hooks](plugins.md) whose components are your own, and `halogen::TS`, which types their props |
| `generators` | `halogen:install`, `halogen:stubs` and every `make:halogen-*` command |

To compile fewer crates, an application turns the defaults off and lists only the features it uses. `halogen-react` has no features:

```toml
[dependencies]
halogen = { git = "https://github.com/halogenhq/halogen", default-features = false, features = ["xlsx"] }
halogen-react = { git = "https://github.com/halogenhq/halogen" }
```

## Installing the panel

```shell
laravel halogen:install
```

The installer writes the panel, the rule that decides who enters it, a test that it boots, and a command for creating its users:

- `AdminPolicy` in `src/policies/admin.rs`, exported from `src/policies/mod.rs`.
- The panel in `src/admin/mod.rs`, drawn by the provider's renderer, and its list of resources in `src/admin/resources/mod.rs`, which starts empty.
- The `admin` and `policies` module declarations in `src/lib.rs`.
- `use crate::admin` in `src/app.rs`, and `providers.add(admin::panel());` in its `with_providers`.
- `tests/panel_boots.rs`, which runs [the boot check](testing.md#the-boot-check) under `cargo test` and lists every problem it finds: two resources with one slug, an empty label, a relationship to a model that has no resource, a renderer whose bundle lacks a file, and the like.
- The application's own `make:halogen-user` command in `src/console/make_halogen_user.rs`, declared in `src/console/mod.rs`. It creates users through your `User` model, which keeps Halogen itself free of any database driver.

Existing files are edited in place. A module declaration takes its sorted place among the others, and each Rust file the installer writes goes through rustfmt with your `rustfmt.toml`. A file that already exists is never overwritten, so a second run changes nothing, and an edit the installer can't make safely is printed for you to make by hand. When `User` has a required column that `make:halogen-user` can't fill, such as a role, the installer prints the command's code for you to finish instead of writing it.

Three options add to what it writes:

- `--notifications` writes the model and the migration of the users' [database notifications](panel.md#database-notifications), and prints the line that turns them on in the panel.
- `--saved-views` writes the model and the migration of the users' [saved views](panel.md#saved-views) of the lists, and prints the line that gives the lists their Views menus.
- `--agents` writes the coding agent skill that [Coding agents](#coding-agents) describes.

Each model's `user_id` takes the type of `User`'s key, and its rows go with their user, as a foreign key that cascades on delete. A second run with an option writes neither file again.

### Creating users

```shell
laravel make:halogen-user --name Ann --email ann@example.com --verified
```

Any value that a flag doesn't give, the command asks for, and it reads the password without echoing it unless `--password` passes it. Before it creates the user, it validates the input with Laravel for Rust's own rules: the email must be a valid address that no other user has, and the password must pass the application's password rule, which asks for at least 8 characters unless configured otherwise. A failed rule prints its message, such as "The email has already been taken.", and the command exits with an error. The command has `--name` when `User` has a `name` column, and `--verified`, which marks the email address verified, when `User` has an `email_verified_at` column.

### Coding agents

```shell
laravel halogen:install --agents
```

This writes the `halogen` agent skill to `.agents/skills/halogen/`. The skill teaches a coding agent Halogen's conventions and the Halogen name for each Filament concept. Its `scripts/docs-path.sh` prints where these pages are for the Halogen version that your `Cargo.lock` resolves, so the agent reads the documentation of the release you build with. A skill file you have edited stays as it is; to get the bundled version back, delete the file and run the command again.

## Who may enter the panel

The panel lets in only the users whom its access rule allows. That rule is a policy method, and the one that `halogen:install` writes in `src/policies/admin.rs` is:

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

This rule lets in any user whose email address is verified, and only while `APP_ENV` is `local`, for trying the panel out, or `testing`, the environment of feature tests, so that a test's verified user reaches the panel. Any other environment admits nobody. If `User` has no `email_verified_at` column, the rule checks the environment and nothing else. Write your own rule before you deploy. The Forge lets every member of staff in, and stops those whose address isn't verified yet at the panel's [email verification](panel.md#authentication-pages) prompt.

The panel is in `src/admin/mod.rs`. A panel is a [service provider](https://github.com/laravel/rust-framework/blob/0.x/docs/packages.md) that mounts its pages, its login page and its renderer's bundle under `/admin`, and the installer writes it with the renderer that the provider names:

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

`.renderer::<halogen_react::React>()` picks the renderer that draws the panel's pages, and the panel serves that renderer's bundle under `/vendor/halogen-react/`. A panel without a renderer doesn't boot, and neither does one whose renderer was built for a schema version other than its `halogen`'s. Because the panel brings its own routes and middleware stack, it stays out of the application's `web` routes. Users log in through the application's session guard, with the user model's login field, `email` in the skeleton, and their password. Everything else a panel accepts is in [Panel configuration](panel.md).

## Your first resource

A resource gives a model three pages: a list, a create page and an edit page. The first resource of The Forge is its staff, the people who use the panel:

```shell
laravel make:halogen-resource User --generate
```

To find the `User` struct, the command follows your crate's modules from `src/lib.rs` through each `mod` declaration. It then:

- adds `halogen::columns!(User);` below the struct. That line binds the model's typed columns to Halogen's builders, and each model with a resource needs it once.
- writes `UserPolicy` in `src/policies/user.rs` and exports it from `src/policies/mod.rs`, unless the crate already has a `UserPolicy`.
- writes `UserResource` in `src/admin/resources/users.rs`, exports it from `src/admin/resources/mod.rs`, and adds it to the panel in `src/admin/mod.rs`.

With `--generate` (`-G`), the resource comes filled in: each model column that Halogen can show gets a form field, a table column and a filter, chosen from the column's Rust type and the model's relations:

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

Each field is `required()` unless its column is an `Option` or `#[default]`. The columns that the framework manages, such as `id` and the timestamps, get a table column and no field, and the remember token gets neither. The command lists every column it leaves without a field, so that you can add the field yourself. Without `--generate`, both the form and the table start empty.

`--generate` writes two things besides:

- For each `#[has_many]` or `#[belongs_to_many]` relation to another model of your crate, a [relation manager](resources.md#relation-managers), as `make:halogen-relation-manager` would write it, listed in the resource's `fn relation_managers`. When the manager's file exists already, the command leaves it alone and says so.
- `tests/users_resource.rs`, with the resource's [smoke test and schema snapshot](testing.md#smoke-tests). They run as a user from `User::factory()`, on records from the model's factory, and the command warns about a model that has no factory. The snapshot test writes the snapshot on its first run, for you to review and commit.

On top of [the flags that every generator shares](#the-flags-they-share), the command takes:

- `--record-title-attribute email`, the column whose value labels each record. Without it, a text column such as `name` or `title` does.
- `--view`, which authorizes the View page with the policy's own `view` method instead of `update`.
- `--all`, which writes a resource for each model of your crate that lacks one, and applies `--generate`, `--view` and `--force` to every one of them when given. It names each model it skips and the reason, such as Halogen's database notifications, whose slug is one of the panel's own paths. It takes no model, no `--path` and no `--record-title-attribute`.

With no model, no `--model` and no `--all`, the command asks for the model. An existing resource, its test and its relation managers are overwritten only with `--force`.

### The policy

Every resource's policy needs four methods: `view_any` for the list, `create`, `update` for the edit page and its writes, and `delete`. Each returns either a `bool` or a `laravel::auth::Access`, whose denial message the panel shows the user. The generated `UserPolicy` allows every panel user everything, and the command warns about it, so narrow it down. At The Forge, staff edit their own record, nobody deletes themselves, and only admins delete staff or decide who has which role:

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

The four methods are a minimum, and a policy may have others. Here `assign_role` decides who may change a member of staff's role, which the resource below relies on.

### The resource

What the generator writes is a draft for you to shape. The Forge's staff resource, cut down to its profile fields, with a minimum password length and a filter for verified staff, reads:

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

`#[halogen::resource]` declares `pub struct StaffResource` and implements its list, create, edit and delete endpoints. Each endpoint asks the policy first, and the list sorts and searches only by the columns that the table marks sortable and searchable. A user allowed to update a record may change every field of it unless the field restricts that, which is the reason for `editable_by(UserPolicy::assign_role)` on the role: without it, a writer editing their own record could promote themselves to admin. Everyone else sees the role read-only, and the server discards any role their save sends.

Writes go through the model's own setters, so its hooks and events run. The password field writes through `PasswordHash`, which hashes the value, and an edit page whose password is left blank keeps the current one. The macro's arguments, and everything else a resource can declare, are in [Resources](resources.md).

Last, add the resource to the panel:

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

The panel needs the database's tables and a user to log in as. The skeleton's seeder creates `test@example.com`, whose password is `password` and whose email address is verified:

```shell
laravel migrate
laravel db:seed
laravel dev
```

Go to `/admin` at the address that `laravel dev` prints. The panel sends you to its login page; log in as `test@example.com` with `password` and pick "Staff" in the sidebar. You can search, sort and filter the list, create and edit users, and select several users to delete them together.

The panel's script and stylesheets are served from the renderer's crate, which is why the panel needs no frontend build: `laravel serve --port 8001` runs the application without Vite, on whichever free port you choose. The one exception is a panel with a [custom theme](panel.md#custom-theme), whose theme must be compiled into `public` before the server starts.

## Generators

What a generator writes is a starting point, and it becomes your code to change. A generator of frontend code, such as a component, a custom page or the theme, writes it for the panel's renderer from that renderer's own templates: for `halogen-react`, a component is a React component in TypeScript, and the theme imports `@halogenhq/react/app.css`. Given `--element`, the component and page generators write a framework-free [custom element](plugins.md#custom-elements) instead, from Halogen's own templates, which needs no build and runs on every renderer.

| Command | What it writes |
|---|---|
| `make:halogen-resource Post` | A resource, a policy if the model has none, and the resource's place in the panel, as in [Your first resource](#your-first-resource); with `--all`, one for each model that lacks one |
| `make:halogen-relation-manager Post tags` | A [relation manager](resources.md#relation-managers) of the model's relation, added to the model's resource |
| `make:halogen-exporter Post` | The resource's [`fn export`](resources.md#exports-and-imports); `--xlsx` makes it an Excel workbook |
| `make:halogen-importer Post` | The resource's [`fn import`](resources.md#exports-and-imports), with a column for each model column that a form field writes, the fields of the functions that `fn form` calls included |
| `make:halogen-page Settings` | A [schema page](panel.md#schema-pages); with `--custom`, a [custom page](plugins.md#custom-pages) and its component, with `--custom --element` its custom element, and with `--profile` the user's profile |
| `make:halogen-widget PostsOverview` | A stats overview [widget](panel.md#widgets); with `--chart`, a chart, and with `--table --resource PostResource`, a table |
| `make:halogen-component MapPicker` | A [custom field](plugins.md#custom-fields-columns-and-entries) and its component, or a column or an entry with `--column` or `--entry`; with `--element`, its custom element, and with `--element --widget` or `--element --hook`, a widget's content or a render hook's component |
| `make:halogen-action Publish --resource PostResource` | An [action](actions.md) of the resource's rows, of its selected records with `--bulk`, or of a schema or custom page's header with `--page Settings`, and the action's test |
| `make:halogen-theme` | A [custom theme](panel.md#custom-theme): its Tailwind entry `resources/css/halogen/theme.css`, which compiles the renderer's stylesheet together with your components' utilities, and `.theme("/build/halogen/theme.css")` on the panel. It prints the commands that install the Tailwind CLI and the renderer's package and build the theme |
| `make:halogen-plugin Redirects` | A [plugin](plugins.md#writing-a-plugin) of the application, with an embedded asset module for the panel's renderer; with `--element`, a module of custom elements and a notice; with `--crate`, a plugin crate under `packages/`; and the plugin's conformance test |

### The flags they share

These flags mean the same in every generator that takes them:

- `--model Post` is the model the generated code is for. When a command also takes the model as its argument, the two must agree.
- `--path src/domain/post.rs` reads the model from a file that your crate's modules don't reach.
- `--generate` (`-G`) fills the generated code in from the model's columns.
- `--force` (`-F`) overwrites the files the command writes, which it otherwise leaves untouched.

Generators that read no model, such as `make:halogen-page` and `make:halogen-theme`, reject `--model`, `--path` and `--generate` with an error instead of ignoring them. `make:halogen-action` and `make:halogen-importer` reject `--generate` as well, since an action's modal asks for its own input and an import takes its columns from the form.

The generators find models, resources, pages and policies as the compiler does: through the `mod` declarations from `src/lib.rs`, or `src/main.rs`, and the `pub use` lines that re-export them. A model in `src/domain/` or a policy re-exported from `crate::policies` is therefore imported from wherever your code imports it. Each Rust file they write or edit goes through rustfmt with your `rustfmt.toml`, and the module declarations and exports they add take their sorted places, so `cargo fmt --check` passes on the result.

### Components and custom pages

```shell
laravel make:halogen-component MapPicker
laravel make:halogen-page Calendar --custom
```

`make:halogen-component MapPicker` writes the field's Rust type, with its typed props, in `src/admin/components/map_picker.rs`, and its component in `resources/js/halogen/components/map-picker.tsx`. `make:halogen-page Calendar --custom` writes the `CustomPage` in `src/admin/pages/calendar.rs`, adds it to the panel with `.custom_page::<pages::CalendarPage>()`, and writes its component in `resources/js/halogen/pages/calendar.tsx`. Each component takes the types of its props from `@halogenhq/core` and from the `.gen.ts` file that `cargo test` exports beside it for the Rust props type.

Both commands register the component in `resources/js/halogen-extensions.ts`, the application's asset module for the panel's renderer, through `@halogenhq/core/registry`'s register functions. The registration is a loader, which the renderer calls the first time a page shows the component, as in `registerHalogenComponent('MapPicker', () => import('./halogen/components/map-picker'))`. If the module doesn't exist yet, the command creates it and prints two things: a Vite config that builds it into `public/build` and leaves every module of the panel's import map external, and the line that loads it in the panel, `.asset_module(halogen::AssetModule::new::<halogen_react::React>("/build/halogen-extensions.js"))`.

```shell
laravel make:halogen-component MapPicker --element
laravel make:halogen-page Calendar --custom --element
```

`--element` makes the component a custom element in plain JavaScript, written to `public/halogen/components/map-picker.js` or `public/halogen/pages/calendar.js` under a tag prefixed with `app-`, such as `app-map-picker` or `app-calendar-page`. The command registers it with `registerHalogenElement` in `public/halogen/elements.js`, a module that needs no build. If that module doesn't exist yet, the command prints the line that loads it whatever the renderer, `.asset_module(halogen::AssetModule::new::<halogen::CustomElements>("/halogen/elements.js"))`. `--widget` and `--hook`, which only go with `--element`, write a widget's content or a render hook's component. The components' props, the element contract and the asset modules are covered in [Plugins and custom components](plugins.md).

### Actions

```shell
laravel make:halogen-action Feature --resource PostResource --input
```

This writes `Feature` in `src/admin/actions/feature.rs`, exports it from `src/admin/actions/mod.rs`, and writes its test in `tests/feature_action.rs`. The command takes the model and the policy from the resource's `#[halogen::resource(..)]`, so the action runs on a `Post`, for the users whom `PostPolicy::update` allows. `--bulk` writes a `BulkAction` of the records selected in the resource's table. `--page Settings` writes a `PageAction` of a page's header: on a schema page, the page's own policy authorizes it, and on a custom page, the page's `authorize` does, as `--page CalendarPage` writes it. `--input` gives the action an input struct, which its modal asks for with a `Textarea`.

The test runs the action as a user that `User::factory()` creates, on a record from `Post::factory()`, and expects the action's success notification; the command warns about a model that has no factory. Where the action goes among the others is your decision, so the command prints the method to list it in, such as the resource's `record_actions` or the page's `header_actions`, instead of adding it there.

### Plugins

```shell
laravel make:halogen-plugin Redirects
laravel make:halogen-plugin LinkChecker --crate --element
```

`make:halogen-plugin Redirects` writes the `Redirects` plugin and its config section in `src/admin/plugins/redirects.rs`, exports it from `src/admin/plugins/mod.rs`, and adds it to the panel with `.plugin::<plugins::Redirects>()`. With `--crate`, the command writes a library crate in `packages/link-checker` instead: its service provider discovers its config section, and its plugin serves a panel of any user type. The command then prints the commands that add the crate to the application, register its provider and add the plugin to the panel. Both forms write `tests/<name>_plugin.rs`, which runs [`assert_plugin_conforms`](plugins.md#what-the-boot-checks) on the plugin with the panel's renderer.

Beside its code, the plugin embeds a `dist` directory that holds its asset module, `redirects.js` or `link-checker.js`. Unless `--element` is given, the module is written for the panel's renderer, as `AssetModule::embedded::<halogen_react::React>(..)`, and starts out registering nothing: build the plugin's components into the directory, register each one in the module, and list it in `.components([..])`. With `--element`, the module is `AssetModule::embedded::<CustomElements>(..)`, and the plugin starts with a notice at the end of the sidebar's navigation, a render hook whose custom element the module registers, so the plugin runs on every renderer.

### Customizing what they write

```shell
laravel halogen:stubs
```

The generators write from templates, and this command copies each of them into `stubs/halogen/` as a file of its own. Halogen's templates write Rust and custom elements, such as `resource.rs.stub`, `action.rs.stub` and `element.field.js.stub`. The renderer's templates write its components and pages, the asset module's Vite config and the theme, such as `component.field.tsx.stub`, `page.custom.tsx.stub`, `extensions.vite.config.stub` and `theme.css.stub`. A generator prefers your copy of a template to the original, so edit the templates you want to change and delete the copies you don't. A `{{ key }}` in a template marks a value that the generator fills in. Running the command again copies only the templates you don't have yet, and `--force` replaces your copies with the originals.

## Troubleshooting

- **"`Post` has no `halogen::columns!` line, so Halogen's builders can't reach its columns"** at the resource's `model = Post`, followed on each of its columns by "`laravel::model::Column<Post, String>` isn't a column of `_`": add `halogen::columns!(Post);` below the model.
- **"a text input can't edit a column of type `bool`"**, or "a boolean component can't show a column of type `String`": the field or column doesn't fit the column's type. The error's note lists those that fit, such as `Toggle` for a `bool`.
- **"the panel at `/admin` can't boot"** as the application starts, followed by a list such as "PostResource: a create could leave out `title`, whose column the model requires": the panel reports every problem of its resources and pages together. In this case, a column that is neither an `Option` nor `#[default]` needs a field that the create page requires, through `required()` or `required_on(Operation::Create)`, or one with a `default(..)`, so that the mistake never reaches a user as a failed `INSERT`. The `panel_boots` test runs the same checks under `cargo test`.
- **"no renderer draws its pages"** in that list: the panel lacks `.renderer::<React>()`. Add it, and `halogen-react` to the application's dependencies.
- **"the renderer `react` (React) was built for schema version …"** in that list: `halogen` and `halogen-react` come from different releases. Bring both to the same release, as `cargo update -p halogen -p halogen-react` does.
- **"the asset module `/build/halogen-extensions.js` is written for the renderer …"** in that list: the module's `AssetModule::new::<..>` names a renderer other than the panel's. Build the module for the panel's renderer, or write its components as custom elements.
- **"the theme `/build/halogen/theme.css` isn't in the public directory"** in that list: the panel loads a [custom theme](panel.md#custom-theme) that hasn't been compiled. Build it with the Tailwind CLI command that `make:halogen-theme` printed, and build it again each time Halogen or your components change.
- **"`PostPolicy` lacks a method that `#[halogen::resource]` authorizes with"**: the policy must have `view_any`, `create`, `update` and `delete`, as [The policy](#the-policy) shows.
- **The login page says the credentials don't match** although the password is right: `AdminPolicy::view_panel` denies the user. The login page gives a denied user and a wrong password the same answer.
- **Nobody can log in outside local development and tests**: the installed `view_panel` admits users only while `APP_ENV` is `local` or `testing`. Write your own rule in `src/policies/admin.rs`.
- **"There's no `#[model] struct Post` in the modules of src/lib.rs"** from a generator: no `mod` declaration leads to the model's file. Declare the module, or give the file with `--path`.
- **A relationship select offers no options**: the related model has no resource in the panel, or that resource's policy refuses the user `view_any`.
