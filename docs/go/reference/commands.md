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

Run the panel's commands through the application's console: `laravel <command>`, `go run . <command>` or the built binary, `./shop <command>`. `console.New[models.User]()` in `laravel.Options.Packages` registers them, and they read the panels that the application lists beside it. `--help` lists the arguments of the release you run.

| Task | Command |
|---|---|
| Set up the panel and its first account | [`halogen:install`](#halogeninstall), [`make:halogen-user`](#makehalogen-user) |
| Generate a resource and related code | [`make:halogen-resource`](#makehalogen-resource) and the generators below |
| Inspect a release or remove expired data | [`halogen:doctor`](#halogendoctor), [`halogen:prune`](#halogenprune) |
| Write the files that render pages on the server | [`halogen:ssr`](#halogenssr) |
| Inspect an application from a coding agent | [`halogen:mcp`](#halogenmcp) |
| Export the HTTP API's description | [`halogen:openapi`](../integrations/http-api.md#export-the-api-description), with `--panel` and `--output` |
| Hold traffic during a release | [The load balancer](#halogendown), with no command |

## The flags every generator shares

A generator writes into the package of the panel that `--dir` names, `admin` by default, and writes a component for that panel's renderer. It names a model by its type in the `models` package. It refuses a flag that doesn't apply to the kind you chose, and refuses to write over an existing file unless you pass `--force` to a command that takes it. It prints the line that registers what it wrote, for you to add.

| Flag | Short | Does |
|---|---|---|
| `--dir <STRING>` | None | The panel's package directory, and the ID of the panel whose renderer a component is written for, `admin` by default |
| `--model <STRING>` | None | The model's type in the `models` package, such as `Order`, for a command that doesn't take it as its argument |
| `--generate` | None | Fills the generated code in from the model and its table in the database |
| `--force` | `-F` | Replaces the file that the command writes, for the commands that offer it |

## Installation [#halogeninstall]

`halogen:install`

The installer writes the admin panel in `admin/panel.go` and its boot test in `admin/panel_test.go`, each once. The panel's access rule admits users only in the `local` and `testing` environments, and the test's `TestThePanelBoots` runs `halogentest.AssertPanelBoots`.

Each storage flag writes the store's value in the panel's package and its table's migration. The installer then prints the setter that gives the panel the store and the line that adds the migration to `migrations.All`. Run `go mod tidy` after it, which adds the modules that the generated tests import. Once the panel exists, a flag runs without `--renderer`, as `laravel halogen:install --imports`, and writes only what it adds.

```shell
laravel halogen:install --renderer halogenhq.dev/halogen/react
```

| Flag | Also writes |
|---|---|
| `--renderer <STRING>` | The import path of the renderer's package, whose `New` a new panel draws with. A panel that exists needs none. |
| `--notifications` | The store and migration of the users' [database notifications](../notifications/database.md) |
| `--saved-views` | The store and migration of the lists' [saved views](../tables/saved-views.md) |
| `--activity-log` | The store and migration of the [activity log](../resources/activity-log.md) |
| `--discussions` | The store and migration of [discussions](../realtime/discussions.md) on records and pages |
| `--collaboration` | The store and migration of the [collaborative fields'](../realtime/collaborative-editing.md) drafts |
| `--imports` | The migration of the `imported_rows` table that the imports record their rows in, and the line that adds the workflow tables with `workflow.CreateTables` |
| `--ai` | The stores and migrations of the users' [access tokens](../integrations/access.md) and of the [OAuth server](../integrations/oauth.md), and the MCP server that they reach |
| `--agents` | The [agent skill](../getting-started/coding-agents.md#install-the-skill) in `.agents/skills/halogen`. It also prints the command that starts the development server. |

## User creation [#makehalogen-user]

`make:halogen-user`

The command creates a user who logs in to the panel. It asks for each value you leave out and hides the password as you type it. It checks the email's format, that no user has it yet, and the password's rules.

```shell
laravel make:halogen-user --name "Olivia Martin" --email admin@example.com --verified
```

| Flag | Does |
|---|---|
| `--name <STRING>` | The user's name |
| `--email <STRING>` | The email address that the user logs in with |
| `--password <STRING>` | The user's password. Without it, the command asks for it and hides what you type. |
| `--verified` | Marks the user's email address as verified |

## Resource generation [#makehalogen-resource]

`make:halogen-resource`

The command writes a resource over a model of the `models` package and prints the line that registers it on the panel. With `--generate`, the form's fields and the table's columns follow the model's fields and its table in the database, and each has-many and belongs-to-many relation gets a relation manager. The command leaves out a password and the columns that the model keeps out of JSON with `json:"-"`, and names them as it does.

```shell
laravel make:halogen-resource Product --generate
```

| Flag | Does |
|---|---|
| `[MODEL]` | The model's type, such as `Product` |
| `--all` | Writes a resource for each model of the `models` package that has none yet |
| `--generate` | Fills the form and the table in from the model and its table |
| `--record-title-attribute <STRING>` | The column that labels the records, in place of a `name` or `title` column |
| `--simple` | A simple resource, whose list creates and edits in modals |
| `--view` | Authorizes the View page with a `View` ability of its own, in place of `Update` |

## Relation manager generation [#makehalogen-relation-manager]

`make:halogen-relation-manager`

The command writes a [relation manager](../resources/relation-managers.md) from the owner model and the relation's field. The manager shows under the owner resource's edit page.

```shell
laravel make:halogen-relation-manager Customer Orders
```

## Exporter generation [#makehalogen-exporter]

`make:halogen-exporter`

The command writes the export of a model's resource: a CSV file of its list, over its table's columns. With `--generate`, the export covers the model's own columns as well.

```shell
laravel make:halogen-exporter Order --xlsx
```

| Flag | Does |
|---|---|
| `--generate` | Exports each of the model's own columns beside the table's |
| `--xlsx` | Writes an Excel workbook, which the queue writes, beside the CSV file |

## Importer generation [#makehalogen-importer]

`make:halogen-importer`

The command writes the import of a model's resource, which writes the rows of a CSV file through the resource's form. Every imported value goes through that form.

```shell
laravel make:halogen-importer Customer
```

## Page generation [#makehalogen-page]

`make:halogen-page`

The command writes one kind of page and prints the line that registers it. A custom page comes with its props' schema and its component for the renderer. When the application has no asset module, the command also writes the module's Vite configuration and its `build:halogen` script. The tenant's registration and profile take the tenant's model from `--model`, or else from the page's name.

```shell
laravel make:halogen-page StoreSettings --form
```

| Flag | Writes |
|---|---|
| `--form` | A [schema page](../pages/schema-pages.md) whose form its mount fills and its submit saves |
| `--read-only` | A read-only schema page, whose entries show what its mount reads |
| `--custom` | A [custom page](../pages/custom-pages.md), which a component of the asset module renders with typed props |
| `--element` | With `--custom`, the page's component as a custom element, which every renderer hosts |
| `--profile` | The logged-in user's [profile](../users-and-access/profile.md), which leads the user menu |
| `--registration` | The panel's [sign-up page](../users-and-access/registration.md) |
| `--tenant-registration` | The page that [registers a tenant](../tenancy/tenant-pages.md) |
| `--tenant-profile` | The current tenant's profile |
| `--model <STRING>` | With `--tenant-registration` or `--tenant-profile`, the tenant's model |

## Panel generation [#makehalogen-panel]

`make:halogen-panel`

The command writes another panel and its boot test in a package of their own, `warehouse/panel.go` for `Warehouse`. The name's kebab case is the panel's ID and path, and its access rule admits nobody outside local development and tests. The command prints the lines that list the panel in `bootstrap/app.go`.

```shell
laravel make:halogen-panel Warehouse --renderer halogenhq.dev/halogen/react
```

| Flag | Does |
|---|---|
| `--renderer <STRING>` | The import path of the renderer's package, whose `New` the panel draws with |
| `--force`, `-F` | Replaces the existing panel file |

## Cluster generation [#makehalogen-cluster]

`make:halogen-cluster`

The command writes a [cluster](../panels/clusters.md) as a variable of the panel's package, `CatalogCluster` in `admin/catalog_cluster.go`. A resource, a page or a dashboard joins it through its `Cluster` setter.

```shell
laravel make:halogen-cluster Catalog
```

`--force`, `-F`, replaces the existing cluster file.

## Widget generation [#makehalogen-widget]

`make:halogen-widget`

The command writes a [widget](../widgets/write-a-widget.md) into the panel's `widgets` package and prints the line that places it on a dashboard or a resource's page. A stats or chart widget can count a model's records, and a table widget lists them. The widget's name comes from its type.

```shell
laravel make:halogen-widget RecentOrders --table --model Order
```

| Flag | Writes |
|---|---|
| `--stats` | A stats overview, the default |
| `--chart` | A chart |
| `--table` | A table of the records of the `--model`'s resource |
| `--model <STRING>` | The model whose records the widget counts or lists |

## Component generation [#makehalogen-component]

`make:halogen-component`

The command writes the component's constructor and props in the panel's package, and its frontend component for the renderer or as a custom element. It registers the component in the asset module and writes its props' `.schema.json`. When the application has no asset module, the command also writes the Vite configuration and the build and watch scripts.

```shell
laravel make:halogen-component StockGauge --column
```

| Flag | Writes |
|---|---|
| None | A form field |
| `--column` | A table column |
| `--entry` | An entry of an infolist |
| `--element` | The component as a custom element, which imports no framework |
| `--widget` | With `--element`, a widget's content |
| `--hook` | With `--element`, a [render hook's](../extending/render-hooks.md) component |

## Action generation [#makehalogen-action]

`make:halogen-action`

The command writes the action and its test. Name a model or a page. A model's action runs on the model's records, and the output names the setter that places it. A page's action runs from the page's header, on no record.

```shell
laravel make:halogen-action MarkAsShipped --model Order
```

| Flag | Does |
|---|---|
| `--model <STRING>` | The model whose records the action runs on |
| `--bulk` | Runs the action on the records selected in the resource's table |
| `--input` | Gives the action an input, which its modal asks for before it runs |
| `--page <STRING>` | Runs the action from the header of the page of this name, on no record |

## Theme generation [#makehalogen-theme]

`make:halogen-theme`

The command writes the entry of the panel's Tailwind stylesheet, which compiles the renderer's stylesheet with your components' utilities. It prints the commands that install the CLI and the renderer's package and compile the theme, and the `Panel.Theme` call that loads it. With `--module`, it writes a theme's repository under `packages/` instead.

```shell
laravel make:halogen-theme
```

| Flag | Does |
|---|---|
| `[NAME]` | With `--module`, the theme, such as `Soft` |
| `--module` | Makes the theme a repository under `packages/`, with its Go module in `go/`, its npm package in `ui/` and its CI, release and compatibility workflows |
| `--repository <STRING>` | With `--module`, the URL of the theme's repository, whose `go/` directory the module path names |
| `--vendor <STRING>` | With `--module`, the vendor of a community theme, which names it `<vendor>-halogen-<name>-theme` |

## Icon set generation [#makehalogen-icon-set]

`make:halogen-icon-set`

The command writes the repository of an [icon set](../panels/icons.md#icon-sets) under `packages/`, with its Go module in `go/` and no frontend. A trailing `Icons` in the name is dropped, so `Phosphor` and `PhosphorIcons` both write `packages/halogen-phosphor-icons`, whose set has the ID `phosphor-icons` and whose package is `phosphoricons`.

```shell
laravel make:halogen-icon-set Phosphor --repository https://github.com/acme/halogen-phosphor-icons
```

| Flag | Does |
|---|---|
| `NAME` | The set, such as `Phosphor` |
| `--repository <STRING>` | The URL of the set's repository, whose `go/` directory the module path names. The command refuses to run without it. |
| `--vendor <STRING>` | The vendor of a community set, which names it `<vendor>-halogen-<name>-icons` |
| `--dir <STRING>` | The ID of the panel whose renderer the set's tests draw with, `admin` by default |

The module's `icons.json` starts with a square for each place where a panel shows an icon of its own, each named under the set's ID, and its `New` gives every alias one of them. Its test runs `halogentest.AssertIconSetConforms` and boots a panel that adds the set. The repository holds the README, the changelog, the licence, and the CI, release and compatibility workflows, the last of which runs the plugin directory's `icon-set` check. The command prints the steps that resolve the module, add it to your application and add the set to your panel with `IconSet`.

## Plugin generation [#makehalogen-plugin]

`make:halogen-plugin`

The command writes an application plugin in the panel's `plugins` package, with its embedded asset module and a conformance test, and prints the line that lists it on the panel. With `--module`, it writes a plugin's repository under `packages/` instead. The Go module is the `go/` directory of `--repository`, and a tag `vX.Y.Z` releases it, as `go/vX.Y.Z`.

```shell
laravel make:halogen-plugin StockAlerts --element
```

| Flag | Does |
|---|---|
| `--element` | Writes the plugin's asset module as custom elements, which every renderer hosts, with a render hook's notice |
| `--module` | Makes the plugin a repository under `packages/`, with its Go module in `go/`, its frontend in `ui/` and its CI, release and compatibility workflows |
| `--repository <STRING>` | With `--module`, the URL of the plugin's repository |
| `--vendor <STRING>` | With `--module`, the vendor of a community plugin, which names it `<vendor>-halogen-<name>` |
| `--migration` | With `--module`, a migration of the plugin's own table, which the plugin installs, and CI that runs the tests on SQLite, PostgreSQL, MySQL and MariaDB |

[Build a plugin](../plugins/build.md) walks through the generated plugin, and [Package and publish a plugin](../plugins/publish.md) releases a module.

## Generator templates [#halogenstubs]

`halogen:stubs`

The command copies the server's and the renderer's generator templates to `stubs/halogen`, where the generators read them first. A second run leaves the existing files as they are, unless you pass `--force`.

```shell
laravel halogen:stubs
```

## Release inspection [#halogendoctor]

`halogen:doctor`

The doctor inspects each listed panel's database, its runtime settings and the tables that its features need, and lists its plugins, themes and icon sets. The report has a heading for each panel. Under it come the panel's findings, its plugins with their versions, schema versions, asset modules and settings, its themes with the version of the theme contract they target, its icon sets by their IDs, and each resource's policy functions and findings.

Run it after the migrations. An error during the inspection fails either mode. [Check a release with halogen:doctor](../deployment/doctor.md) explains each finding.

```shell
laravel halogen:doctor --strict
```

::include[../../../go/examples/shop/docs/reference/commands/tests/doctor_test.go#reference/commands/17]{meta='title="tests/doctor_test.go"'}

| Flag | Does |
|---|---|
| `--strict` | Exits with `1` when it finds a problem. Without it, the doctor only advises and exits with `0`. |
| `--advisories` | Fetches the plugin directory's security advisories and counts each one that names an installed plugin's version as a problem. The command fails when it can't fetch them. |
| `--json` | Prints the report as one JSON document on the standard output: `panels`, each with its `id`, `findings`, `plugins`, `themes`, `iconSets` and `resources`, and `problems`, the count of findings and advisories |

## Coding agents [#halogenmcp]

`halogen:mcp`

The command serves the documentation of the installed version, the listed panels' declarations and the doctor's findings to a [coding agent](../getting-started/coding-agents.md), as an MCP server over the standard input and output. It takes no flags and runs until the agent closes the input.

```shell
go run -tags halogen_dev_mcp . halogen:mcp
```

Only a build with the `halogen_dev_mcp` tag has the command. The server lists no tool where `APP_ENV` isn't `local` or `testing`. It exits with `1` when the application writes its log to the standard output.

## Retention cleanup [#halogenprune]

`halogen:prune`

The command removes each listed panel's expired files and its stored records past their retention, at once. Each panel runs the same cleanup every hour on the application's schedule, so a deployment needs only the scheduler for it, and the command is for a cleanup on demand. A part that fails is reported with its panel's ID, the rest of every panel's cleanup still runs, and the command exits with `1`. An import's files stay while the record of its rows can't be removed, since the files are how the panel knows its imports. One prune runs at a time on servers that share a cache store: another prints that the command is already running and exits with `0`.

```shell
laravel halogen:prune
```

::include[../../../go/examples/shop/bootstrap/schedule.go#reference/commands/19]{meta='title="bootstrap/schedule.go"'}

| Data | Removed when |
|---|---|
| Temporary uploads | Unclaimed within their day |
| Export and import files, and the imports' row records | Older than `ExportsRetention`, one week by default |
| Activity entries | Older than `ActivityLogRetention`. Kept when it is unset. |
| Record discussions | Their record was deleted |
| Collaborative drafts | Idle beyond `CollaborationDraftRetention`, 30 days by default |
| Access tokens and OAuth codes | More than a day after expiry or revocation |

## Server rendering [#halogenssr]

`halogen:ssr`

The command writes to `bootstrap/ssr` what renders the pages of each listed panel that calls `SSR`: `halogen.js` from the renderer, `halogen.json` with the panels' messages and asset versions, and `app.js`, which Node runs. An `app.js` that the application wrote stays as it is. Run it on each deploy, after the application's frontend builds.

```shell
laravel halogen:ssr
```

It fails when no listed panel calls `SSR`, and when two that do have different renderers, since the application has one server. [Render pages on the server](../deployment/server-rendering.md) covers the process it prepares.

## Maintenance at the load balancer [#halogendown]

Laravel for Go has no maintenance mode, and Halogen's Go edition has no command that holds the panels in one. The framework's [upgrade guide](https://github.com/laravel/go-framework/blob/0.x/docs/upgrade.md#maintenance-mode-has-been-removed) leaves a deploy's downtime to the load balancer or the hosting platform. Hold traffic there while the migrations run, as [Hold the panels in maintenance](../deployment/deployment.md#hold-the-panels-in-maintenance) places it in a release.

## Traffic back after the release [#halogenup]

Admit traffic at the load balancer once `halogen:doctor --strict` passes and the panel's [readiness route](../deployment/doctor.md#probe-a-release-before-it-takes-traffic) answers `204`. A platform that waits for readiness reads that route on its own.

## See also

- How-to: [Check a release with halogen:doctor](../deployment/doctor.md)
- How-to: [Deploy a panel](../deployment/deployment.md)
- How-to: [Build a plugin](../plugins/build.md)
- Reference: [Server API and package map](server-api.md)
