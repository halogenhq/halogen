---
title: Console commands
description: Look up each Halogen console command, its arguments and flags, the files it writes and its exit status.
type: reference
related:
  - reference/index
  - extending/generators
  - concepts/type-safety
  - concepts/writes
prerequisites:
  - concepts/schema-and-renderers
---

Run a command with `laravel <command>` or `go run . <command>` while you develop, and with your application's built binary in production, such as `./shop halogen:doctor`. `laravel help <command>` lists the arguments and flags of the release you run. `console.New[models.User]()` in `laravel.Options.Packages` registers the commands, and they read the panels that the application lists beside it.

| Task | Command |
|---|---|
| Set up the panel and its first account | [`halogen:install`](#halogeninstall), [`make:halogen-user`](#makehalogen-user) |
| Generate a resource and related code | [`make:halogen-resource`](#makehalogen-resource) and the generators below |
| Inspect a release or remove expired data | [`halogen:doctor`](#halogendoctor), [`halogen:prune`](#halogenprune) |
| Write the files that render pages on the server | [`halogen:ssr`](#halogenssr) |
| Hold traffic during a release | [The load balancer](#halogendown), with no command |
| Inspect an application from a coding agent | [`halogen:mcp`](#halogenmcp) |
| Export the HTTP API's description | [`halogen:openapi`](../../integrations/http-api.md#export-the-api-description), with `--panel` and `--output` |

## The flags every generator shares

A generator writes into a panel's package and names a model by its type in the `models` package. It refuses to write over a file that exists, unless the command takes `--force`, and prints the line that registers what it wrote, for you to add. A command refuses a flag that doesn't apply to the kind you chose.

| Flag | Taken by | Does |
|---|---|---|
| `--dir <STRING>` | `halogen:install` and every `make:halogen-*` command but the panel's and the user's | The panel's package directory, `admin` by default, which is also the ID of the panel whose renderer a component, a custom page, a plugin, a theme or an icon set is written for |
| `--model <STRING>` | The action, the widget and a tenant's page | The model's type in the `models` package, such as `Order`, for a command that doesn't take it as its argument |
| `--generate`, `-G` | The resource, the relation manager and the exporter | Fills the generated code in from the model and its table in the database |
| `--force`, `-F` | The panel, the cluster and `halogen:stubs` | Replaces the file that the command writes |

## Installation [#halogeninstall]

`halogen:install` writes the admin panel in `admin/panel.go` and its boot test in `admin/panel_test.go`, each once. On the first install, `--renderer` names the import path of the renderer's package, whose `New` the panel draws with, and `--dir` names another package directory, which is also the panel's ID and path. The test's `TestThePanelBoots` runs `halogentest.AssertPanelBoots`. The command prints the line that lists the panel in `bootstrap/app.go`. Run `go mod tidy` after it, which adds the modules that the generated tests import.

```shell
laravel halogen:install --renderer halogenhq.dev/halogen/react
```

The panel's access rule admits signed-in users in the `local` and `testing` environments only. Replace it with your own rule before you deploy.

Each storage flag writes the store's value in the panel's package and its table's migration, and gives the panel the store, or prints the setter when the panel exists. It prints the line that adds the migration to `All` in `database/migrations/migrations.go`. Once the panel exists, a flag runs without `--renderer`, as `laravel halogen:install --imports`, and adds only what it writes.

| Flag | Also writes |
|---|---|
| `--notifications` | The users' [database notifications](../../panels/notifications.md#database) |
| `--saved-views` | The lists' [saved views](../../tables/saved-views.md) |
| `--activity-log` | The [activity log](../../resources/activity-log.md) |
| `--discussions` | The [discussions](../../panels/collaboration.md#discussions) of records and pages |
| `--collaboration` | The drafts of the [collaborative fields](../../panels/collaboration.md#collaborative-editing) |
| `--imports` | The migration of the `imported_rows` table of the [imports](../../resources/exports.md), and the line that adds the workflow tables with `workflow.CreateTables` |
| `--ai` | The users' [personal access tokens](../../integrations/access.md) and the [OAuth server](../../integrations/oauth.md), with the MCP server that AI clients reach through them |
| `--assistant` | The [assistant](../../integrations/assistant.md)'s conversations and saved [screens](../../integrations/screens.md), with the setter that turns the assistant on |
| `--agents` | The [agent skill](../getting-started/coding-agents.md#install-the-skill) in `.agents/skills/halogen`, and prints the command that starts the development server |

## User creation [#makehalogen-user]

`make:halogen-user` creates a user of the type that `console.New` names, who logs in to the panels. It asks for each value you leave out and hides the password as you type it. It checks the email's format and hashes the password as the application does. The model needs `email` and `password` columns.

```shell
laravel make:halogen-user --name "Olivia Martin" --email admin@example.com --verified
```

| Flag | Does |
|---|---|
| `--name <STRING>` | The user's name, when the model has a `name` column |
| `--email <STRING>` | The email address that the user logs in with |
| `--password <STRING>` | The user's password. Without it, the command asks for it. |
| `--verified` | Marks the email address as verified. The model needs an `email_verified_at` column. |

## Resource generation [#makehalogen-resource]

`make:halogen-resource` writes a resource over a model of the `models` package and its test, whose first run writes the schema's snapshot for you to review and commit. The resource's policy lets every panel user view, create, edit and delete every record: narrow it before you deploy. The command prints the line that lists the resource on the panel.

```shell
laravel make:halogen-resource Product --generate
```

| Argument or flag | Does |
|---|---|
| `MODEL` | The model's type, such as `Product` |
| `--record-title-attribute <STRING>` | The column that labels the records, in place of a `name` or `title` column |
| `--view` | Authorizes the View page with a `View` ability of its own, in place of `Update` |
| `--simple` | A [simple resource](../../resources/pages.md), whose list creates and edits in modals |
| `--all` | Writes a resource for each model of the `models` package that has none. It takes no `MODEL` or `--record-title-attribute`. |
| `--generate`, `-G` | Fills the form, the table and the filters in from the model's fields and its table in the database, and writes a relation manager for each has-many and belongs-to-many relation |

The generator maps columns the same way for a resource and a relation manager. [Review the fields](../../resources/index.md#review-the-fields) before you register either one. The command names each column it leaves out, with the reason. It reads the table of every relation before it writes a file, and stops at one that the database doesn't have.

## Relation manager generation [#makehalogen-relation-manager]

`make:halogen-relation-manager` takes the owner model and the relation's field, tagged `has_many`, `has_many_through`, `morph_many`, `belongs_to_many`, `morph_to_many` or `morphed_by_many`. It writes the [relation manager](../../resources/relation-managers.md), which shows under the owner resource's Edit page, and prints the `RelationManagers` line for the owner's resource.

```shell
laravel make:halogen-relation-manager Customer Orders --generate
```

| Argument or flag | Does |
|---|---|
| `MODEL` | The model that owns the relation, such as `Customer` |
| `RELATION` | The relation's field, such as `Orders` |
| `--generate`, `-G` | Fills the form, the table and the filters in from the related model's fields and its table in the database, without the key of the owner, which the relation sets. Without it, the form is empty and the table lists the IDs. |

The manager's function takes both names, as `CustomerOrders`. Where a model's resource has that name, as `OrderItems` for an `Order` with `Items` beside an `OrderItem`, the manager is `OrderItemsManager`.

## Exporter generation [#makehalogen-exporter]

`make:halogen-exporter` writes the export of a model's resource: a CSV file of the records that the list selects, over the table's columns. It prints the `Export` line for the resource.

```shell
laravel make:halogen-exporter Order --xlsx
```

| Flag | Does |
|---|---|
| `--xlsx` | Writes an Excel workbook beside the CSV file, which the queue writes |
| `--generate`, `-G` | Exports each of the model's own columns beside the table's |

## Importer generation [#makehalogen-importer]

`make:halogen-importer` writes the import of a model's resource and prints its `Import` line. An import writes each row of a CSV file through the resource's form, so every imported value goes through that form.

```shell
laravel make:halogen-importer Customer
```

## Page generation [#makehalogen-page]

`make:halogen-page` writes one kind of page in the panel's package and prints the line that registers it. A schema page comes with its test. A custom page comes with its props' schema and its component, and when the application has no asset module, the command also writes the module's Vite configuration and its `build:halogen` and `watch:halogen` scripts.

```shell
laravel make:halogen-page StoreSettings --form
```

| Flag | Writes |
|---|---|
| None | A [schema page](../../panels/pages.md#schema-pages) |
| `--form` | A schema page whose form its mount fills and its submit saves |
| `--read-only` | A schema page whose entries show what its mount reads |
| `--custom` | A [custom page](../../panels/pages.md#custom-pages), which a component of the asset module renders with typed props |
| `--element` | With `--custom`, the page's component as a custom element, which every renderer hosts |
| `--profile` | The logged-in user's [profile](../../users-and-access/profile.md), which leads the user menu |
| `--registration` | The panel's [sign-up page](../../users-and-access/registration.md) |
| `--tenant-registration` | The page that [registers a tenant](../../users-and-access/tenant-pages.md) |
| `--tenant-profile` | The current tenant's profile |

A tenant's page takes its model from `--model`, or else from the page's name.

## Panel generation [#makehalogen-panel]

`make:halogen-panel` writes another panel and its boot test in a package of their own, `warehouse/panel.go` for `Warehouse`. The name's kebab case is the panel's ID and path. Its access rule admits nobody outside local development and tests, and the command prints the line that lists the panel in `bootstrap/app.go`.

```shell
laravel make:halogen-panel Warehouse --renderer halogenhq.dev/halogen/react
```

| Flag | Does |
|---|---|
| `--renderer <STRING>` | Required: the import path of the renderer's package, whose `New` the panel draws with |
| `--force`, `-F` | Replaces the existing panel file |

## Cluster generation [#makehalogen-cluster]

`make:halogen-cluster` writes a [cluster](../../panels/navigation.md#clusters) as a variable of the panel's package, `CatalogCluster` in `admin/catalog_cluster.go`. A resource, a page or a dashboard joins it through its `Cluster` setter.

```shell
laravel make:halogen-cluster Catalog
```

`--force`, `-F`, replaces the existing cluster file.

## Widget generation [#makehalogen-widget]

`make:halogen-widget` writes a [widget](../../widgets/index.md#write-a-widget) into the panel's `widgets` package and prints the line that places it on a dashboard or a resource's page. The widget's name comes from its type.

```shell
laravel make:halogen-widget RecentOrders --table --model Order
```

| Flag | Writes |
|---|---|
| `--stats` | A stats overview, the default. With `--model`, it counts the records that the user may list. |
| `--chart` | A chart. With `--model`, it counts the records of each of the last 30 days, by `created_at` or else the model's first time field. |
| `--table` | A table of the records of the `--model`'s resource, which it needs |
| `--model <STRING>` | The model whose records the widget counts or lists |

## Component generation [#makehalogen-component]

`make:halogen-component` writes the component's constructor and props in the panel's package, and its frontend component for the panel's renderer or as a custom element. It registers the component in the asset module and writes its props' `.schema.json`. When the application has no asset module, the command also writes the Vite configuration and the build and watch scripts.

```shell
laravel make:halogen-component StockGauge --column
```

| Flag | Writes |
|---|---|
| None | A form field |
| `--column` | A table column |
| `--entry` | An infolist entry |
| `--element` | The component as a custom element, which imports no framework |
| `--widget` | With `--element`, a widget's content |
| `--hook` | With `--element`, a [render hook's](../../extending/render-hooks.md) component |

## Action generation [#makehalogen-action]

`make:halogen-action` writes the action and its test, and prints the setter that places it. Name a model or a page. A model's action runs on the model's records, and a page's runs from the page's header, on no record.

```shell
laravel make:halogen-action MarkAsShipped --model Order
```

| Flag | Does |
|---|---|
| `--model <STRING>` | The model whose records the action runs on |
| `--bulk` | Runs the action on the records selected in the resource's table |
| `--page <STRING>` | Runs the action from the header of the page of this name, on no record. It takes no `--model` or `--bulk`. |
| `--input` | Gives the action an input, which its modal asks for before it runs |

## Theme generation [#makehalogen-theme]

`make:halogen-theme` writes the entry of the panel's Tailwind stylesheet, which compiles the renderer's stylesheet with your components' utilities. It prints the commands that install the CLI and the renderer's package and compile the theme, and the `Panel.Theme` call that loads it.

```shell
laravel make:halogen-theme
```

| Argument or flag | Does |
|---|---|
| `NAME` | With `--module`, the theme, such as `Soft` |
| `--module` | Makes the theme a repository under `packages/`, with its Go module in `go/`, its npm package in `ui/` and its CI, release and compatibility workflows. Any panel layers it with `ThemePreset`. |
| `--vendor <STRING>` | With `--module`, the vendor of a community theme, which names it `<vendor>-halogen-<name>-theme` |
| `--repository <STRING>` | Required with `--module`: the repository's URL, whose `go/` directory the module path names |

## Icon set generation [#makehalogen-icon-set]

`make:halogen-icon-set` writes the repository of an [icon set](../../panels/branding.md#icon-sets) under `packages/`, with its Go module in `go/` and no frontend. A trailing `Icons` in the name is dropped, so `Phosphor` and `PhosphorIcons` both write `packages/halogen-phosphor-icons`, whose set has the ID `phosphor-icons` and whose package is `phosphoricons`.

```shell
laravel make:halogen-icon-set Phosphor --repository https://github.com/acme/halogen-phosphor-icons
```

| Argument or flag | Does |
|---|---|
| `NAME` | The set, such as `Phosphor` |
| `--vendor <STRING>` | Names the module `<vendor>-halogen-<name>-icons`, whose ID keeps the vendor |
| `--repository <STRING>` | Required: the repository's URL, whose `go/` directory the module path names |

The module's `icons.json` starts with a square for each place where a panel shows an icon of its own, each named under the set's ID, and its `New` gives every alias one of them. Its test runs `halogentest.AssertIconSetConforms` and boots a panel that adds the set. The repository holds the README, the changelog, the license, and the CI, release and compatibility workflows, the last of which runs the plugin directory's `icon-set` check. The command prints the steps that resolve the module, add it to your application and add the set to your panel with `IconSet`.

## Plugin generation [#makehalogen-plugin]

`make:halogen-plugin` writes an application plugin in the panel's `plugins` package, with its embedded asset module and a conformance test, and prints the line that lists it on the panel.

```shell
laravel make:halogen-plugin StockAlerts --element
```

| Flag | Does |
|---|---|
| `--element` | Writes the asset module as custom elements, which every renderer hosts, with a render hook's notice |
| `--module` | Makes the plugin a repository under `packages/`, with its Go module in `go/`, its frontend in `ui/` and its CI, release and compatibility workflows |
| `--vendor <STRING>` | With `--module`, the vendor of a community plugin, which names it `<vendor>-halogen-<name>` |
| `--repository <STRING>` | Required with `--module`: the repository's URL, whose `go/` directory the module path names |
| `--migration` | With `--module`, a migration of the plugin's own table, which the plugin installs, and CI that runs the tests on SQLite, PostgreSQL, MySQL and MariaDB |

A tag `vX.Y.Z` of the plugin's repository releases the package of every language, the Go module by a tag `go/vX.Y.Z` of its own. [Build a plugin](../../extending/build-a-plugin.md) walks through the generated plugin, and [Package and publish a plugin](../../extending/publish-a-plugin.md) releases a module.

## Generator templates [#halogenstubs]

`halogen:stubs` copies the server's and the renderer's generator templates to `stubs/halogen`, where the generators read them first. A second run leaves the existing files as they are, unless you pass `--force` or `-F`.

```shell
laravel halogen:stubs
```

## Release inspection [#halogendoctor]

`halogen:doctor` inspects each listed panel's database, its runtime settings and the tables that its features need. Run it after the migrations. The report has a heading for each panel, with its findings, its plugins with their versions, schema versions, asset modules and settings, its themes with the version of the theme contract that each targets, its icon sets by their IDs, and each resource's policy functions and findings.

```shell
laravel halogen:doctor --strict
```

::include[../../../go/examples/shop/docs/reference/commands/tests/doctor_test.go#reference/commands/17]{meta='title="tests/doctor_test.go"'}

| Flag | Does |
|---|---|
| `--strict` | Exits with `1` when the report finds a problem. Without it, the command exits with `0` whatever it finds. |
| `--advisories` | Fetches the plugin directory's security advisories and counts each one that names an installed plugin's version as a problem. The command fails when it can't fetch them. |
| `--json` | Prints the report as one JSON document on the standard output: `panels`, each with its `id`, `findings`, `plugins`, `themes`, `iconSets` and `resources`, and `problems`, the count of findings and advisories |

An error during the inspection fails either mode. [Check a release with halogen:doctor](../../test-and-deploy/doctor.md) explains each finding.

## Coding agents [#halogenmcp]

`halogen:mcp` serves the documentation of the installed version, the listed panels' declarations and the doctor's findings to a [coding agent](../getting-started/coding-agents.md), as an MCP server over the standard input and output. It takes no flags and runs until the agent closes the input.

```shell
go run -tags halogen_dev_mcp . halogen:mcp
```

Only a build with the `halogen_dev_mcp` tag has the command. The server lists no tool where `APP_ENV` isn't `local` or `testing`. It fails when the application writes its log to the standard output, and asks you to start it with `LOG_CHANNEL=stderr`.

## Retention cleanup [#halogenprune]

`halogen:prune` deletes each listed panel's expired files and stored rows at once. A part that fails is reported with its panel's ID, the rest of every panel's cleanup still runs, and the command exits with `1`. While the record of an import's rows can't be deleted, the panel's export and import files stay, since the files are how the panel knows its imports. One prune runs at a time on the servers that share a cache store: another prints that the command is already running and exits with `0`.

```shell
laravel halogen:prune
```

Each panel runs the same cleanup every hour on the application's schedule, on one server at a time, so a deployment needs only the scheduler for it, and the command is for a cleanup on demand. The schedule holds the application's own tasks alone:

::include[../../../go/examples/shop/bootstrap/schedule.go#reference/commands/19]{meta='title="bootstrap/schedule.go"'}

| Data | Deleted when |
|---|---|
| Temporary uploads | No save took them within a day |
| Export and import files, and the imports' row records | Older than `ExportsRetention`, one week by default |
| Activity entries | Older than `ActivityLogRetention`. Kept when it is unset. |
| Discussion messages | Their record was deleted |
| Collaborative drafts | Idle beyond `CollaborationDraftRetention`, 30 days by default |
| Personal access tokens, OAuth codes and OAuth tokens | More than a day past their expiry or revocation |

## Server rendering [#halogenssr]

`halogen:ssr` writes to `bootstrap/ssr` what renders the pages of each listed panel that calls `SSR`: the renderer's `halogen.js`, `halogen.json` with the panels' messages and asset versions, and `app.js`, which Node runs. An `app.js` that the application wrote stays as it is. Run it on each deploy, after the application's frontend builds.

```shell
laravel halogen:ssr
```

It fails when no listed panel calls `SSR`, and when two that do have different renderers, since the application runs one SSR server. [Render pages on the server](../../test-and-deploy/performance.md#server-rendering) covers the process that it prepares.

## Maintenance at the load balancer [#halogendown]

Laravel Go has no maintenance mode, and Halogen for Laravel Go has no command that holds the panels in one. The framework's [upgrade guide](https://github.com/laravel/go-framework/blob/0.x/docs/upgrade.md#maintenance-mode-has-been-removed) leaves a deploy's downtime to the load balancer or the hosting platform. Hold traffic there while the migrations run, as [Hold the panels in maintenance](../../test-and-deploy/deployment.md#hold-the-panels-in-maintenance) places it in a release.

## Traffic back after the release [#halogenup]

Admit traffic at the load balancer once `halogen:doctor --strict` passes and the panel's [readiness route](../../test-and-deploy/doctor.md#probe-a-release-before-it-takes-traffic) answers `204`. A platform that waits for readiness reads that route on its own.

## See also

- **How-to** [Customize the generators](../../extending/generators.md)
- **How-to** [Deploy a panel](../../test-and-deploy/deployment.md)
- **How-to** [Check a release with halogen:doctor](../../test-and-deploy/doctor.md)
- **Explanation** [Types, boot checks and request checks](../concepts/type-safety.md)
- **Reference** [Server API and package map](server-api.md)
