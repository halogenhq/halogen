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

Run panel commands through the application console with `laravel <command>` or `cargo run -- <command>`. Installation and generators require the `generators` capability. Use `--help` for arguments matched to your release. The integrations' own commands are on their pages: `halogen:mcp`, the development MCP server, on [Build with coding agents](../getting-started/coding-agents.md#register-the-inspection-server), and `halogen:openapi`, the API document's export, on [Serve an HTTP API](../integrations/http-api.md#export-the-api-description).

## The flags every generator shares

Model-reading generators follow module declarations and re-exports, sort inserted declarations and format with the application's rustfmt settings. Flags that don't apply to the selected kind are rejected. Actions, imports and widgets reject generation from columns; tenant page kinds have their own model rules. [Customize the generators](../extending/generators.md) overrides the templates they write from.

| Flag | Short | Does |
|---|---|---|
| `--model <MODEL>` | | The model the generated code is for, such as `Product`. When the command takes the model as its argument too, both must name the same one. |
| `--path <FILE>` | | The model's file, relative to the app, when the `mod` declarations from `src/lib.rs` don't lead to it |
| `--generate` | `-G` | Fills the generated code in from the model's columns |
| `--force` | `-F` | Overwrites the files the command writes, which it otherwise leaves alone |

## Installation [#halogeninstall]

`halogen:install`

Create the admin module, dashboard, access policy, provider registration, boot test and user-creation command. The installer enables `contract-checks` in development dependencies. Existing files are retained; edits that the installer can't make safely are printed for you to apply. Storage flags create exported models and migrations, then print registration calls. User-owned stores match the user key and cascade on deletion.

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
| `--ai` | The models and migrations of the [personal access tokens](../integrations/access.md) and the [OAuth server's](../integrations/oauth.md) clients, consents, codes and tokens |
| `--assistant` | The model and the `halogen_conversations` migration of the [assistant's](../integrations/assistant.md) conversations |
| `--agents` | The `halogen` agent skill in `.agents/skills/halogen/`, with links to the version-matched site index and per-page Markdown, and prints the command that registers the [development MCP server](../getting-started/coding-agents.md#register-the-inspection-server) with your agent |

## User creation [#makehalogen-user]

`make:halogen-user`

Create a user through the application-specific generated command. Missing values are prompted and password input is hidden. Email format, uniqueness and password rules are validated. If installation can't fill a required field such as Shop's role, it prints source for you to complete.

```shell
laravel make:halogen-user --name "Olivia Martin" --email admin@example.com --verified
```

| Flag | Does |
|---|---|
| `--name <NAME>` | The user's name. Present when `User` has a `name` column. |
| `--email <EMAIL>` | The address the user logs in with |
| `--password <PASSWORD>` | The password. Without it, the command asks and hides what you type. |
| `--verified` | Marks the address as verified. Present when `User` has an `email_verified_at` column. |

## Resource generation [#makehalogen-resource]

`make:halogen-resource`

Create and export a resource, retain an existing policy and register it on the panel. The model file is untouched. Without a model or `--all`, the command prompts. Generated forms and tables follow model column types; generated tests include smoke and role-schema coverage.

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

Pass the owner model and the relation's name. The generator registers the manager on the owner's resource and supports has-many, has-one and belongs-to-many relationships.

```shell
laravel make:halogen-relation-manager Customer orders
```

## Exporter generation [#makehalogen-exporter]

`make:halogen-exporter`

Add the resource's export method using its table columns. Generation can add other model columns; XLSX output uses queued delivery and a database notification.

```shell
laravel make:halogen-exporter Order --xlsx
```

| Flag | Does |
|---|---|
| `--xlsx` | Writes an Excel workbook, which a queue writes and a database notification links to, rather than a CSV file streamed as it's written |
| `-G`, `--generate` | Adds the model's other columns |

## Importer generation [#makehalogen-importer]

`make:halogen-importer`

Add the resource's import method from writable form fields. Generation from arbitrary columns is rejected because imported values pass through that form.

```shell
laravel make:halogen-importer Customer
```

## Page generation [#makehalogen-page]

`make:halogen-page`

Choose one page kind and register the result. Ordinary schema pages receive tests; custom pages receive renderer components and asset setup when absent. Tenant registration and profile infer the tenant model from names such as `RegisterStore`, or accept `--model`; they reject `--path` and `--generate`.

```shell
laravel make:halogen-page StoreSettings --form
```

| Flag | Writes |
|---|---|
| `--form` | A schema page whose form `mount` fills and `submit` saves, with a test that saves it |
| `--read-only` | A schema page whose entries show what `mount` reads |
| `--custom` | A [custom page](../pages/custom-pages.md) and its component for the panel's renderer, with the asset module and its build when the app has none |
| `--custom --element` | A custom page whose component is a [custom element](../extending/custom-elements.md) |
| `--profile` | The user's [profile](../users-and-access/profile.md) |
| `--registration` | The page where guests [sign up](../users-and-access/registration.md) |
| `--tenant-registration` | The page that registers a [tenant](../tenancy/tenant-pages.md), with the user as its member |
| `--tenant-profile` | The current tenant's profile |
| `--panel <PANEL>` | Puts the page in another panel's module, by its ID type, such as `Wholesale`. The admin panel by default. |

## Panel generation [#makehalogen-panel]

`make:halogen-panel`

Create the panel module, ID type and path derived from its name, then register it in the application. The renderer comes from `HalogenServiceProvider`.

```shell
laravel make:halogen-panel Wholesale
```

## Cluster generation [#makehalogen-cluster]

`make:halogen-cluster`

Create a cluster type in the admin cluster module. Resources and pages join through their cluster declaration, which supplies the navigation group and URL prefix.

```shell
laravel make:halogen-cluster Catalog
```

## Widget generation [#makehalogen-widget]

`make:halogen-widget`

Create a widget under the admin widgets module and add it to the home dashboard unless excluded. Stats and charts may infer aggregates from a model; table widgets require a resource. Generated widgets derive their stable names.

```shell
laravel make:halogen-widget RecentOrders --table --resource OrderResource
```

| Flag | Writes |
|---|---|
| `--stats` | A stats overview, the default. With `--model`, the model's count. |
| `--chart` | A line chart. With `--model`, the records created each day. |
| `--table` | A table of a resource's records, which `--resource` names |
| `--resource <RESOURCE>` | The table widget's resource, such as `OrderResource`. Only with `--table`. |
| `--model <MODEL>` | The model a stats or chart widget counts. A table widget reads its resource's model and refuses `--model` and `--path`. |
| `--without-dashboard` | Leaves the widget off the dashboard, for a resource's page |

## Component generation [#makehalogen-component]

`make:halogen-component`

Create Rust props and the renderer component, register it in the asset module and describe props in `.schema.json`. If needed, create the Vite configuration, build and watch scripts and panel registration. The output lists dependency and build commands. Element variants write framework-free browser code.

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

Create the action module and its test. Resource metadata supplies model and policy; output tells you which placement method to add. Choose a resource or page target. Without either, the command asks you to name what runs the action.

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

Create the Tailwind stylesheet entry and register its built URL on the panel. Follow the printed commands to install the CLI and renderer package, then compile the theme.

```shell
laravel make:halogen-theme
```

## Plugin generation [#makehalogen-plugin]

`make:halogen-plugin`

Create a plugin of the application in `src/admin/plugins/`, with its config section, its embedded asset module, its registration on the panel and a conformance test. With `--crate`, write a plugin crate that publishes as it is instead, whose plugin serves a panel of any user type and ID.

```shell
laravel make:halogen-plugin Reviews
```

| Flag | Does |
|---|---|
| `--crate` | Writes the crate `packages/halogen-<name>`: its manifest with crates.io's metadata, the library, the asset module in `dist`, its tests on Halogen's plugin harness, README, changelog, licences, and CI and release workflows. It adds nothing to the application, and prints the commands that add it. |
| `--vendor <VENDOR>` | Names a community plugin's crate `<vendor>-halogen-<name>`. Only with `--crate`. |
| `--repository <URL>` | The crate's repository, which its manifest names and crates.io links to. Only with `--crate`. |
| `--element` | Writes the asset module as custom elements, with a notice at the end of the sidebar's navigation, so the plugin runs under every renderer. Without it, the module is the panel's renderer's, and a crate builds it with the renderer's Vite template. |

[Package and publish a plugin](../plugins/publish.md) walks through the crate.

## Generator templates [#halogenstubs]

`halogen:stubs`

Copy server and renderer generator templates to `stubs/halogen`. Future generation prefers these overrides. Repeated runs preserve existing files unless `--force` is passed.

```shell
laravel halogen:stubs
```

## Release inspection [#halogendoctor]

`halogen:doctor`

Inspect every registered panel's database and runtime settings, and list its plugins. The report holds each panel's findings, its plugins with their versions, schema versions, asset modules and config sections, and each resource's policy mapping and findings; several panels receive separate headings. Run it after migrations. Inspection errors can fail either mode. [Check a release with halogen:doctor](../deployment/doctor.md) explains each finding.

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
| `--strict` | Exits with `1` when it finds a problem. Without it the doctor only advises and exits with `0`. |
| `--json` | Prints the report as one JSON document on the standard output: `panels`, each with its `id`, `findings`, `plugins` and `resources`, and `problems`, the count of findings |

## Retention cleanup [#halogenprune]

`halogen:prune`

Remove expired files and configured storage records across every panel. Errors are reported while other cleanup continues; any failure produces exit code one. Schedule hourly and monitor failed runs.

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

| Data | Removal rule |
|---|---|
| Temporary uploads | Unclaimed for 24 hours |
| Export and import files, and imported-row tracking | Older than `exports_retention`, default one week |
| Activity entries | Older than `activity_log_retention`; kept indefinitely when unset |
| Record discussions | The associated record has been deleted |
| Collaborative drafts | Idle beyond `collaboration_draft_retention`, default 30 days |
| Personal access tokens and OAuth codes and tokens | Expired or revoked more than one day ago |
| Assistant conversations | Older than `Assistant::retention(..)` |

## Maintenance mode [#halogendown]

`halogen:down`

Put every panel of the application in maintenance mode until `halogen:up`. Each panel request answers `503` with the panel's maintenance page, or with JSON for a request that expects it; the readiness route, the MCP endpoint and the OAuth endpoints answer a bare `503`. The command writes a marker to the default cache store, which the web servers must share, and refuses the `memory` and `discard` stores. Running it again replaces the earlier flags. [Hold the panels in maintenance](../deployment/deployment.md#hold-the-panels-in-maintenance) places it in a release.

```shell
laravel halogen:down --secret=deploy-4f1c --retry=60
```

| Flag | Does |
|---|---|
| `--secret <SECRET>` | Opening `{panel}/{secret}` sets an encrypted cookie that lets that browser through for 12 hours. Letters, digits, `-` and `_`; the cache keeps its SHA-256 hash. |
| `--retry <SECONDS>` | The `Retry-After` header of each `503` |
| `--refresh <SECONDS>` | The `Refresh` header, after which a browser reloads the maintenance page |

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
