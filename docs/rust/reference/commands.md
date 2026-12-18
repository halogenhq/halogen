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

Run commands from your application with `laravel <command>` or `cargo run -- <command>`. Append `--help` for the flags your release accepts.

| Task | Command |
|---|---|
| Set up the panel and its first account | [`halogen:install`](#halogeninstall), [`make:halogen-user`](#makehalogen-user) |
| Generate a resource and related code | [`make:halogen-resource`](#makehalogen-resource) and the generators below |
| Inspect a release or remove expired data | [`halogen:doctor`](#halogendoctor), [`halogen:prune`](#halogenprune) |
| Write the files that render pages on the server | [`halogen:ssr`](#halogenssr) |
| Start or end maintenance | [`halogen:down`](#halogendown), [`halogen:up`](#halogenup) |
| Inspect an application from a coding agent | [`halogen:mcp`](#halogenmcp) |
| Export the HTTP API description | [`halogen:openapi`](../integrations/http-api.md#export-the-api-description) |

## The flags every generator shares

The installer and generators need the `generators` feature, enabled by default. A generator follows module declarations and re-exports from `src/lib.rs`, sorts the declarations it inserts and uses your application's rustfmt settings. [Custom templates](../extending/generators.md) control the files it writes.

| Flag | Use |
|---|---|
| `--model <MODEL>` | Name the model, such as `Product`. If you also pass a positional model, both names must agree. |
| `--path <FILE>` | Supply an application-relative model file when the module declarations don't lead to it. |
| `-G`, `--generate` | Build declarations from model columns. |
| `-F`, `--force` | Replace files or methods that the generator would otherwise preserve. |

Each generator rejects flags that don't apply. Actions, widgets and importers don't support generation from columns. Tenant pages have their own model rules.

## Installation [#halogeninstall]

`halogen:install` writes the admin module, dashboard, policy, provider registration, boot test and user creation command. It enables `contract-checks` for development, preserves existing files and prints any edits you need to complete.

```shell
laravel halogen:install
```

Storage flags add models and migrations and print the registration calls. A user-owned store follows the user's key type and cascades on user deletion.

| Flag | Additional output |
|---|---|
| `--notifications` | [Database notifications](../notifications/database.md) |
| `--saved-views` | [Saved list views](../tables/saved-views.md) |
| `--activity-log` | [Activity entries](../resources/activity-log.md) |
| `--discussions` | [Record and page messages](../realtime/discussions.md) |
| `--collaboration` | Drafts for [collaborative fields](../realtime/collaborative-editing.md) |
| `--imports` | [Import receipts](../resources/imports.md) in `imported_rows` and workflow tables unless a migration already uses `workflow::tables!`. Check the output for missing batch tables or notifications. |
| `--ai` | [Personal tokens](../integrations/access.md) and [OAuth](../integrations/oauth.md) clients, consents, codes and tokens |
| `--agents` | The [agent skill](../getting-started/coding-agents.md#install-the-skill) in `.agents/skills/halogen/`. It also prints the command that starts the development server. |

## User creation [#makehalogen-user]

`make:halogen-user` runs the command the installer wrote into your application. It prompts for missing values, checks email format and uniqueness and validates the password. Complete the generated code if the installer reports required columns such as Shop's role.

```shell
laravel make:halogen-user --name "Olivia Martin" --email admin@example.com --verified
```

| Flag | Value |
|---|---|
| `--name <NAME>` | Display name when the model has a `name` column |
| `--email <EMAIL>` | Login address |
| `--password <PASSWORD>` | Account password. Omit it for a hidden prompt. |
| `--verified` | Set the verification time on a model with `email_verified_at`. |

## Resource generation [#makehalogen-resource]

`make:halogen-resource` exports and registers a resource. It uses the model's existing policy when available and leaves the model file intact. Without a model or `--all`, it prompts for the model.

```shell
laravel make:halogen-resource Product --generate
```

| Argument or flag | Effect |
|---|---|
| `MODEL` | Choose the model to manage. |
| `--record-title-attribute <COLUMN>` | Choose a record label such as `sku`. The default uses a text column such as `name` or `title`. |
| `--view` | Check `view` independently of `update` for the View page. |
| `--simple` | Open Create and Edit in [list modals](../resources/simple-resources.md). |
| `--all` | Cover models without resources. Omit the model, `--path` and `--record-title-attribute`. |
| `-G`, `--generate` | Populate fields, columns and filters. Generate managers for has-many and belongs-to-many relations and a smoke test and schema snapshot in `tests/products_resource.rs` for Product. |

Run migrations first so the generator can read column lengths and unique indexes. Review the generated roles and factories against your policy.

## Relation manager generation [#makehalogen-relation-manager]

`make:halogen-relation-manager` takes the owner model and relation name. It registers the manager on the owner's resource. Use it for has-many, has-one or belongs-to-many relations.

```shell
laravel make:halogen-relation-manager Customer orders
```

## Exporter generation [#makehalogen-exporter]

`make:halogen-exporter` adds an export method to the resource. By default the export uses the table columns and streams CSV within the row limit.

```shell
laravel make:halogen-exporter Order --xlsx
```

Use `--xlsx` for a queued Excel workbook with a download link in a database notification. Use `-G` or `--generate` to include additional model columns.

## Importer generation [#makehalogen-importer]

`make:halogen-importer` adds the resource's import method. It reads writable form fields because imported values go through the form. Add a missing input to the form before generating the import.

```shell
laravel make:halogen-importer Customer
```

## Page generation [#makehalogen-page]

`make:halogen-page` writes and registers a page. Schema pages include tests. Custom pages include the renderer component and asset module setup when needed.

```shell
laravel make:halogen-page StoreSettings --form
```

| Flag | Result |
|---|---|
| `--form` | A form populated by `mount`, saved by `submit` and exercised by a save test |
| `--read-only` | Entries displaying the values from `mount` |
| `--custom` | A [custom page](../pages/custom-pages.md) and renderer component |
| `--custom --element` | A custom page drawn by a [custom element](../extending/custom-elements.md) |
| `--profile` | The signed-in user's [profile](../users-and-access/profile.md) |
| `--registration` | A [sign-up page](../users-and-access/registration.md) for guests |
| `--tenant-registration` | A [tenant registration page](../tenancy/tenant-pages.md) that adds the user as a member |
| `--tenant-profile` | A profile for the selected tenant |
| `--panel <PANEL>` | Registration in the module for the named panel ID type, such as `Wholesale` |

Choose one page kind. Tenant pages infer the model from a name such as `RegisterStore` or take `--model`. They reject `--path` and `--generate`.

## Panel generation [#makehalogen-panel]

`make:halogen-panel` derives a module, ID type and path from the supplied name. It registers the panel in your application and uses the renderer selected for the commands.

```shell
laravel make:halogen-panel Wholesale
```

## Cluster generation [#makehalogen-cluster]

`make:halogen-cluster` adds a type to the admin panel's cluster module. Name the cluster on each participating resource or page to share its navigation group and URL prefix.

```shell
laravel make:halogen-cluster Catalog
```

## Widget generation [#makehalogen-widget]

`make:halogen-widget` writes to the admin widgets module. It derives the widget name from the type and places it on the home dashboard by default.

```shell
laravel make:halogen-widget RecentOrders --table --resource OrderResource
```

| Flag | Result |
|---|---|
| `--stats` | A stats overview, the default. With a model, it shows a count. |
| `--chart` | A line chart. With a model, it counts records created each day. |
| `--model <MODEL>` | Source for stats or a chart |
| `--table` | Records from the resource passed to `--resource`. Omit `--model` and `--path`. |
| `--resource <RESOURCE>` | Resource type for a table widget only |
| `--without-dashboard` | Leave placement to a resource page or another dashboard. |

## Component generation [#makehalogen-component]

`make:halogen-component` writes Rust props, a `.schema.json` definition and browser code. It registers the component in the asset module. For a first module it also supplies Vite settings, build and watch scripts, panel registration and setup commands.

```shell
laravel make:halogen-component StockGauge --column
```

| Flag | Result |
|---|---|
| None | Form field |
| `--column` | Table column |
| `--entry` | Infolist entry |
| `--element` | A custom element in `public/halogen/components/` registered by `public/halogen/elements.js`, with no build step |
| `--element --widget` | Widget content |
| `--element --hook` | Render hook component |

## Action generation [#makehalogen-action]

`make:halogen-action` writes the action module and a test. It prompts for a target if you omit one. Check the output for the method that places the action.

```shell
laravel make:halogen-action MarkAsShipped --resource OrderResource
```

| Flag | Use |
|---|---|
| `--resource <RESOURCE>` | Take the record model and policy from a resource. |
| `--bulk` | Run on selected records. Requires `--resource`. |
| `--page <PAGE>` | Place the action in a schema or custom page header. Omit `--resource`. |
| `--input` | Generate a typed input struct for a modal. |

## Theme generation [#makehalogen-theme]

`make:halogen-theme` creates a Tailwind entry and registers the built stylesheet URL. Follow the printed commands to install the CLI and renderer package and compile the theme.

```shell
laravel make:halogen-theme
```

Supply a name and `--crate` for a reusable theme, a repository under `packages/` with its crate in `rust/`, its npm package in `ui/` and its CI, release and compatibility workflows. Use `--vendor` and `--repository` with that form to specify the publisher and repository.

## Icon set generation [#makehalogen-icon-set]

`make:halogen-icon-set` creates the repository of an [icon set](../panels/icons.md#icon-sets) under `packages/`, with its crate in `rust/` and no frontend. A trailing `Icons` in the name is dropped, so `Phosphor` and `PhosphorIcons` both write `packages/halogen-phosphor-icons`, whose set has the ID `phosphor-icons`.

```shell
laravel make:halogen-icon-set Phosphor --repository https://github.com/acme/halogen-phosphor-icons
```

| Argument or flag | Effect |
|---|---|
| `<NAME>` | The set, such as `Phosphor`, which names its type and its crate. |
| `--vendor <VENDOR>` | Name the crate `<vendor>-halogen-<name>-icons`, whose ID keeps the vendor. |
| `--repository <URL>` | Record the repository URL in the crate manifest. |

The crate's `icons.json` starts with a square for each place where a panel shows an icon of its own, each named under the set's ID, and its `IconSet` gives every alias one of them. Its test runs `assert_icon_set_conforms` and boots a panel that adds the set. The repository holds the README, the changelog, the licence, and the CI, release and compatibility workflows, the last of which runs the plugin directory's `icon-set` check. The command prints the line that adds the crate to your application and the `.icon_set::<..>()` call for your panel.

## Plugin generation [#makehalogen-plugin]

`make:halogen-plugin` creates an application plugin under `src/admin/plugins/`. It includes a configuration section, embedded asset module, panel registration and conformance test.

```shell
laravel make:halogen-plugin Reviews
```

| Flag | Effect |
|---|---|
| `--crate` | Create the repository `packages/halogen-<name>` with its crate in `rust/`, its frontend in `ui/`, documentation, license and workflows. The command prints application setup steps. |
| `--vendor <VENDOR>` | Name the crate `<vendor>-halogen-<name>`. |
| `--repository <URL>` | Record the repository URL in the crate manifest. |
| `--migration` | Include the plugin's migration and database checks in CI. |
| `--element` | Use custom elements for the asset module and sidebar notice across renderers. |

Vendor, repository and migration options require `--crate`. The [publishing guide](../plugins/publish.md) covers testing the crate outside your application.

## Generator templates [#halogenstubs]

`halogen:stubs` copies the server and renderer templates to `stubs/halogen`. Generators prefer these local files. Rerunning fills gaps. Pass `--force` to overwrite existing templates.

```shell
laravel halogen:stubs
```

## Release inspection [#halogendoctor]

Run `halogen:doctor` after migrations. It inspects each panel's database and runtime settings. The report lists findings, resource policies, plugin and schema versions, asset modules, configuration sections, each theme with the version of the theme contract it targets, and each icon set by its ID.

```shell
laravel halogen:doctor --strict
```

The default exit status is `0`, whatever the findings. With `--strict`, any finding gives `1`. An inspection error fails either mode. `--advisories` fetches the plugin directory's security advisories and counts each one that names an installed plugin's version as a finding. The command fails when it can't fetch them. Shop enforces a clean report by invoking the strict command through the test application.

::include[../../../rust/examples/shop/docs/reference/tests/samples/commands.rs#reference/commands/17]{meta='title="tests/doctor.rs"'}

Use `--json` for one document on standard output. Each entry in `panels` contains `id`, `findings`, `plugins`, `themes`, `iconSets` and `resources`. The top-level `problems` counts findings and advisories. The [doctor guide](../deployment/doctor.md) explains how to resolve them.

## Coding agents [#halogenmcp]

`halogen:mcp` serves the documentation of the installed version, the panels' declarations and the doctor's findings to a [coding agent](../getting-started/coding-agents.md), as an MCP server over the standard input and output. It takes no flags and runs until the agent closes the input.

```shell
cargo run --features halogen/dev-mcp -- halogen:mcp
```

Only a build with the `dev-mcp` feature has the command. The server lists no tool where `APP_ENV` isn't `local` or `testing`. It exits with `1` when the application writes its log to the standard output.

## Retention cleanup [#halogenprune]

`halogen:prune` removes expired files and stored data across panels. A part that fails is reported, the rest of every panel's cleanup still runs, and the command exits with `1`. An import's files stay while the record of its rows can't be removed, since the files are how the panel knows its imports. One prune runs at a time on servers that share a cache store: another prints that the command is already running and exits with `0`.

```shell
laravel halogen:prune
```

For hourly cleanup, import `laravel::schedule::{self, Schedule}` in `src/schedule.rs` and register the command in the function marked `#[schedule::tasks]`. Monitor the scheduler for failed runs.

::include[../../../rust/examples/shop/docs/reference/tests/samples/commands.rs#reference/commands/19]{meta='title="src/schedule.rs"'}

| Data | When cleanup removes it |
|---|---|
| Temporary uploads | After 24 hours unclaimed |
| Export and import files and import receipts | After `exports_retention`, one week by default |
| Activity entries | After `activity_log_retention`, or kept indefinitely when unset |
| Record discussions | After deletion of the record |
| Collaborative drafts | After `collaboration_draft_retention` without edits, 30 days by default |
| Personal tokens, OAuth codes and tokens | More than a day after expiry or revocation |
| Assistant conversations | After the interval set by `Assistant::retention` |

## Server rendering [#halogenssr]

`halogen:ssr` writes what renders the pages of every panel with `ssr()` to `bootstrap/ssr`: the renderer's `halogen.js`, the panels' messages and asset versions in `halogen.json`, and `app.js`, which Node runs. It keeps an `app.js` that the application wrote. Run it on each deploy, after the application's frontend builds.

```shell
laravel halogen:ssr
```

It exits with `1` when no panel has `ssr()`, and when two that have it use different renderers, since the application has one server. [Render pages on the server](../deployment/server-rendering.md) covers the process that it prepares.

## Maintenance mode [#halogendown]

`halogen:down` puts all panels into [maintenance](../deployment/deployment.md#hold-the-panels-in-maintenance). Web servers must share the default cache store. The command rejects `memory` and `discard`. Running it again replaces the options and secret.

```shell
laravel halogen:down --with-secret --retry=60
```

Panel requests receive `503` with the maintenance page or JSON. Readiness, MCP and OAuth endpoints return a bare `503`.

| Flag | Effect |
|---|---|
| `--with-secret` | Generate 32 letters and digits and print the bypass URL. |
| `--secret <SECRET>` | Supply letters, digits, `-` and `_` instead of generating a secret. |
| `--retry <SECONDS>` | Set `Retry-After` on the response. |
| `--refresh <SECONDS>` | Set `Refresh` so the browser reloads the page. |

Opening `{panel}/{secret}` sets an encrypted bypass cookie for 12 hours. The cache stores only the SHA-256 hash of the secret.

## End of maintenance [#halogenup]

`halogen:up` clears the shared marker. Panel visits resume and the readiness probe checks the release again. If the marker is absent, the command leaves the application unchanged.

```shell
laravel halogen:up
```

## See also

- **How-to** [Customize the generators](../extending/generators.md)
- **How-to** [Deploy a panel](../deployment/deployment.md)
- **How-to** [Check a release with halogen:doctor](../deployment/doctor.md)
- **Explanation** [Types, boot checks and request checks](../concepts/type-safety.md)
- **Testing** [Smoke-test every resource](../testing/smoke-tests.md)
