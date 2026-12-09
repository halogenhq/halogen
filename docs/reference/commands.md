---
title: Console commands
description: Every halogen:* and make:halogen-* command, with its arguments, flags and what it writes or checks.
type: reference
related:
  - getting-started/installation
  - extending/generators
  - production/doctor
  - production/workers
---

Halogen's commands run through Laravel for Rust's console, as `laravel <command>` or `cargo run -- <command>`. Each one prints its help with `--help`.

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

`HalogenServiceProvider` registers `halogen:install`, `halogen:stubs` and every `make:halogen-*` command. A registered panel registers the same commands with its own renderer, and adds `halogen:doctor` and `halogen:prune`, which read the panels. The generators and `halogen:install` need the `generators` [Cargo feature](cargo-features.md), on by default.

## The flags every generator shares

| Flag | Short | Does |
|---|---|---|
| `--model <MODEL>` | | The model the generated code is for, such as `Product`. When the command takes the model as its argument too, both must name the same one. |
| `--path <FILE>` | | The model's file, relative to the app, when the `mod` declarations from `src/lib.rs` don't lead to it |
| `--generate` | `-G` | Fills the generated code in from the model's columns |
| `--force` | `-F` | Overwrites the files the command writes, which it otherwise leaves alone |

A generator that reads no model, such as `make:halogen-page`, refuses `--model`, `--path` and `--generate` with an error, as in "`make:halogen-page` reads no model, so it takes no --model." `make:halogen-action`, `make:halogen-importer` and `make:halogen-widget` refuse `--generate` too.

The generators find models, resources, pages and policies through your crate's `mod` declarations and `pub use` lines, as the compiler does. Each module declaration and export they add goes to its sorted place, and rustfmt formats every file they write or edit, with your `rustfmt.toml`, so `cargo fmt --check` passes on the result. [Customize the generators](../extending/generators.md) covers their templates.

## `halogen:install`

```shell
laravel halogen:install
```

Writes the admin panel into an app made by `laravel new example-app --rust`:

- `AdminPolicy` in `src/policies/admin.rs`, the rule of who may enter, which permits access only while `APP_ENV` is `local` or `testing`. If `User` has `email_verified_at`, it also requires verification;
- the panel in `src/admin/mod.rs`, with a home dashboard in `src/admin/dashboard.rs` and an empty `src/admin/resources/mod.rs`;
- the `admin` and `policies` modules in `src/lib.rs`, and `providers.add(admin::panel());` in `src/app.rs`;
- `tests/panel_boots.rs`, which runs the [boot check](boot-errors.md) under `cargo test`;
- the `make:halogen-user` command in `src/console/make_halogen_user.rs`.

It never overwrites a file that exists, so a second run changes nothing, and it prints any edit it can't make safely for you to make by hand.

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

Each model goes in `src/models/`, exported from `src/models/mod.rs`, with its migration in `database/migrations/`. A user-owned store's `user_id` has the type of `User`'s key and cascades on delete. Collaborative drafts belong to a panel, resource, record and field instead. Each flag prints the line that turns its feature on in the panel.

## `make:halogen-user`

```shell
laravel make:halogen-user --name "Olivia Martin" --email admin@example.com --verified
```

Your app's own command, which `halogen:install` writes over your `User` model. It asks for each value no flag gives, and reads the password without echoing it. It validates with Laravel for Rust's rules first: the email must be a valid address no other user has, and the password must pass the app's password rule.

| Flag | Does |
|---|---|
| `--name <NAME>` | The user's name. Present when `User` has a `name` column. |
| `--email <EMAIL>` | The address the user logs in with |
| `--password <PASSWORD>` | The password. Without it, the command asks and hides what you type. |
| `--verified` | Marks the address as verified. Present when `User` has an `email_verified_at` column. |

When `User` has a required column the command can't fill, such as Shop's `role`, the installer prints the command's code for you to finish instead of writing it.

## `make:halogen-resource`

```shell
laravel make:halogen-resource Product --generate
```

Adds `halogen::columns!(Product);` under the model, writes `ProductPolicy` in `src/policies/` unless one exists, writes `ProductResource` in `src/admin/resources/products.rs`, exports it and adds `.resource::<resources::ProductResource>()` to the panel. Without a model, `--model` or `--all`, it asks for one.

| Argument or flag | Does |
|---|---|
| `MODEL` | The model, such as `Product` |
| `--record-title-attribute <COLUMN>` | The column that labels each record, such as `sku`. Without it, a text column such as `name` or `title` does. |
| `--view` | Authorizes the View page with the policy's own `view` method rather than `update` |
| `--simple` | Writes a [simple resource](../resources/simple-resources.md), whose list creates and edits in modals |
| `--all` | Writes a resource for every model that has none. Takes no model, `--path` or `--record-title-attribute`. |
| `-G`, `--generate` | Fills the form, the table and the filters from the columns, writes a relation manager for each `#[has_many]` or `#[belongs_to_many]` relation, and writes `tests/products_resource.rs` with a smoke test and a schema snapshot |

[Create a resource](../resources/create-a-resource.md) has the table of which field and column each column type gets.

## `make:halogen-relation-manager`

```shell
laravel make:halogen-relation-manager Customer orders
```

Writes a [relation manager](../resources/relation-managers.md) of a `#[has_many]`, `#[has_one]` or `#[belongs_to_many]` relation and adds it to the owner's resource. Takes `MODEL`, the owner, and `RELATION`, the relation's name.

## `make:halogen-exporter`

```shell
laravel make:halogen-exporter Order --xlsx
```

Writes the resource's [`fn export`](../resources/exports.md) from the table's columns.

| Flag | Does |
|---|---|
| `--xlsx` | Writes an Excel workbook, which a queue writes and a database notification links to, rather than a CSV file streamed as it's written |
| `-G`, `--generate` | Adds the model's other columns |

## `make:halogen-importer`

```shell
laravel make:halogen-importer Customer
```

Writes the resource's [`fn import`](../resources/imports.md), with a column for each model column that a form field writes, the fields of the functions that `fn form` calls included. It takes no `--generate`: an import writes each row through the form, so its columns are the form's.

## `make:halogen-page`

```shell
laravel make:halogen-page StoreSettings --form
```

Writes a [schema page](../panels/schema-pages.md) and its test, and adds it to the panel. The flags choose another kind, one at most:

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

`--tenant-registration` and `--tenant-profile` take the tenant model with `--model`, or infer it from the page name: `RegisterStore` and `EditStoreProfile` both name `Store`. They refuse `--path` and `--generate`.

## `make:halogen-panel`

```shell
laravel make:halogen-panel Wholesale
```

Writes `src/wholesale/mod.rs` with the panel's ID type, `Wholesale`, and a panel at `/wholesale` drawn by the renderer that `HalogenServiceProvider` names. Declares the module and registers the panel in `src/app.rs`. See [Run several panels](../panels/multiple-panels.md).

## `make:halogen-cluster`

```shell
laravel make:halogen-cluster Catalog
```

Writes `CatalogCluster` in `src/admin/clusters/catalog.rs`, which resources and pages join with `cluster = CatalogCluster`. See [Group resources in a cluster](../panels/clusters.md).

## `make:halogen-widget`

```shell
laravel make:halogen-widget RecentOrders --table --resource OrderResource
```

Writes a [widget](../dashboards-and-widgets/write-a-widget.md) in `src/admin/widgets/` and adds it to the home dashboard.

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

Writes a [custom component](../extending/custom-components.md): its Rust type with typed props in `src/admin/components/`, and its component for the panel's renderer in `resources/js/halogen/components/`, registered in `resources/js/halogen-extensions.ts`. When that asset module doesn't exist, it writes `vite.halogen.config.ts`, the `build:halogen` and `watch:halogen` scripts of `package.json` and the panel's `.asset_module(..)` line, then prints the `npm` commands that install and build it.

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

Writes the action in `src/admin/actions/mark_as_shipped.rs`, exports it, and writes its test in `tests/mark_as_shipped_action.rs`. The command reads the model and the policy from the resource's attribute, and prints the method that lists the action, such as `record_actions`, rather than adding it there.

| Flag | Does |
|---|---|
| `--resource <RESOURCE>` | The resource whose rows the action runs on |
| `--bulk` | Runs on the records selected in the resource's table. Needs `--resource`. |
| `--page <PAGE>` | The schema page or custom page whose header runs the action. Not with `--resource`. |
| `--input` | Gives the action an input struct, which its modal asks for |

Without `--resource` or `--page`, it fails with "Name what runs the action: --resource, or --page for a page's header." See [Write an action](../actions/write-an-action.md).

## `make:halogen-theme`

```shell
laravel make:halogen-theme
```

Writes `resources/css/halogen/theme.css`, the Tailwind entry that compiles the renderer's stylesheet with your components' utilities, adds `.theme("/build/halogen/theme.css")` to the panel, and prints the commands that install the Tailwind CLI and the renderer's npm package and build the theme. See [Write a custom theme](../extending/themes.md).

## `make:halogen-plugin`

```shell
laravel make:halogen-plugin Reviews
```

Writes the `Reviews` plugin and its config section in `src/admin/plugins/reviews.rs`, adds it to the panel with `.plugin::<plugins::Reviews>()`, embeds a `dist/` directory with its asset module, and writes `tests/reviews_plugin.rs`, which runs `assert_plugin_conforms` on it.

| Flag | Does |
|---|---|
| `--crate` | Writes a library crate under `packages/` instead, whose plugin serves a panel of any user type, and prints the commands that add it to the app |
| `--element` | Writes the asset module as custom elements, with a notice at the end of the sidebar's navigation, so the plugin runs under every renderer |

See [Build a plugin](../extending/build-a-plugin.md).

## `halogen:stubs`

```shell
laravel halogen:stubs
```

Copies the generators' templates, Halogen's and the panel renderer's, into `stubs/halogen/`, one file each, such as `resource.rs.stub` and `component.field.tsx.stub`. A generator uses your copy in place of its own. A second run copies only the templates you don't have; `-F` or `--force` replaces your copies with the originals.

## `halogen:doctor`

```shell
laravel halogen:doctor --strict
```

Checks each panel against what the code alone can't show: each resource's table and columns through its model's connection, nullability, unique and sort indexes, unindexed relation keys, large tables that count or search every row, the policy method behind each ability, and the panel's defaults that aren't safe outside local development. It prints a heading per panel once there is more than one, a table of abilities and policy methods per resource, and each finding.

| Flag | Does |
|---|---|
| `--strict` | Exits with `1` when it finds a problem. Without it the doctor only advises and exits with `0`. |
| `--json` | Prints the findings as a structured report: each finding's kind, resource, message and fix |

See [Check a release with `halogen:doctor`](../production/doctor.md). A test holds a release to it:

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

Cleans every panel of the app. It deletes the uploads no save took within a day, the files of exports and imports older than the panel's `exports_retention` (a week unless set) with the record of the rows those imports wrote, the activity log's entries older than its `activity_log_retention` (kept forever unless set), the discussions' messages of records that were deleted, the collaborative drafts no edit changed within `collaboration_draft_retention` (30 days unless set), personal access tokens expired for a day, and the assistant's conversations older than its retention. A file it can't delete is reported, the rest is deleted, and the command exits with `1`.

Schedule it hourly:

```rust,standalone_crate {title="src/schedule.rs"}
use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("halogen:prune").hourly();
}
# fn main() {}
```

## `halogen:mcp`

```shell
cargo run -- halogen:mcp
```

Serves Halogen's dev-time MCP server, named `halogen`, over stdio in the booted app, for a coding agent: the docs of your version, the resources and their policies, the pages' schemas and the doctor's report. Every tool is read-only and never reads a record. Outside `APP_ENV` `local` and `testing` it lists no tool and answers an error that says why. See [Building with coding agents](../getting-started/coding-agents.md).

## `halogen:openapi`

```shell
laravel halogen:openapi
```

Writes the OpenAPI 3.1 document that `GET {panel}/api/openapi.json` serves to a file, for CI and client generators. See [Serve an HTTP API](../ai-and-apis/http-api.md).

## See also

- How-to: [Installation](../getting-started/installation.md)
- How-to: [Customize the generators](../extending/generators.md)
- How-to: [Run queue workers, the scheduler and pruning](../production/workers.md)
- Reference: [Boot checks and errors](boot-errors.md)
