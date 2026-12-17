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

Run `halogen:doctor` after migration to check the release against its actual database and storage, and its plugins against the published security advisories. The application must pass [boot checks](../concepts/type-safety.md) before inspection starts.

## Run the doctor

Use the same configuration as the release. The doctor inspects each registered model on its own connection.

```shell
laravel halogen:doctor
```

Read the report by panel ID. Each panel has findings, its plugins and themes, and a section for each resource. Check the ability mappings even when the final count is zero. For example, a resource can use `update` to authorize viewing.

## List the panel's plugins and themes [#list-the-panels-plugins]

The **Plugins** table follows registration order. Include the matching row when reporting a plugin issue.

| Column | How to read it |
|---|---|
| Plugin | ID followed by the type, such as `stock-alerts (StockAlerts)`. |
| Version | `Plugin::VERSION` or `-` when omitted. |
| Schema | Version the plugin bundle targets. |
| Asset modules | Namespace and file or URL, plus the target renderer. `custom elements` works across renderers. |
| Config section | `set` for an application section, `none` for no settings and `default` when built without application configuration. |

`make:halogen-plugin --crate` takes the version from the manifest. An application plugin can leave it unset. See [plugin versions](../plugins/reference.md#version) for `VERSION` and `SCHEMA`.

A panel with theme crates has a **Themes** table too, in the order it layers them. **Theme** is the theme's ID, such as `soft-theme`, and **Theme contract** the version of the [theme contract](../../shared/themes.md#the-theme-contract) that it targets.

## Check the plugins for advisories

The [plugin directory](https://github.com/halogenhq/plugins) publishes the security advisories of Halogen's plugins. Pass `--advisories` to compare them with each plugin's `VERSION`.

```shell
laravel halogen:doctor --advisories
```

The doctor fetches the directory's `advisories.toml` from GitHub, and only with this flag. Each advisory that names an installed version prints a warning under the **Plugins** table. It gives the severity, the first version with the fix and a link to the details.

```text
The `redirects` plugin 0.2.0 has a high severity advisory, HALOGEN-2026-0001: An old link redirects to another origin. Update it to 0.3.4: https://github.com/halogenhq/plugins/issues/1
```

An advisory counts as a finding, so `--strict` stops a deploy on it. When the doctor can't fetch or read the file, the command fails in either mode, and an unchecked release never reads as a clean one.

A plugin without a `VERSION` matches no advisory. The directory covers plugins alone, so check the application's other crates with [cargo audit](https://crates.io/crates/cargo-audit).

## Read the report as JSON

For a deployment script or issue report, send the same results to standard output as one document.

```shell
laravel halogen:doctor --json
```

`problems` counts the findings and advisories across the `panels` array. Each panel object contains these keys.

| Key | Value |
|---|---|
| `id` | Panel identifier. |
| `findings` | Panel-level messages. |
| `plugins` | Entries with `id`, `name`, `version`, `schema`, `assetModules` and `configSection`. An undeclared version is `null`. Each module has `module` and `renderer`, with `null` for custom elements. |
| `themes` | Entries with `id` and `contract`, the version of the theme contract. |
| `resources` | Entries with `slug`, `policy` and `findings`. Each policy entry pairs an `ability` with a `method`. |

With `--advisories`, each plugin also has `advisories`, an array that is empty when none names its version. An entry has `id`, `severity` (`low`, `medium`, `high` or `critical`), `summary`, `url` and `fixed`, which is `null` while no version has the fix.

Combine `--json` with `--strict` to get both the report and a failure status for findings.

## Fix what the doctor reports

Use the names in the report to choose the table, column and connection for each correction.

### A relation's key with no index

```text
`orders.customer_id` is a relation's key with no index, which its relation managers, filters, counts and cascades look up.
```

An index for this finding must start with `orders.customer_id`. A `#[morph_to]` relation is looked up by its type and its key, so its index starts with both, as the one that `table.morphs(..)` adds does. The [tutorial migration](../tutorial/ship.md#the-lists-have-supporting-indexes) includes that key. Shop uses the same pattern below for another relation, `orders.user_id`, and a separate sort column, `categories.position`.

::include[../../../rust/examples/shop/database/migrations/2026_12_10_019000_index_the_order_lookups.rs#deployment/doctor/4]{meta='title="database/migrations/2026_12_10_019000_index_the_order_lookups.rs"'}

### A sort with no index

```text
`orders.total` sorts the list with no index, so each sort reads the whole table.
```

Cover each sortable column and the default order. For a scoped list, put the tenant and parent equality keys first, in either order, then the sort column.

### A large list with no index in its default order

```text
`customers` holds 250000 rows with no index in the list's default order, so each page sorts the rows it matches: index `(country, name, id)`.
```

An index on the first column of the [default order](../tables/sort.md#index-the-default-order) still leaves the rest to sort. From 100,000 rows the doctor compares the whole order with each index, behind the tenant's and the parent's columns, the ones that the default tab and filters compare with a value, and the trash. Create the index it names, in those directions. It skips an order that no index holds, such as one by a count, a relationship's column or a closure.

### A uniqueness rule without a unique index [#a-unique-field-without-a-unique-index]

```text
`products.sku` is `.unique()` with no unique index on it alone, so two saves at once can both pass the check.
```

Two concurrent saves can pass validation together. Add a unique index on the field alone or on tenant and field for tenant-scoped uniqueness. Review custom `unique_where` conditions yourself. The doctor skips them.

### A nullability mismatch

A form-bound column must agree with the model in both directions. Make the column nullable when an omitted value should save as `NULL`.

```text
`orders.notes` is `NOT NULL`, but the model's field is an `Option`, so a save without a value fails.
```

If the database can return `NULL`, the model must accept it through `Option`.

```text
`orders.notes` allows `NULL`, but the model's field isn't an `Option`, so a record with none fails to load.
```

### A missing table or column

Check the model's connection and table name. Apply outstanding migrations there.

```text
The table `orders` doesn't exist: run its migration.
```

If the table exists, compare the model's column spelling with the migration.

```text
`orders.shipped_at` is missing, which the model reads.
```

### A large table searched or counted on every page

At 100,000 rows the doctor flags searches and list counts for review. Inspect the actual plan and [pagination mode](performance.md#count-large-lists-with-a-limit). These prompts don't verify search indexes or account for every search mode or count cap.

```text
`customers.name` is searched in 250000 rows, each of which a search reads: give it a trigram or full-text index.
```

```text
`customers` holds 250000 rows, which each page of the list counts: `simple_paginate()` or `cursor_paginate()` skip the count.
```

### Whole records sent to the pages

Keep projection enabled. Hiding a field in the schema doesn't remove its value from a serialized whole record.

```text
`without_projection` sends the pages whole records, every column a user may not see included.
```

### The imports' tables

Run `halogen:install --imports` and migrate the [workflow and receipt tables](workers.md#give-imports-their-tables). Each model that receives imported records needs `imported_rows` on its connection. The doctor checks each connection once and identifies the first import that uses it.

```text
The database has no imported_rows table, which the `subscribers` import records its written rows in: run `halogen:install --imports` and migrate.
```

For a relation manager, check the related model's connection.

```text
The database has no imported_rows table, which the import of the `customers` resource's `orders` relation manager records its written rows in: run `halogen:install --imports` and migrate.
```

A database-backed default workflow store also needs its workflow tables on the store's connection. Memory and other drivers skip this check.

```text
The database has no `workflow_runs` table, which the imports' workflow runs in: run `halogen:install --imports` and migrate.
```

### The panel's own findings

Storage inspection errors count as findings. Check the deployed settings and run the command again after each fix.

| Finding | Resolution |
|---|---|
| `any_user` outside `local` and `testing` | Set a [panel policy](../users-and-access/panel-access.md). |
| Production queue uses `sync` | Choose a queue with a [running worker](workers.md#run-a-queue-worker). |
| Production sessions use `cookie` | Choose a [server-side session driver](deployment.md#set-the-production-environment). |
| Files disk probe fails | Check credentials and permissions to write and delete [working files](files.md). |
| `without_history_encryption` | Remove the opt-out and use HTTPS. |
| `allow_public_files_disk` | Choose [private storage](files.md#keep-the-files-disk-private) and remove the opt-out. |
| `bootstrap/ssr` without this build's pages, with `INERTIA_SSR` on | Run [`halogen:ssr`](server-rendering.md#run-it-with-each-release), then restart its Node process. |
| Missing notifications table | Migrate [database notifications](../notifications/database.md). |
| Missing personal access tokens | Apply the token store migration. |
| Missing saved views | Apply the [saved views](../tables/saved-views.md) migration. |
| Missing activity log | Create the [activity log](../resources/activity-log.md) table. |
| Missing discussion messages | Migrate [discussions](../realtime/discussions.md). |
| Missing import storage | Install and migrate the [import tables](../resources/imports.md). |

## Stop a deploy on a problem

A completed report exits `0` by default. Use strict mode in production to exit `1` when findings remain. An error inspecting a resource fails the command in either mode.

```shell
./halogen-shop halogen:doctor --strict
```

Add `--advisories` to stop on the plugins' advisories too. The command then needs access to `raw.githubusercontent.com` and fails without it, so a deploy that can't depend on the network checks them in CI.

## Probe a release before it takes traffic

Add `readiness_route()` to your panel. This `panel()` function uses `AdminPolicy::view_panel` for panel access and registers the probe alongside the renderer.

::include[../../../rust/examples/shop/docs/deployment/src/doctor.rs#deployment/doctor/18]{meta='title="src/admin/mod.rs"'}

`GET /admin/ready` needs no login. It returns `204` for a clean report or `503` for findings, without disclosing details. It never fetches the advisories. Inspection errors propagate. During [maintenance](deployment.md#hold-the-panels-in-maintenance), it returns `503` with the configured `Retry-After` before running checks.

Each probe counts rows, inspects tables and writes and deletes a test file. The limit is six requests per minute per address. Keep frequent liveness checks on `/up`.

## What the doctor doesn't check

Check column types, full-text or trigram indexes and unregistered models separately. A plugin's schema or configuration error, or a theme for another version of the contract, prevents the boot before you see a report.

Use the [production checklist](checklist.md) to verify proxy trust, HTTPS, debug settings and the worker and scheduler processes.

## See also

- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
- How-to: [Run workers, scheduling and pruning](workers.md)
- How-to: [Install and configure a plugin](../plugins/install.md)
- Testing: [Smoke-test every resource](../testing/smoke-tests.md)
- Reference: [Testing helpers and assertions](../testing/reference.md)
