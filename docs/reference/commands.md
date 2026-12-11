---
title: Console commands
description: Console commands with their arguments, flags, generated files and operational checks.
type: reference
related:
  - getting-started/installation
  - extending/generators
  - production/doctor
  - production/workers
---

Halogen commands run through Laravel for Rust's console with `laravel <command>` or `cargo run -- <command>`.

| Command | Does |
|---|---|
| [`halogen:install`](#halogeninstall) | Writes the admin panel, its access rule, its boot test and `make:halogen-user` |
| [`make:halogen-user`](#makehalogen-user) | Creates a user who logs in to the panel. `halogen:install` writes it into your app |
| [`make:halogen-resource`](#makehalogen-resource) | Writes a resource, its policy, its place in the panel and, with `--generate`, its tests |
| [`make:halogen-relation-manager`](#makehalogen-relation-manager) | Writes a relation manager and adds it to its resource |
| [`make:halogen-exporter`](#makehalogen-exporter) | Writes a resource's `fn export` |
| [`make:halogen-importer`](#makehalogen-importer) | Writes a resource's `fn import` |
| [`make:halogen-page`](#makehalogen-page) | Writes a schema page, a custom page, a profile, a registration page or a tenant's page |
| [`make:halogen-panel`](#makehalogen-panel) | Writes another panel beside the admin panel |
| [`make:halogen-cluster`](#makehalogen-cluster) | Writes a cluster |
| [`make:halogen-widget`](#makehalogen-widget) | Writes a stats, chart or table widget |
| [`make:halogen-component`](#makehalogen-component) | Writes a custom field, column, entry, widget content or render hook component |
| [`make:halogen-action`](#makehalogen-action) | Writes an action and its test |
| [`make:halogen-theme`](#makehalogen-theme) | Writes a custom theme's entry |
| [`make:halogen-plugin`](#makehalogen-plugin) | Writes a plugin, in the app or as a crate |
| [`halogen:stubs`](#halogenstubs) | Copies the generators' templates for you to edit |
| [`halogen:doctor`](#halogendoctor) | Checks every panel against its database and configuration |
| [`halogen:prune`](#halogenprune) | Deletes stale uploads, old export and import files, old activity and idle drafts |
| [`halogen:mcp`](#halogenmcp) | Serves the dev-time MCP server to your coding agent |
| [`halogen:openapi`](#halogenopenapi) | Writes the panel's OpenAPI document to a file |

Use `--help` for a command's arguments. `HalogenServiceProvider` registers generators for its renderer. A registered panel supplies its renderer to the generators and registers `halogen:doctor` and `halogen:prune`. Installation and generators require the default `generators` [Cargo feature](cargo-features.md).

## The flags every generator shares

| Flag | Short | Does |
|---|---|---|
| `--model <MODEL>` | | The model the generated code is for, such as `Product`. When the command takes the model as its argument too, both must name the same one. |
| `--path <FILE>` | | The model's file, relative to the app, when the `mod` declarations from `src/lib.rs` don't lead to it |
| `--generate` | `-G` | Fills the generated code in from the model's columns |
| `--force` | `-F` | Overwrites the files the command writes, which it otherwise leaves alone |

Model flags apply only to commands that read models. A page without a tenant model rejects `--model`, `--path` and `--generate`. Actions, importers and widgets also reject `--generate`.

Generators resolve declarations through `mod` and `pub use`, insert declarations and exports in sorted order, and run rustfmt with the application's configuration. [Customize the generators](../extending/generators.md) describes template overrides.

## `halogen:install`

```shell
laravel halogen:install
```

Creates the admin panel in a Laravel for Rust application; [Installation](../getting-started/installation.md) covers setup:

- `src/admin/mod.rs`, its home dashboard and resources module;
- `AdminPolicy` in `src/policies/admin.rs`, allowing `local` and `testing`, with email verification when the model has `email_verified_at`;
- module declarations in `src/lib.rs` and panel registration in `src/app.rs`;
- `tests/panel_boots.rs` for the [boot check](boot-errors.md);
- Halogen in the dev-dependencies of `Cargo.toml` with the `contract-checks` feature, which [checks every page](../testing/set-up.md#check-every-page-against-the-contract) that a test reads;
- the application's `make:halogen-user` command.

Existing files are kept. The installer prints edits it can't make safely.

| Flag | Also writes |
|---|---|
| `--notifications` | The model and migration of the users' [database notifications](../notifications/database.md) |
| `--saved-views` | The model and migration of the lists' [saved views](../tables/saved-views.md) |
| `--activity-log` | The model and migration of the [activity log](../realtime-and-collaboration/activity-log.md) |
| `--discussions` | The model and migration of [discussions](../realtime-and-collaboration/discussions.md) on records and pages |
| `--collaboration` | The model and migration of the [collaborative fields'](../realtime-and-collaboration/collaborative-editing.md) drafts |
| `--ai` | The models and migrations of the [personal access tokens](../ai-and-apis/access.md) and the [OAuth server's](../ai-and-apis/oauth.md) clients, consents, codes and tokens |
| `--assistant` | The model and the `halogen_conversations` migration of the [assistant's](../ai-and-apis/assistant.md) conversations |
| `--agents` | The `halogen` agent skill in `.agents/skills/halogen/`, with links to the version-matched site index and per-page Markdown, and prints the command that registers [`halogen:mcp`](#halogenmcp) with your agent |

Storage flags write exported models in `src/models/` and migrations in `database/migrations/`, then print the panel registration call. User-owned stores match the user's key type and cascade on deletion. Collaborative drafts are keyed by panel, resource, record and field.

## `make:halogen-user`

```shell
laravel make:halogen-user --name "Olivia Martin" --email admin@example.com --verified
```

Creates a user through the command generated for the application's `User` model. Omitted values are prompted for; password input is hidden. Framework rules validate the email's format and uniqueness and the application's password requirements.

| Flag | Does |
|---|---|
| `--name <NAME>` | The user's name. Present when `User` has a `name` column. |
| `--email <EMAIL>` | The address the user logs in with |
| `--password <PASSWORD>` | The password. Without it, the command asks and hides what you type. |
| `--verified` | Marks the address as verified. Present when `User` has an `email_verified_at` column. |

If a required column can't be filled, such as Shop's `role`, installation prints the command source for you to complete instead of writing it.

## `make:halogen-resource`

```shell
laravel make:halogen-resource Product --generate
```

Creates a resource, policy and panel registration for the model. It exports `ProductResource` from `src/admin/resources/products.rs` and keeps an existing policy. The model file stays as it is. With no model or `--all`, it prompts for a model.

| Argument or flag | Does |
|---|---|
| `MODEL` | The model, such as `Product` |
| `--record-title-attribute <COLUMN>` | The column that labels each record, such as `sku`. Without it, a text column such as `name` or `title` does. |
| `--view` | Authorizes the View page with the policy's own `view` method rather than `update` |
| `--simple` | Writes a [simple resource](../resources/simple-resources.md), whose list creates and edits in modals |
| `--all` | Writes a resource for every model that has none. Takes no model, `--path` or `--record-title-attribute`. |
| `-G`, `--generate` | Fills the form, the table and the filters from the columns, writes a relation manager for each `#[has_many]` or `#[belongs_to_many]` relation, and writes `tests/products_resource.rs` with a smoke test and a schema snapshot |

[Create a resource](../resources/create-a-resource.md) lists the fields and columns chosen for each model type.

## `make:halogen-relation-manager`

```shell
laravel make:halogen-relation-manager Customer orders
```

Creates a [relation manager](../resources/relation-managers.md) and registers it on its owner's resource. Arguments are the owner `MODEL` and the `RELATION` name. Supported relations are `#[has_many]`, `#[has_one]` and `#[belongs_to_many]`.

## `make:halogen-exporter`

```shell
laravel make:halogen-exporter Order --xlsx
```

Adds `fn export` using the resource table's columns. [Export records](../resources/exports.md) covers column formatting and delivery.

| Flag | Does |
|---|---|
| `--xlsx` | Writes an Excel workbook, which a queue writes and a database notification links to, rather than a CSV file streamed as it's written |
| `-G`, `--generate` | Adds the model's other columns |

## `make:halogen-importer`

```shell
laravel make:halogen-importer Customer
```

Adds `fn import` to the model's resource. The import columns follow writable form fields. This command rejects `--generate` because [imports](../resources/imports.md) write through the form.

## `make:halogen-page`

```shell
laravel make:halogen-page StoreSettings --form
```

Creates a [schema page](../panels/schema-pages.md) and its test, then registers it on the panel. Flags select another page kind; choose at most one:

| Flag | Writes |
|---|---|
| `--form` | A schema page whose form `mount` fills and `submit` saves, with a test that saves it |
| `--read-only` | A schema page whose entries show what `mount` reads |
| `--custom` | A [custom page](../panels/custom-pages.md) and its component for the panel's renderer, with the asset module and its build when the app has none |
| `--custom --element` | A custom page whose component is a [custom element](../extending/custom-elements.md) |
| `--profile` | The user's [profile](../users-and-access/profile.md) |
| `--registration` | The page where guests [sign up](../users-and-access/registration.md) |
| `--tenant-registration` | The page that registers a [tenant](../panels/tenant-pages.md), with the user as its member |
| `--tenant-profile` | The current tenant's profile |
| `--panel <PANEL>` | Puts the page in another panel's module, by its ID type, such as `Wholesale`. The admin panel by default. |

For tenant registration or profile pages, `--model` selects the tenant; otherwise `RegisterStore` or `EditStoreProfile` infers `Store`. Those kinds reject `--path` and `--generate`.

## `make:halogen-panel`

```shell
laravel make:halogen-panel Wholesale
```

Creates `src/wholesale/mod.rs`, the `Wholesale` ID type and a panel at `/wholesale`. The renderer comes from `HalogenServiceProvider`. It also declares the module and registers the panel in `src/app.rs`. [Run several panels](../panels/multiple-panels.md) covers panel IDs and routing.

## `make:halogen-cluster`

```shell
laravel make:halogen-cluster Catalog
```

Creates `CatalogCluster` in `src/admin/clusters/catalog.rs`. Resources and pages join it with `cluster = CatalogCluster`. [Group resources in a cluster](../panels/clusters.md) covers navigation and URL prefixes.

## `make:halogen-widget`

```shell
laravel make:halogen-widget RecentOrders --table --resource OrderResource
```

Creates a [widget](../dashboards-and-widgets/write-a-widget.md) under `src/admin/widgets/` and registers it on the home dashboard unless `--without-dashboard` is set.

| Flag | Writes |
|---|---|
| `--stats` | A stats overview, the default. With `--model`, the model's count. |
| `--chart` | A line chart. With `--model`, the records created each day. |
| `--table` | A table of a resource's records, which `--resource` names |
| `--resource <RESOURCE>` | The table widget's resource, such as `OrderResource`. Only with `--table`. |
| `--model <MODEL>` | The model a stats or chart widget counts. A table widget reads its resource's model and refuses `--model` and `--path`. |
| `--without-dashboard` | Leaves the widget off the dashboard, for a resource's page |

## `make:halogen-component`

```shell
laravel make:halogen-component StockGauge --column
```

Creates a [custom component](../extending/custom-components.md) with Rust props in `src/admin/components/` and a renderer component in `resources/js/halogen/components/`. It registers the latter in `resources/js/halogen-extensions.ts`.

When that asset module is absent, the command also writes `vite.halogen.config.ts`, package scripts `build:halogen` and `watch:halogen`, and the panel's `.asset_module(..)` call. Its output gives the dependency-installation and build commands.

| Flag | Writes |
|---|---|
| (none) | A form field |
| `--column` | A table column |
| `--entry` | An infolist entry |
| `--element` | A framework-free custom element in `public/halogen/components/`, registered in `public/halogen/elements.js`, which needs no build |
| `--element --widget` | A widget's content, as a custom element |
| `--element --hook` | A render hook's component, as a custom element |

## `make:halogen-action`

```shell
laravel make:halogen-action MarkAsShipped --resource OrderResource
```

Creates and exports `src/admin/actions/mark_as_shipped.rs` and writes `tests/mark_as_shipped_action.rs`. The resource attribute supplies the model and policy. The command prints the placement method to add, such as `record_actions`.

| Flag | Does |
|---|---|
| `--resource <RESOURCE>` | The resource whose rows the action runs on |
| `--bulk` | Runs on the records selected in the resource's table. Needs `--resource`. |
| `--page <PAGE>` | The schema page or custom page whose header runs the action. Not with `--resource`. |
| `--input` | Gives the action an input struct, which its modal asks for |

Without a resource or page, it reports: "Name what runs the action: --resource, or --page for a page's header." [Write an action](../actions/write-an-action.md) covers implementation and placement.

## `make:halogen-theme`

```shell
laravel make:halogen-theme
```

Creates the Tailwind entry `resources/css/halogen/theme.css` and adds `.theme("/build/halogen/theme.css")` to the panel. It prints commands to install the CLI and renderer package and compile the stylesheet. [Write a custom theme](../extending/themes.md) covers the build.

## `make:halogen-plugin`

```shell
laravel make:halogen-plugin Reviews
```

Creates `src/admin/plugins/reviews.rs` with its configuration section, registers `.plugin::<plugins::Reviews>()` and embeds an asset module from `dist/`. It also writes `tests/reviews_plugin.rs` using `assert_plugin_conforms`.

| Flag | Does |
|---|---|
| `--crate` | Writes a library crate under `packages/` instead, whose plugin serves a panel of any user type, and prints the commands that add it to the app |
| `--element` | Writes the asset module as custom elements, with a notice at the end of the sidebar's navigation, so the plugin runs under every renderer |

[Build a plugin](../extending/build-a-plugin.md) explains registration and assets.

## `halogen:stubs`

```shell
laravel halogen:stubs
```

Copies Halogen and renderer templates into `stubs/halogen/`, including `resource.rs.stub` and `component.field.tsx.stub`. Generators prefer these copies. Repeated runs copy only missing templates; `-F` or `--force` replaces existing copies.

## `halogen:doctor`

```shell
laravel halogen:doctor --strict
```

Inspects each registered panel against the database and deployment configuration. Checks cover tables, columns, nullability, unique and sort indexes, relation-key indexes, expensive counting and searching, ability-to-policy mappings and unsafe production defaults.

The report lists policy mappings and findings, with panel headings when several panels are registered.

| Flag | Does |
|---|---|
| `--strict` | Exits with `1` when it finds a problem. Without it the doctor only advises and exits with `0`. |
| `--json` | Prints the findings as a structured report: each finding's kind, resource, message and fix |

[Check a release with `halogen:doctor`](../production/doctor.md) explains findings. A test can require a successful strict report:

```rust,no_run,test_harness {title="tests/doctor.rs"}
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_shop_passes_the_doctor(app: Application) {
    app.command("halogen:doctor --strict").await.assert_successful();
}
```

## `halogen:prune`

```shell
laravel halogen:prune
```

Prunes every panel's retained files and storage records:

| Data | Removal rule |
|---|---|
| Temporary uploads | Unclaimed for 24 hours |
| Export and import files, and imported-row tracking | Older than `exports_retention`, default one week |
| Activity entries | Older than `activity_log_retention`; kept indefinitely when unset |
| Record discussions | The associated record has been deleted |
| Collaborative drafts | Idle beyond `collaboration_draft_retention`, default 30 days |
| Personal access tokens and OAuth codes and tokens | Expired or revoked more than one day ago |
| Assistant conversations | Older than `Assistant::retention(..)` |

Failures are reported while other cleanup continues. The command exits with `1` if any cleanup fails. Schedule it hourly:

```rust,standalone_crate {title="src/schedule.rs"}
use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("halogen:prune").hourly();
}
# fn main() {}
```

[Run queue workers, the scheduler and pruning](../production/workers.md) covers deployment.

## `halogen:mcp`

```shell
cargo run -- halogen:mcp
```

Serves the read-only development MCP server named `halogen` over stdio in the booted application. Tools expose version-matched docs, resource and policy metadata, page schemas and the doctor report. They don't read records.

Tools are restricted to `APP_ENV=local` or `testing`; other environments list none and return an explanatory error. [Building with coding agents](../getting-started/coding-agents.md) covers registration.

## `halogen:openapi`

```shell
laravel halogen:openapi
```

Writes the OpenAPI 3.1 document served at `GET {panel}/api/openapi.json` to a file for CI or client generation. [Serve an HTTP API](../ai-and-apis/http-api.md) describes the document.
