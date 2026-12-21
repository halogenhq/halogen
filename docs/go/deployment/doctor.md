---
title: Check a release with halogen:doctor
description: Inspect tables, indexes, storage, unsafe release settings and each panel's plugins, with their advisories, and themes before a release takes traffic.
type: how-to
related:
  - deployment/index
  - getting-started/how-it-works
  - extending/plugins
prerequisites:
  - getting-started/how-it-works
---

Run `halogen:doctor` after the migrations, to decide whether a release can take traffic. It reads each resource's table on the release's database, the panel's settings that are unsafe outside development, and the tables and the disk that the panel's features need, and it lists each panel's plugins, themes and icon sets. The application starts before it runs, so the [declaration checks](../../getting-started/how-it-works.md#type-safety) have passed by the time it reads anything.

## Run the doctor

Run the command with the release's configuration. It inspects each resource of the application's panels on the application's database:

```shell
laravel halogen:doctor
```

The report has a section for each panel, headed **Panel**, or ``Panel `admin` `` when the application has several. A section gives the panel's findings and its plugins, themes and icon sets. Then, for each resource, it gives a table of the abilities with the policy method that decides each one, named as [the panel lists it](../../users-and-access/authorization.md#list-the-abilities-that-the-panel-checks), followed by the resource's findings. A count of the problems closes the report. Shop's report on a production environment, with its seed migrated on SQLite, opens with:

```text
Panel
No problems found.

Plugins
┌─────────────────────────────────────┬─────────┬────────┬────────────────────────────────────────────────┬──────────┐
│ Plugin                              ┆ Version ┆ Schema ┆ Asset modules                                  ┆ Settings │
╞═════════════════════════════════════╪═════════╪════════╪════════════════════════════════════════════════╪══════════╡
│ stock-alerts (*plugins.StockAlerts) ┆ (devel) ┆ 1      ┆ stock-alerts/stock-alerts.js (custom elements) ┆ none     │
└─────────────────────────────────────┴─────────┴────────┴────────────────────────────────────────────────┴──────────┘

Resource `orders`
┌──────────┬───────────────────────┐
│ Ability  ┆ Policy method         │
╞══════════╪═══════════════════════╡
│ view_any ┆ OrderPolicy::view_any │
│ create   ┆ OrderPolicy::create   │
│ view     ┆ OrderPolicy::update   │
│ update   ┆ OrderPolicy::update   │
│ delete   ┆ OrderPolicy::delete   │
└──────────┴───────────────────────┘
No problems found.
```

Read the abilities of a resource that has no finding too. The orders' policy sets no `View`, so `Update` decides who views an order, and the `view` row names `OrderPolicy::update`. A resource with soft deletes, an export, an import or a reorderable list adds the `restore`, `force_delete`, `export`, `import` or `reorder` row.

## List the panel's plugins, themes and icon sets [#list-the-panels-plugins]

The **Plugins** table has a row for each of the panel's plugins, in the order that the panel added them. A plugin's issue template asks for this row first.

| Column | Holds |
|---|---|
| Plugin | The plugin's ID and its type, such as `stock-alerts (*plugins.StockAlerts)` |
| Version | The version of the plugin's module that the binary was built with, from Go's build information: `(devel)` for the application's own module or one that a replace directive points at a directory, and `-` when the binary records none |
| Schema | The schema version that the plugin's bundle was built for |
| Asset modules | Each module that the plugin adds, as its namespace and file or its URL, with the renderer it's written for, or `custom elements` for one that every renderer hosts |
| Settings | `checked` for a plugin whose `CheckSettings` checks its value at boot, and `none` for one without |

A plugin sets nothing for its version. [Module version](../../extending/build-a-plugin.md#registration) describes how the doctor finds it, and the schema version beside it.

A panel with theme presets also has a **Themes** table, in the order that it layers them. **Theme** is the theme's ID, such as `soft-theme`, and **Theme contract** the version of the [theme contract](../../extending/themes.md#the-theme-contract) that it targets. A panel with [icon sets](../../panels/branding.md#icon-sets) has an **Icon sets** table, with each set's ID, such as `phosphor-icons`.

## Check the plugins for advisories

The [plugin directory](https://github.com/halogenhq/plugins) publishes the security advisories of Halogen's plugins. `--advisories` compares them with the version of each plugin's module that the binary was built with:

```shell
laravel halogen:doctor --advisories
```

The doctor fetches the directory's `advisories.toml` from GitHub, and only with this flag. Under the **Plugins** table, each advisory that names an installed version prints a warning with its severity, the first version that fixes it and a link to its details:

```text
The `redirects` plugin v0.2.0 has a high severity advisory, HALOGEN-2026-0001: An old link redirects to another origin. Update it to v0.3.4: https://github.com/halogenhq/plugins/issues/1
```

An advisory without a fixed version says `No version fixes it yet`. When no advisory names a plugin's version, the report says `No advisories name the plugins' versions.` An advisory limited to Rust's crates never matches a module.

Each advisory counts as a finding, so `--strict` stops a deploy on it. When the doctor can't fetch or read the file, the command fails with or without `--strict`, so an unchecked release never reads as a clean one.

A plugin whose version is `(devel)` or `-` matches no advisory. The directory covers plugins alone, so check the application's other modules with [govulncheck](https://pkg.go.dev/golang.org/x/vuln/cmd/govulncheck).

## Read the report as JSON

`--json` prints the same report as one JSON document on the standard output, for a deploy script or an issue:

```shell
laravel halogen:doctor --json
```

The document holds `panels`, an array with an object for each panel, and `problems`, the count of findings and advisories across them. A panel's object holds:

| Key | Holds |
|---|---|
| `id` | The panel's ID |
| `findings` | The panel's own findings, as the sentences below |
| `plugins` | An object for each plugin: `id`, `name`, `version` (`null` when the binary records none), `schema`, `assetModules` (each with `module`, and `renderer`, `null` for custom elements) and `settings` (`checked` or `none`) |
| `themes` | An object for each theme preset: `id`, and `contract`, the version of the theme contract that it targets |
| `iconSets` | An object for each icon set, with its `id` |
| `resources` | An object for each resource: `slug`, `policy` (each with `ability`, and `method`, the name of the policy method that decides it) and `findings` |

With `--advisories`, each plugin also holds `advisories`, an array that is empty when none names its version. An advisory holds its `id`, `severity` (`low`, `medium`, `high` or `critical`), `summary`, `url` and `fixed`, which is `null` while no version has the fix.

`--json` combines with `--strict`, so a script reads the report and the exit code together.

## Fix what the doctor reports

Each finding names its table and its column, which tells you what migration to write.

### A relation's key with no index

Index the column of each `belongs_to` relationship and each foreign key, at the start of an index. Relation managers, filters, counts and cascades look them up:

```text
`orders.user_id` is a relation's key with no index, which its relation managers, filters, counts and cascades look up.
```

A `morph_to` relationship is looked up by its type and its key together, so its index starts with both, in either order, as the one that `table.Morphs` adds does. Shop indexes that key, and the column that sorts the categories, in a migration of their own:

::include[../../../go/examples/shop/database/migrations/index_the_order_lookups.go#deployment/doctor/4]{meta='title="database/migrations/index_the_order_lookups.go"'}

### A sort with no index

Index each sortable column of the list, and the column of its default sort:

```text
`categories.position` sorts the list with no index, so each sort reads the whole table.
```

A tenant-owned resource's list always filters by its tenant's column, and a nested resource's by its parent's key. Its index starts with that column and then the sort's, in that order, and the finding names it: ``sorts the list with no index on it after `team_id` ``.

### A large list with no index in its default order

An index on the first column of the [default order](../../tables/search.md#index-the-default-order) still leaves the rows that tie on it to sort. From 100,000 rows, the doctor compares the whole order with each index, behind the tenant's or the parent's column, the columns that the default tab and the filters compare with a value, and the trash's column:

```text
`customers` holds 250000 rows with no index in the list's default order, so each page sorts the rows it matches: index `(country, name, id)`.
```

Create the index that it names, in those directions. The doctor skips an order that no index can hold, such as one by a count, a relationship's column or a function.

### A uniqueness rule without a unique index [#a-unique-field-without-a-unique-index]

Back each `Unique` field with a unique index on its column alone. Validation can't serialize two saves at once, so both can pass its check:

```text
`products.name` is unique with no unique index on it alone, so two saves at once can both pass the check.
```

On a tenant-owned resource, a unique index on the tenant's column and the field's, in either order, counts too, since the tenant's check adds its column, and the finding names that pair as well. The doctor skips `UniqueWhere` and `UniqueIn`, whose conditions you review yourself.

### A nullability mismatch

A column that the form writes and the model's field must agree both ways. A `NOT NULL` column without a default under a pointer field fails a save that leaves the value out:

```text
`products.name` is `NOT NULL` with no default, but the model's field is a pointer, so a save without a value fails.
```

A column that allows `NULL` under a field that is neither a pointer nor an `sql.Scanner` fails to load a record that holds none:

```text
`products.description` allows `NULL`, but the model's field isn't a pointer, so a record with none fails to load.
```

Change the migration or the field, whichever one is wrong.

### A missing table or column

Run the migrations, and check the model's table name:

```text
The table `coupons` doesn't exist: run its migration.
```

When the table exists, compare the model's `db` names with the migration's columns:

```text
`products.weight` is missing, which the model reads.
```

### A large table searched or counted on every page

From 100,000 rows, the doctor reports each searchable column, and a list that counts its rows. Check the query's plan, the search's index and the list's [pagination mode](performance.md#count-large-lists-with-a-limit). These findings are prompts: the doctor doesn't read search indexes, and doesn't account for every search mode or count limit.

```text
`tags.name` is searched in 100000 rows, each of which a search reads: give it a trigram or full-text index.
```

```text
`tags` holds 100000 rows, which each page of the list counts: SimplePaginate or CursorPaginate skip the count.
```

### Whole records sent to the pages

Keep the projection. A field that the schema hides still travels inside a whole record:

```text
WithoutProjection sends the pages whole records, every column a user may not see included.
```

### The imports' tables

An import records each row that it writes in the `imported_rows` table, on the default connection. When the panel has an import, the doctor looks for that table there, and names the panel's first import, a resource's or a relation manager's:

```text
The database has no imported_rows table, which the `customers` import records its written rows in: run `halogen:install --imports` and migrate.
```

When the workflow store is the database, as `WORKFLOW_STORE=database` chooses, or no store is set outside the tests, the doctor also looks for the workflow tables, on the connection that `DB_WORKFLOW_CONNECTION` names or on the default one. A name that isn't one of the application's connections is a finding of its own.

```text
The database has no `workflow_runs` table, which the imports' workflow runs in: run `halogen:install --imports` and migrate.
```

Run `laravel halogen:install --imports`, add the lines that it prints to `All`, and migrate. [Give imports their tables](workers.md#give-imports-their-tables) shows the migrations.

### The panel's own findings

Fix the setting or create the missing table, then run the doctor again with the production configuration. A disk that can't be written to is a finding too, which points to the application's log for the error, since the error may hold a credential or a host.

| Finding | Fix |
|---|---|
| A `sync` default queue outside `local` and `testing` | Choose a queue with a [running worker](workers.md#run-a-queue-worker). |
| A `cookie` session driver outside `local` and `testing` | Choose a [server-side session driver](deployment.md#set-the-production-environment). |
| The panel's files disk can't be written to | Check the credentials and the write and delete permissions of the [files disk](files.md). |
| `WithoutHistoryEncryption` | Remove the opt-out and serve the panel over HTTPS. |
| `AllowPublicFilesDisk` | [Keep the files disk private](files.md#keep-the-files-disk-private) and remove the opt-out. |
| `bootstrap/ssr` without this build's pages, with `INERTIA_SSR` on | Run [`halogen:ssr`](server-rendering.md#run-it-with-each-release), then restart its Node process. |
| No notifications table | Run the [database notifications](../../panels/notifications.md#database) migration. |
| No personal access tokens or OAuth server tables | Run the migrations that `halogen:install --ai` writes for [AI access](../../integrations/access.md). |
| Personal access tokens without a panel, which every panel refuses | Give each token that should keep working to its panel, as the [0.5 upgrade guide](../upgrade/0-5.md#token-panel) shows. The others' users create new ones. The doctor counts the tokens that are neither revoked nor expired. |
| No saved views table | Run the [saved views](../../tables/saved-views.md) migration. |
| No activity log table | Run the [activity log](../../resources/activity-log.md)'s migration, which `halogen:install --activity-log` writes. |
| No discussion messages table | Run the [discussions](../../panels/collaboration.md#discussions) migration. |
| No collaborative drafts table | Run the [collaborative editing](../../panels/collaboration.md#collaborative-editing) migration, which `halogen:install --collaboration` writes. |
| No conversations or screens table | Run the [assistant](../../integrations/assistant.md)'s migrations, which `halogen:install --assistant` writes. |
| No `imported_rows` or workflow table | Run the migrations of [the imports' tables](#the-imports-tables). |

```text
The default queue `sync` is `sync`, so queued actions, exports, imports and notifications run inside the request.
```

## Stop a deploy on a problem

Without `--strict`, the command exits `0` whatever it finds. With it, the command exits `1` when the report holds a problem. An error while inspecting a resource fails the command either way. Run the strict inspection with the production configuration before the release takes traffic:

```shell
./shop halogen:doctor --strict
```

Add `--advisories` to stop on the plugins' advisories as well. The command then needs to reach `raw.githubusercontent.com` and fails without it, so a deploy that can't depend on the network checks the advisories in CI.

## Probe a release before it takes traffic

`ReadinessRoute` adds a probe at `{panel}/ready` that needs no login. This panel admits users through `policies.ViewPanel` and adds the probe:

::include[../../../go/examples/shop/docs/deployment/doctor/admin/panel.go#deployment/doctor/18]{meta='title="admin/panel.go"'}

`GET /admin/ready` runs the doctor's checks, and answers `204` when they find no problem or `503` when they find one, without saying which. It never fetches the advisories, and an error while inspecting propagates. Laravel Go has no maintenance mode, so the load balancer [holds traffic](deployment.md#hold-the-panels-in-maintenance) while the migrations run, and the probe admits the release once its checks pass.

Each request inspects the tables, counts their rows, and writes and deletes a file on the files disk. The route takes six requests a minute from one network, an IPv4 address or an IPv6 `/64`, and answers `429` beyond that. Use it to admit a release, and point frequent liveness checks at the application's health route, `/up` in Shop.

## What the doctor doesn't check

The doctor doesn't compare column types, read full-text or trigram indexes, or inspect the tables of models that no resource registers. It lists plugins, themes and icon sets without judging them: a plugin built for another schema version, one whose `CheckSettings` or `Install` refuses its settings, and a theme for another version of the theme contract each stop the start before the doctor runs. It can't tell whether the proxy is trusted, HTTPS is on, debug is off, or the workers and the scheduler run. The [production checklist](checklist.md) covers those.

## See also

- Explanation: [Types, boot checks and request checks](../../getting-started/how-it-works.md#type-safety)
- How-to: [Run workers, scheduling and pruning](workers.md)
- How-to: [Install and configure a plugin](../../extending/plugins.md#install)
- Reference: [Production checklist](checklist.md)
- Explanation: [Testing a panel](../testing/index.md)
