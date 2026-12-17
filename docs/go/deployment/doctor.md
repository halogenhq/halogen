---
title: Check a release with halogen:doctor
description: Inspect tables, indexes, storage, unsafe release settings and each panel's plugins, with their advisories, and themes before a release takes traffic.
type: how-to
related:
  - deployment/index
  - concepts/type-safety
  - concepts/writes
  - plugins/install
prerequisites:
  - concepts/schema-and-renderers
---

Run the doctor after the migrations to decide whether a release can take traffic. It reads each resource's table on the real database, the panel's settings that are unsafe outside development and the tables that the panel's features need. It lists the plugins and themes that each panel runs, with the security advisories that name the plugins when you ask for those. The application starts first, so the [declaration checks](../concepts/type-safety.md) pass before the doctor reads the database.

## Run the doctor

The command inspects each resource of the application's panels, on its model's connection. For each panel it prints the panel's findings, its plugins and themes, then each resource's abilities with the policy functions they map to and the resource's findings, and a total at the end. Read the abilities even without findings: viewing a record uses the update ability when the resource's policy has no `View`.

```shell
laravel halogen:doctor
```

Shop's report on a production environment, its seed migrated on SQLite, opens with:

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
┌──────────┬────────────────────────┐
│ Ability  ┆ Policy function        │
╞══════════╪════════════════════════╡
│ view_any ┆ policies.ViewAnyOrders │
│ create   ┆ policies.CreateOrder   │
│ view     ┆ policies.UpdateOrder   │
│ update   ┆ policies.UpdateOrder   │
│ delete   ┆ policies.DeleteOrder   │
└──────────┴────────────────────────┘
No problems found.
```

An application with several panels gets a report for each panel, headed with the panel's ID.

## List the panel's plugins and themes [#list-the-panels-plugins]

The report's **Plugins** table has a row for each plugin of the panel, in the order the panel added them. A plugin's issue template asks for this row first:

| Column | Holds |
|---|---|
| Plugin | The plugin's ID and its type, such as `stock-alerts (*plugins.StockAlerts)` |
| Version | The version of the plugin's module that the binary was built with, from Go's build information, `(devel)` for the application's own module or one that a replace directive points at a directory, or `-` when the binary records none |
| Schema | The schema version that the plugin's bundle was built for |
| Asset modules | Each module the plugin adds, as its namespace and file or its URL, with the renderer it's written for, or `custom elements` for a module that every renderer hosts |
| Settings | `checked` for a plugin whose `CheckSettings` checks its value at boot, and `none` for one without |

A plugin sets nothing for its version: [Plugin registration and lifecycle](../plugins/reference.md#version) describes how the doctor reads it, and the schema version beside it.

A panel with theme presets has a **Themes** table too, in the order it layers them. **Theme** is the theme's ID, such as `soft-theme`, and **Theme contract** the version of the [theme contract](../../shared/themes.md#the-theme-contract) that it targets.

## Check the plugins for advisories

The [plugin directory](https://github.com/halogenhq/plugins) publishes the security advisories of Halogen's plugins. `--advisories` compares them with the version of each plugin's module that the binary was built with:

```shell
laravel halogen:doctor --advisories
```

The doctor fetches the directory's `advisories.toml` from GitHub, and only with this flag. An advisory that names an installed version prints a warning under the **Plugins** table, with its severity, the first version that has the fix and a link to its details:

```text
The `redirects` plugin v0.2.0 has a high severity advisory, HALOGEN-2026-0001: An old link redirects to another origin. Update it to v0.3.4: https://github.com/halogenhq/plugins/issues/1
```

Each advisory counts as a finding, so `--strict` stops a deploy on it. When the doctor can't fetch or read the file, the command fails with or without `--strict`, and an unchecked release never reads as a clean one.

A plugin whose version is `(devel)` or `-` matches no advisory. The directory covers plugins alone: check the application's other modules with [govulncheck](https://pkg.go.dev/golang.org/x/vuln/cmd/govulncheck).

## Read the report as JSON

`--json` prints the same report as one JSON document on the standard output, for a deploy script, a support ticket or a plugin's issue:

```shell
laravel halogen:doctor --json
```

The document holds `panels`, an array with an object for each panel, and `problems`, the count of findings and advisories across them. A panel's object holds:

| Key | Holds |
|---|---|
| `id` | The panel's ID |
| `findings` | The panel's own findings, as the sentences below |
| `plugins` | An object for each plugin: `id`, `name`, `version` (`null` when the binary records none), `schema`, `assetModules` (each with `module`, and `renderer`, `null` for custom elements) and `settings` (`checked` or `none`) |
| `themes` | An object for each theme preset: `id` and `contract`, the version of the theme contract it targets |
| `resources` | An object for each resource: `slug`, `policy` (each with `ability` and `method`, the policy function) and `findings` |

With `--advisories`, each plugin also holds `advisories`, an array that is empty when none names its version. An advisory holds its `id`, `severity` (`low`, `medium`, `high` or `critical`), `summary`, `url` and `fixed`, `null` while no version has the fix.

`--json` combines with `--strict`, so a script reads the report and the exit code together.

## Fix what the doctor reports

### A relation's key with no index

Index the relation's key with its columns at the start of the index. Relation managers, filters, counts and cascades look it up. A `morph_to` relationship is looked up by its type and its key, so its index starts with both, as the one that `table.Morphs` adds does.

```text
`orders.user_id` is a relation's key with no index, which its relation managers, filters, counts and cascades look up.
```

Shop indexes that key, and the categories' position below, in a migration of its own:

::include[../../../go/examples/shop/database/migrations/index_the_order_lookups.go#deployment/doctor/4]{meta='title="database/migrations/index_the_order_lookups.go"'}

### A sort with no index

Index the sortable columns and the default sort's columns. The tenant's equality column comes before the sort's column.

```text
`categories.position` sorts the list with no index, so each sort reads the whole table.
```

### A large list with no index in its default order

An index on the first column of the [default order](../tables/sort.md#index-the-default-order) still leaves the rest to sort. From 100,000 rows the doctor compares the whole order with each index, behind the tenant's or the parent's column, the ones that the default tab and filters compare with a value, and the trash. Create the index it names, in those directions. It skips an order that no index holds, such as one by a count, a relationship's column or a function.

```text
`customers` holds 250000 rows with no index in the list's default order, so each page sorts the rows it matches: index `(country, name, id)`.
```

### A uniqueness rule without a unique index [#a-unique-field-without-a-unique-index]

Back a uniqueness rule with a unique index on the field alone, or on the tenant and the field for a tenant's column. Validation can't serialize two saves at once. The doctor skips a custom `UniqueWhere`, which you review yourself.

```text
`products.name` is unique with no unique index on it alone, so two saves at once can both pass the check.
```

### A nullability mismatch

Match the model's pointer fields and the migration's nullability. The doctor compares the columns that a form binds, which would otherwise fail to load or to insert without a value.

```text
`products.name` is `NOT NULL` with no default, but the model's field is a pointer, so a save without a value fails.
```

```text
`products.description` allows `NULL`, but the model's field isn't a pointer, so a record with none fails to load.
```

### A missing table or column

Run the migrations on the model's connection, then check that the model's names and the migration's agree.

```text
The table `coupons` doesn't exist: run its migration.
```

```text
`products.weight` is missing, which the model reads.
```

### A large table searched or counted on every page

From 100,000 rows, review the search's index, the actual plan and the [pagination mode](performance.md#count-large-lists-with-a-limit). These are prompts: the doctor doesn't verify search indexes, and doesn't account for every search mode and count limit.

```text
`tags.name` is searched in 100000 rows, each of which a search reads: give it a trigram or full-text index.
```

```text
`tags` holds 100000 rows, which each page of the list counts: SimplePaginate or CursorPaginate skip the count.
```

### Whole records sent to the pages

Keep the projection unless every column that the model encodes is safe for the page. A field that the schema hides stays among the attributes of a whole record.

```text
WithoutProjection sends the pages whole records, every column a user may not see included.
```

### The imports' tables

An import writes through the workflow tables and records each written row in the `imported_rows` table, on the connection of the model it creates. The doctor looks for `imported_rows` on the default connection, where the imports write, and names the first import of the panel. When the panel imports at all and the workflow store is the database, as `WORKFLOW_STORE=database` or no store outside the tests chooses it, it also looks for each of that store's tables, on `DB_WORKFLOW_CONNECTION` when it names one. `halogen:install --imports` writes the missing migrations; then run `migrate`.

```text
The database has no imported_rows table, which the `customers` import records its written rows in: run `halogen:install --imports` and migrate.
```

[Run workers, scheduling and pruning](workers.md#give-imports-their-tables) shows the migrations.

### The panel's own findings

Fix the setting or create the missing table, then inspect again with the production settings. An error while inspecting the storage counts as a finding too.

| Finding | Action |
|---|---|
| A `sync` default queue outside `local` and `testing` | [Run a queue worker](workers.md#run-a-queue-worker) and choose its connection. |
| A `cookie` session driver outside `local` and `testing` | Choose a [server-side session driver](deployment.md#set-the-production-environment). |
| The panel's files disk can't be written to | Check the credentials and the write and delete permissions, as [Store uploads and generated files](files.md) describes. |
| `WithoutHistoryEncryption` | Remove the opt-out and serve the panel over HTTPS. |
| `AllowPublicFilesDisk` | [Keep the files disk private](files.md#keep-the-files-disk-private). |
| `bootstrap/ssr` without this build's pages, with `INERTIA_SSR` on | Run [`halogen:ssr`](server-rendering.md#run-it-with-each-release) and restart its Node process. |
| Missing notifications table | Run the [database notifications](../notifications/database.md) migration. |
| Missing personal access tokens or OAuth server tables | Run the migrations that `halogen:install --ai` writes for [AI access](../integrations/access.md). |
| Missing saved views table | Run the migration of the [saved views](../tables/saved-views.md). |
| Missing activity log table | Run the [activity log](../resources/activity-log.md)'s migration, which `halogen:install --activity-log` writes. |
| Missing discussion messages table | Run the [discussions](../realtime/discussions.md) migration. |
| Missing collaborative drafts table | Run the [collaborative editing](../realtime/collaborative-editing.md) migration, which `halogen:install --collaboration` writes. |
| Missing `imported_rows` or workflow table | Run `halogen:install --imports`, then `migrate`, for the imports. |

```text
The default queue `sync` is `sync`, so queued actions, exports, imports and notifications run inside the request.
```

## Stop a deploy on a problem

Without `--strict` the command exits zero whatever it finds. With it, the command exits one when it finds a problem. An error while inspecting a resource fails either. Run the strict inspection with the production environment before the release takes traffic.

```shell
./shop halogen:doctor --strict
```

Add `--advisories` to stop on the plugins' advisories too. The command then needs access to `raw.githubusercontent.com` and fails without it, so a deploy that can't depend on the network checks them in CI.

## Probe a release before it takes traffic

`ReadinessRoute` adds a probe at `{panel}/ready` that needs no sign-in. It answers `204` without findings and `503` with findings, without saying which. It never fetches the advisories. An error while inspecting propagates.

The probe inspects the tables, counts rows, and writes and deletes a test file. It takes six requests a minute. Use it to admit a release, and keep frequent liveness checks on the application's health route, `/up` in Shop.

::include[../../../go/examples/shop/docs/deployment/doctor/admin/panel.go#deployment/doctor/18]{meta='title="admin/panel.go"'}

## What the doctor doesn't check

The doctor doesn't compare the database's column types, verify full-text or trigram indexes, or inspect the tables of models that no resource registers. It lists the plugins and themes without judging them. A plugin built for another schema version, one whose `Install` or `Boot` refuses its settings, or a theme for another version of the theme contract stops the start before the doctor runs. It can't prove the proxy's trust, HTTPS, the debug settings, that the workers run or that the scheduler runs. The [production checklist](checklist.md) covers the infrastructure.

## See also

- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
- How-to: [Run workers, scheduling and pruning](workers.md)
- How-to: [Install and configure a plugin](../plugins/install.md)
- Reference: [Production checklist](checklist.md)
- Explanation: [Testing a panel](../testing/index.md)
