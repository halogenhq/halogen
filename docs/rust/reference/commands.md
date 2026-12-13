---
title: Console commands
description: Find command syntax, generator flags, output files and operational behavior.
type: reference
related:
  - reference/index
  - extending/generators
  - concepts/type-safety
  - concepts/writes
prerequisites:
  - concepts/schema-and-renderers
---

The panel's commands run through the application's console, as `laravel <command>` or `cargo run -- <command>`. The installer and the generators need the `generators` feature, and `--help` lists the arguments of the release you run. Two integrations document their own commands: `halogen:mcp`, the development MCP server, on [Build with coding agents](../getting-started/coding-agents.md#register-the-inspection-server), and `halogen:openapi`, which exports the API's description, on [Serve an HTTP API](../integrations/http-api.md#export-the-api-description).

## The flags every generator shares

A generator that reads a model follows the `mod` declarations and re-exports to its file, sorts the declarations it inserts and formats what it writes with the application's rustfmt settings. It refuses a flag that doesn't apply to the kind you chose. Actions, imports and widgets aren't generated from columns, and the tenant pages have rules of their own for their model. [Customize the generators](../extending/generators.md) overrides the templates they write from.

| Flag | Short | Does |
|---|---|---|
| `--model <MODEL>` | | The model that the code is for, such as `Product`. A command that also takes the model as its argument needs both to name the same one. |
| `--path <FILE>` | | The model's file, relative to the application, when the `mod` declarations from `src/lib.rs` don't lead to it |
| `--generate` | `-G` | Fills the generated code in from the model's columns |
| `--force` | `-F` | Overwrites the files that the command writes, which it otherwise leaves as they are |

## Installation [#halogeninstall]

`halogen:install`

Write the admin module, the dashboard, the access policy, the provider's registration, the boot test and the command that creates users. The installer turns on `contract-checks` in the development dependencies, keeps every file that exists, and prints the edits it can't make safely for you to apply. A storage flag writes an exported model and its migration, then prints the calls that register it. A store that belongs to users takes the type of the user's key and cascades when the user is deleted.

```shell
laravel halogen:install
```

| Flag | Also writes |
|---|---|
| `--notifications` | The model and migration of the users' [database notifications](../notifications/database.md) |
| `--saved-views` | The model and migration of the lists' [saved views](../tables/saved-views.md) |
| `--activity-log` | The model and migration of the [activity log](../resources/activity-log.md) |
| `--discussions` | The model and migration of [discussions](../realtime/discussions.md) on records and pages |
| `--collaboration` | The model and migration of the [collaborative fields'](../realtime/collaborative-editing.md) drafts |
| `--imports` | The migrations of the workflow tables, unless a migration declares them with `workflow::tables!` already, and of the `imported_rows` table that the [imports](../resources/imports.md) run in, with a note when the job batch tables or the database notifications are missing |
| `--ai` | The models and migrations of the [personal access tokens](../integrations/access.md) and of the [OAuth server's](../integrations/oauth.md) clients, consents, codes and tokens |
| `--agents` | The `halogen` agent skill in `.agents/skills/halogen/`, which links the site's index and each page's Markdown for your version, and prints the command that registers the [development MCP server](../getting-started/coding-agents.md#register-the-inspection-server) with your agent |

## User creation [#makehalogen-user]

`make:halogen-user`

Create a user through the command that the installer writes into your application. The command asks for each value you leave out, hides the password as you type it, and checks the email's format, that no user has it, and the password's rules. When the installer can't fill a column that `User` requires, such as Shop's role, it prints the code for you to complete.

```shell
laravel make:halogen-user --name "Olivia Martin" --email admin@example.com --verified
```

| Flag | Does |
|---|---|
| `--name <NAME>` | The user's name, when `User` has a `name` column |
| `--email <EMAIL>` | The address that the user logs in with |
| `--password <PASSWORD>` | The password. Without it, the command asks and hides what you type. |
| `--verified` | Marks the address as verified, when `User` has an `email_verified_at` column |

## Resource generation [#makehalogen-resource]

`make:halogen-resource`

Write and export a resource, keep the model's policy when it has one, and register the resource on the panel. The model's file stays as it is. Without a model or `--all`, the command asks for one. The form and the table follow the types of the model's columns, and the tests hold a smoke test and a snapshot of the schema for each role.

```shell
laravel make:halogen-resource Product --generate
```

| Argument or flag | Does |
|---|---|
| `MODEL` | The model, such as `Product` |
| `--record-title-attribute <COLUMN>` | The column that labels each record, such as `sku`. Without it, a text column such as `name` or `title` does. |
| `--view` | Authorizes the View page with the policy's own `view` method rather than `update` |
| `--simple` | Writes a [simple resource](../resources/simple-resources.md), whose list creates and edits in modals |
| `--all` | Writes a resource for every model that has none. Takes no model, `--path` or `--record-title-attribute`. |
| `-G`, `--generate` | Fills the form, the table and the filters from the columns, writes a relation manager for each `#[has_many]` or `#[belongs_to_many]` relation, and writes `tests/products_resource.rs` with a smoke test and a schema snapshot |

## Relation manager generation [#makehalogen-relation-manager]

`make:halogen-relation-manager`

Write a relation manager from the owner model and the relation's name, for a has-many, has-one or belongs-to-many relation, and register it on the owner's resource.

```shell
laravel make:halogen-relation-manager Customer orders
```

## Exporter generation [#makehalogen-exporter]

`make:halogen-exporter`

Add the resource's export method over the columns of its table, or with `--generate` over the model's other columns as well.

```shell
laravel make:halogen-exporter Order --xlsx
```

| Flag | Does |
|---|---|
| `--xlsx` | Writes an Excel workbook, which the queue writes and a database notification links to, rather than a CSV file streamed as it's written |
| `-G`, `--generate` | Adds the model's other columns |

## Importer generation [#makehalogen-importer]

`make:halogen-importer`

Add the resource's import method from the writable fields of its form. Every imported value goes through that form, so the command refuses to generate from any other column.

```shell
laravel make:halogen-importer Customer
```

## Page generation [#makehalogen-page]

`make:halogen-page`

Write one kind of page and register it. A schema page comes with its tests, and a custom page with its component for the renderer and, when the application has none, the asset module's setup. The tenant's registration and profile take the tenant's model from a name such as `RegisterStore` or from `--model`, and refuse `--path` and `--generate`.

```shell
laravel make:halogen-page StoreSettings --form
```

| Flag | Writes |
|---|---|
| `--form` | A schema page whose form `mount` fills and `submit` saves, with a test that saves it |
| `--read-only` | A schema page whose entries show what `mount` reads |
| `--custom` | A [custom page](../pages/custom-pages.md) and its component for the panel's renderer, with the asset module and its build when the application has none |
| `--custom --element` | A custom page whose component is a [custom element](../extending/custom-elements.md) |
| `--profile` | The user's [profile](../users-and-access/profile.md) |
| `--registration` | The page where guests [sign up](../users-and-access/registration.md) |
| `--tenant-registration` | The page that registers a [tenant](../tenancy/tenant-pages.md), with the user as its member |
| `--tenant-profile` | The current tenant's profile |
| `--panel <PANEL>` | Puts the page in another panel's module, named by its ID type, such as `Wholesale`, rather than the admin panel's |

## Panel generation [#makehalogen-panel]

`make:halogen-panel`

Write the panel's module, its ID type and its path from its name, and register it in the application. The panel's renderer is the one that `HalogenServiceProvider` names.

```shell
laravel make:halogen-panel Wholesale
```

## Cluster generation [#makehalogen-cluster]

`make:halogen-cluster`

Write a cluster type into the admin panel's cluster module. A resource or a page joins it through its cluster declaration, and takes the cluster's navigation group and URL prefix.

```shell
laravel make:halogen-cluster Catalog
```

## Widget generation [#makehalogen-widget]

`make:halogen-widget`

Write a widget into the admin panel's widgets module and add it to the home dashboard, unless you leave it off. A stats or chart widget can count a model, a table widget lists a resource's records, and the widget's name comes from its type.

```shell
laravel make:halogen-widget RecentOrders --table --resource OrderResource
```

| Flag | Writes |
|---|---|
| `--stats` | A stats overview, the default kind. With `--model`, the model's count. |
| `--chart` | A line chart. With `--model`, the records created each day. |
| `--table` | A table of the records of the resource that `--resource` names |
| `--resource <RESOURCE>` | The table widget's resource, such as `OrderResource`. Only with `--table`. |
| `--model <MODEL>` | The model that a stats or chart widget counts. A table widget reads its resource's model and refuses `--model` and `--path`. |
| `--without-dashboard` | Leaves the widget off the dashboard, for a resource's page |

## Component generation [#makehalogen-component]

`make:halogen-component`

Write the component's Rust props and its component for the renderer, register it in the asset module and describe its props in a `.schema.json`. When the application has no asset module, the command also writes the Vite configuration, the build and watch scripts and the panel's registration, and lists the commands that install the dependencies and build. The element kinds write browser code that needs no framework.

```shell
laravel make:halogen-component StockGauge --column
```

| Flag | Writes |
|---|---|
| (none) | A form field |
| `--column` | A table column |
| `--entry` | An infolist entry |
| `--element` | A framework-free custom element in `public/halogen/components/`, registered in `public/halogen/elements.js`, which needs no build |
| `--element --widget` | A widget's content, as a custom element |
| `--element --hook` | A render hook's component, as a custom element |

## Action generation [#makehalogen-action]

`make:halogen-action`

Write the action's module and its test. The resource gives the action its model and policy, and the output names the method that places it. Name a resource or a page; without either, the command asks what runs the action.

```shell
laravel make:halogen-action MarkAsShipped --resource OrderResource
```

| Flag | Does |
|---|---|
| `--resource <RESOURCE>` | The resource whose rows the action runs on |
| `--bulk` | Runs on the records selected in the resource's table. Needs `--resource`. |
| `--page <PAGE>` | The schema page or custom page whose header runs the action. Not with `--resource`. |
| `--input` | Gives the action an input struct, which its modal asks for |

## Theme generation [#makehalogen-theme]

`make:halogen-theme`

Write the entry of the Tailwind stylesheet and register its built URL on the panel. The command prints what installs the CLI and the renderer's package and compiles the theme, for you to run.

```shell
laravel make:halogen-theme
```

## Plugin generation [#makehalogen-plugin]

`make:halogen-plugin`

Write a plugin of the application in `src/admin/plugins/`, with its config section, its embedded asset module, its registration on the panel and a conformance test. With `--crate`, the command writes a plugin crate instead, which publishes as it is and serves a panel of any user type and ID.

```shell
laravel make:halogen-plugin Reviews
```

| Flag | Does |
|---|---|
| `--crate` | Writes the crate `packages/halogen-<name>`: its manifest with crates.io's metadata, the library, the asset module in `dist`, its tests on Halogen's plugin harness, the README, the changelog, the licences, and the CI and release workflows. It adds nothing to the application, and prints the commands that add it. |
| `--vendor <VENDOR>` | Names a community plugin's crate `<vendor>-halogen-<name>`. Only with `--crate`. |
| `--repository <URL>` | The crate's repository, which its manifest names and crates.io links to. Only with `--crate`. |
| `--element` | Writes the asset module as custom elements, with a notice at the end of the sidebar's navigation, so that the plugin runs under every renderer. Without it, the module is the panel's renderer's, and a crate builds it with the renderer's Vite template. |

[Package and publish a plugin](../plugins/publish.md) walks through the crate.

## Generator templates [#halogenstubs]

`halogen:stubs`

Copy the server's and the renderer's generator templates to `stubs/halogen`, which the generators prefer from then on. Running it again leaves the files that exist as they are, unless you pass `--force`.

```shell
laravel halogen:stubs
```

## Release inspection [#halogendoctor]

`halogen:doctor`

Inspect each registered panel's database, its runtime settings and the tables that its features need, and list its plugins. The report has a heading for each panel, with its findings, its plugins with their versions, schema versions, asset modules and config sections, and each resource's policy mapping and findings. Run it after the migrations. An error while inspecting fails either mode. [Check a release with halogen:doctor](../deployment/doctor.md) explains each finding.

```shell
laravel halogen:doctor --strict
```

```rust,no_run,test_harness {title="tests/doctor.rs"}
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_shop_passes_the_doctor(app: Application) {
    app.command("halogen:doctor --strict").await.assert_successful();
}
```

| Flag | Does |
|---|---|
| `--strict` | Exits with `1` when it finds a problem. Without it, the doctor only advises and exits with `0`. |
| `--json` | Prints the report as one JSON document on the standard output: `panels`, each with its `id`, `findings`, `plugins` and `resources`, and `problems`, the count of findings |

## Retention cleanup [#halogenprune]

`halogen:prune`

Remove the expired files and the stored records past their retention, across every panel. An error is reported while the rest of the cleanup goes on, and any failure exits with `1`, so schedule the command hourly and watch for failed runs.

```shell
laravel halogen:prune
```

```rust,standalone_crate {title="src/schedule.rs"}
use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("halogen:prune").hourly();
}
# fn main() {}
```

| Data | Removed when |
|---|---|
| Temporary uploads | Unclaimed for 24 hours |
| Export and import files, and the imports' row receipts | Older than `exports_retention`, one week by default |
| Activity entries | Older than `activity_log_retention`; kept when it is unset |
| Record discussions | Their record was deleted |
| Collaborative drafts | Idle beyond `collaboration_draft_retention`, 30 days by default |
| Personal access tokens and OAuth codes and tokens | Expired or revoked more than one day ago |
| Assistant conversations | Older than `Assistant::retention(..)` |

## Maintenance mode [#halogendown]

`halogen:down`

Hold every panel of the application in maintenance until `halogen:up`. Each panel request answers `503` with the panel's maintenance page, or with JSON for a request that expects it, and the readiness route, the MCP endpoint and the OAuth endpoints answer a bare `503`. The command writes a marker to the default cache store, which the web servers must share, and refuses the `memory` and `discard` stores. Running it again replaces the earlier flags and secret. [Hold the panels in maintenance](../deployment/deployment.md#hold-the-panels-in-maintenance) places it in a release.

```shell
laravel halogen:down --with-secret --retry=60
```

| Flag | Does |
|---|---|
| `--with-secret` | Generates the bypass secret, 32 letters and digits, and prints the URL that opens a panel with it |
| `--secret <SECRET>` | Takes the bypass secret you give, of letters, digits, `-` and `_`. Not with `--with-secret`. |
| `--retry <SECONDS>` | The `Retry-After` header of each `503` |
| `--refresh <SECONDS>` | The `Refresh` header, after which a browser reloads the maintenance page |

Opening `{panel}/{secret}` sets an encrypted cookie that lets that browser past the maintenance page for 12 hours. The cache keeps the secret's SHA-256 hash alone.

## End of maintenance [#halogenup]

`halogen:up`

Remove the marker that `halogen:down` wrote. The panels answer again, and the readiness route inspects the release. Outside maintenance the command changes nothing.

```shell
laravel halogen:up
```

## See also

- How-to: [Customize the generators](../extending/generators.md)
- How-to: [Deploy a panel](../deployment/deployment.md)
- How-to: [Check a release with halogen:doctor](../deployment/doctor.md)
- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
- Testing: [Smoke-test every resource](../testing/smoke-tests.md)
