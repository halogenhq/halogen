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

Run `halogen:doctor` after the migrations to decide whether a release can take traffic. It reads each resource's table on the release's database, the panel settings that are unsafe outside development, and the tables and the disk that the panel's features need. It also lists each panel's plugins and themes. The application boots first, so the [boot checks](../../getting-started/how-it-works.md#type-safety) pass before the doctor reads anything.

## Run the doctor

Run the command with the release's configuration. It inspects each registered resource on its model's connection.

```shell
laravel halogen:doctor
```

The report has a section for each panel, headed **Panel**, or ``Panel `admin` `` when the application has several. A section lists the panel's findings, its plugins and themes, then each resource's abilities with the policy method that decides each one, and the resource's findings. A count of the problems closes the report.

Read the abilities even when a resource has no finding. A policy without a `view` method lets `update` decide who views a record, and the table shows `ProductPolicy::update` beside `view`.

## List the panel's plugins and themes [#list-the-panels-plugins]

The **Plugins** table has a row for each plugin of the panel, in the order the panel registered them. A plugin's issue template asks for this row first.

| Column | Holds |
|---|---|
| Plugin | The plugin's ID and its type, such as `stock-alerts (StockAlerts)` |
| Version | The plugin's `VERSION`, or `-` when it leaves it out |
| Schema | The schema version that the plugin's bundle was built for |
| Asset modules | Each module that the plugin adds, as its namespace and file or its URL, with the renderer it's written for, or `custom elements` for a module that every renderer hosts |
| Config section | `set` when the application's configuration holds the plugin's section, `none` for a plugin without settings, and `default` for a panel that registered it without the configuration |

`make:halogen-plugin --crate` sets `VERSION` from the crate's manifest, and an application's own plugin leaves it out. [Plugin versions](../../extending/build-a-plugin.md#registration) describes `VERSION` and `SCHEMA`.

A panel with theme crates has a **Themes** table too, in the order it layers them. **Theme** is the theme's ID, such as `soft-theme`, and **Theme contract** is the version of the [theme contract](../../extending/themes.md#the-theme-contract) that it targets.

## Check the plugins for advisories

The [plugin directory](https://github.com/halogenhq/plugins) publishes the security advisories of Halogen's plugins. `--advisories` compares them with each plugin's `VERSION`.

```shell
laravel halogen:doctor --advisories
```

The doctor fetches the directory's `advisories.toml` from GitHub, and only with this flag. Each advisory that names an installed version prints a warning under the **Plugins** table, with its severity, the first version that fixes it and a link to its details:

```text
The `redirects` plugin 0.2.0 has a high severity advisory, HALOGEN-2026-0001: An old link redirects to another origin. Update it to 0.3.4: https://github.com/halogenhq/plugins/issues/1
```

An advisory with no fixed version says `No version fixes it yet`. When none names a plugin's version, the report says `No advisories name the plugins' versions.` An advisory limited to Go's packages never matches a crate.

Each advisory counts as a finding, so `--strict` stops a deploy on it. When the doctor can't fetch or read the file, the command fails with or without `--strict`, so an unchecked release never reads as a clean one.

A plugin without a `VERSION`, or with one that isn't a semantic version, matches no advisory. The directory covers plugins alone, so check the application's other crates with [cargo audit](https://crates.io/crates/cargo-audit).

## Read the report as JSON

`--json` prints the same report as one JSON document on the standard output, for a deploy script or an issue.

```shell
laravel halogen:doctor --json
```

The document holds `panels`, an array with an object for each panel, and `problems`, the count of findings and advisories across them. A panel's object holds:

| Key | Holds |
|---|---|
| `id` | The panel's ID |
| `findings` | The panel's own findings, as the sentences below |
| `plugins` | An object for each plugin: `id`, `name`, `version` (`null` without a `VERSION`), `schema`, `assetModules` (each with `module`, and `renderer`, `null` for custom elements) and `configSection` |
| `themes` | An object for each theme: `id` and `contract`, the version of the theme contract it targets |
| `resources` | An object for each resource: `slug`, `policy` (each with `ability` and `method`) and `findings` |

With `--advisories`, each plugin also holds `advisories`, an array that is empty when none names its version. An advisory holds its `id`, `severity` (`low`, `medium`, `high` or `critical`), `summary`, `url` and `fixed`, which is `null` while no version has the fix.

`--json` combines with `--strict`, so a script reads the report and the exit code together.

## Fix what the doctor reports

Each finding names the table and the column, so you know which migration to write and on which connection.

### A relation's key with no index

Index the columns that each `#[belongs_to]` relation and each foreign key are looked up by, at the start of an index. Relation managers, filters, counts and cascades look them up.

```text
`orders.customer_id` is a relation's key with no index, which its relation managers, filters, counts and cascades look up.
```

A `#[morph_to]` relation is looked up by its type and its key together, so its index starts with both, in either order, as the one that `table.morphs(..)` adds does. The [tutorial's migration](../../getting-started/tutorial-ship.md#deploy-the-shop) indexes `orders.customer_id`. Shop indexes another relation's key, `orders.user_id`, and the column that sorts the categories, `categories.position`, in a migration of their own:

::include[../../../rust/examples/shop/database/migrations/2026_12_10_019000_index_the_order_lookups.rs#deployment/doctor/4]{meta='title="database/migrations/2026_12_10_019000_index_the_order_lookups.rs"'}

### A sort with no index

Index each sortable column of the list and the column of its default sort.

```text
`orders.total` sorts the list with no index, so each sort reads the whole table.
```

A tenant-owned or nested resource's list always filters by its tenant's or its parent's key. Its index starts with those keys, in either order, then the sort's column, and the finding names them: ``sorts the list with no index on it after `team_id` ``.

### A large list with no index in its default order

An index on the first column of the [default order](../../tables/search.md#index-the-default-order) still leaves the rows that tie on it to sort. From 100,000 rows, the doctor compares the whole order with each index, behind the tenant's and the parent's keys, the columns that the default tab and filters compare with a value, and the trash's column.

```text
`customers` holds 250000 rows with no index in the list's default order, so each page sorts the rows it matches: index `(country, name, id)`.
```

Create the index that it names, in those directions. The doctor skips an order that no index can hold, such as one by a count, a relationship's column or a closure.

### A uniqueness rule without a unique index [#a-unique-field-without-a-unique-index]

Back each `.unique()` field with a unique index on its column alone. Validation can't serialize two saves at once, so both can pass the check.

```text
`products.sku` is `.unique()` with no unique index on it alone, so two saves at once can both pass the check.
```

On a tenant-owned resource, a unique index on the tenant's column and the field's, in either order, also counts, since the tenant's check adds its column. The doctor skips `unique_where` and `unique_in`, whose conditions you review yourself.

### A nullability mismatch

A column that the form writes must agree with the model's field in both directions. A `NOT NULL` column under an `Option` field fails a save that leaves the value out:

```text
`orders.notes` is `NOT NULL`, but the model's field is an `Option`, so a save without a value fails.
```

A column that allows `NULL` under a field that isn't an `Option` fails to load a record that has none:

```text
`orders.notes` allows `NULL`, but the model's field isn't an `Option`, so a record with none fails to load.
```

Change the migration or the field, whichever is wrong.

### A missing table or column

Run the migrations on the model's connection, and check the model's table name.

```text
The table `orders` doesn't exist: run its migration.
```

When the table exists, compare the model's field names with the migration's columns.

```text
`orders.shipped_at` is missing, which the model reads.
```

### A large table searched or counted on every page

From 100,000 rows, the doctor flags each searchable column and a list that counts its rows. Check the query's plan, the search's index and the list's [pagination mode](performance.md#count-large-lists-with-a-limit). These findings are prompts: the doctor doesn't read search indexes, and doesn't account for every search mode or count cap.

```text
`customers.name` is searched in 250000 rows, each of which a search reads: give it a trigram or full-text index.
```

```text
`customers` holds 250000 rows, which each page of the list counts: `simple_paginate()` or `cursor_paginate()` skip the count.
```

### Whole records sent to the pages

Keep the projection. A field that the schema hides still travels in a whole record.

```text
`without_projection` sends the pages whole records, every column a user may not see included.
```

### The imports' tables

An import records each row that it writes in `imported_rows`, on the connection of the model it creates. The doctor checks each connection once, and names the first import that writes through it, a resource's or a relation manager's.

```text
The database has no imported_rows table, which the `customers` import records its written rows in: run `halogen:install --imports` and migrate.
```

```text
The database has no imported_rows table, which the import of the `customers` resource's `orders` relation manager records its written rows in: run `halogen:install --imports` and migrate.
```

When the panel has an import and the default workflow store keeps its runs in the database, the doctor also looks for that store's tables on its connection. Another store skips the check.

```text
The database has no `workflow_runs` table, which the imports' workflow runs in: run `halogen:install --imports` and migrate.
```

[Give imports their tables](workers.md#give-imports-their-tables) shows the migrations.

### The panel's own findings

Fix the setting or create the missing table, then run the doctor again with the production configuration. A table that can't be read and a disk that can't be written to count as findings too. The finding says that the application's log has the error, since the error may hold a credential or a host.

| Finding | Fix |
|---|---|
| `any_user` outside `local` and `testing` | Give the panel a [policy method](../../users-and-access/index.md#panel-access), such as `AdminPolicy::view_panel`. |
| A `sync` default queue outside `local` and `testing` | Choose a queue with a [running worker](workers.md#run-a-queue-worker). |
| A `cookie` session driver outside `local` and `testing` | Choose a [server-side session driver](deployment.md#set-the-production-environment). |
| The panel's files disk can't be written to | Check the credentials and the write and delete permissions of the [files disk](files.md). |
| `without_history_encryption` | Remove the opt-out and serve the panel over HTTPS. |
| `allow_public_files_disk` | [Keep the files disk private](files.md#keep-the-files-disk-private) and remove the opt-out. |
| `bootstrap/ssr` without this build's pages, with `INERTIA_SSR` on | Run [`halogen:ssr`](server-rendering.md#run-it-with-each-release), then restart its Node process. |
| No notifications table | Run the [database notifications](../../panels/notifications.md#database) migration. |
| No personal access tokens table | Run the token store's migration, which `halogen:install --ai` writes for [AI access](../../integrations/access.md). |
| Personal access tokens without a panel, which every panel refuses | Give each token that should keep working to its panel, as the [0.5 upgrade guide](../upgrade/0-5.md#token-panel) shows. The others' users create new ones. The doctor counts the tokens that are neither revoked nor expired. |
| No saved views table | Run the [saved views](../../tables/saved-views.md) migration. |
| No activity log table | Run the [activity log](../../resources/activity-log.md)'s migration, which `halogen:install --activity-log` writes. |
| No discussion messages table | Run the [discussions](../../panels/collaboration.md#discussions) migration. |
| No `imported_rows` or workflow table | Run `halogen:install --imports`, then migrate, for the [imports](../../resources/exports.md). |

```text
The default queue `sync` is `sync`, so queued exports, imports and notifications run inside the request.
```

## Stop a deploy on a problem

Without `--strict`, the command exits `0` whatever it finds. With it, the command exits `1` when the report holds a problem. An error while inspecting a resource fails the command either way. Run the strict inspection with the production configuration before the release takes traffic.

```shell
./halogen-shop halogen:doctor --strict
```

Add `--advisories` to stop on the plugins' advisories too. The command then needs to reach `raw.githubusercontent.com` and fails without it, so a deploy that can't depend on the network checks the advisories in CI.

## Probe a release before it takes traffic

`readiness_route()` adds a probe at `{panel}/ready` that needs no login. This panel admits users through `AdminPolicy::view_panel` and adds the probe:

::include[../../../rust/examples/shop/docs/deployment/src/doctor.rs#deployment/doctor/18]{meta='title="src/admin/mod.rs"'}

`GET /admin/ready` runs the doctor's checks and answers `204` when they find no problem, or `503` when they find one, without saying which. It never fetches the advisories. An error while inspecting propagates. While the panels are [in maintenance](deployment.md#hold-the-panels-in-maintenance), it answers `503` with the configured `Retry-After` before it checks anything.

Each request inspects the tables, counts their rows, and writes and deletes a file on the files disk. The route takes six requests a minute from a network, an IPv4 address or an IPv6 `/64`, and answers `429` past that. Use it to admit a release, and keep frequent liveness checks on `/up`.

## What the doctor doesn't check

The doctor doesn't compare column types, read full-text or trigram indexes, or inspect the tables of models that no resource registers. It lists plugins and themes without judging them: a plugin built for another schema version, a plugin's configuration error, or a theme for another version of the theme contract stops the boot before the doctor runs. It can't tell whether the proxy is trusted, HTTPS is on, debug is off, or the workers and the scheduler run. The [production checklist](checklist.md) covers those.

## See also

- Explanation: [Types, boot checks and request checks](../../getting-started/how-it-works.md#type-safety)
- How-to: [Run workers, scheduling and pruning](workers.md)
- How-to: [Install and configure a plugin](../../extending/plugins.md#install)
- Reference: [Production checklist](checklist.md)
- Testing: [Smoke-test every resource](../testing/smoke-tests.md)
