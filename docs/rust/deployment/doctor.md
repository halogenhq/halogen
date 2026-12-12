---
title: Check a release with halogen:doctor
description: Inspect resource tables, indexes, storage, unsafe release settings and each panel's plugins before a release takes traffic.
type: how-to
related:
  - deployment/index
  - concepts/type-safety
  - concepts/writes
  - plugins/install
prerequisites:
  - concepts/schema-and-renderers
---

Run the doctor after the migrations to decide whether a release can take traffic. It reads each resource's table on the real database, the panel's settings that are unsafe outside development, the tables that the panel's features need, and the plugins that each panel runs. The application boots first, so the [declaration checks](../concepts/type-safety.md) pass before the doctor reads the database.

## Run the doctor

The command inspects each registered resource on its model's connection. For each panel it prints the panel's findings, its plugins, then each resource's abilities with the policy methods they map to and the resource's findings, and a total at the end. Read the abilities even without findings: viewing a record uses the update ability when the resource has no View page.

```shell
laravel halogen:doctor
```

An application with several panels gets a report for each panel, headed with the panel's ID.

## List the panel's plugins

The report's **Plugins** table has a row for each plugin of the panel, in the order the panel added them. A plugin's issue template asks for this row first:

| Column | Holds |
|---|---|
| Plugin | The plugin's ID and its type, such as `stock-alerts (StockAlerts)` |
| Version | The plugin crate's version, from its `Plugin::VERSION`, or `-` for a plugin that declares none |
| Schema | The schema version that the plugin's bundle was built for |
| Asset modules | Each module the plugin adds, as its namespace and file or its URL, with the renderer it's written for, or `custom elements` for a module that every renderer hosts |
| Config section | `set` when the application's configuration holds the plugin's section, `none` for a plugin without settings, and `default` for a panel built without the application's configuration, as in a test |

A plugin crate that `make:halogen-plugin --crate` generates sets `VERSION` from its manifest, and a plugin of your application leaves it unset. [Plugin registration and lifecycle](../plugins/reference.md#version) describes `VERSION` and `SCHEMA` on the trait.

## Read the report as JSON

`--json` prints the same report as one JSON document on the standard output, for a deploy script, a support ticket or a plugin's issue:

```shell
laravel halogen:doctor --json
```

The document holds `panels`, an array with an object for each panel, and `problems`, the count of findings across them. A panel's object holds:

| Key | Holds |
|---|---|
| `id` | The panel's ID |
| `findings` | The panel's own findings, as the sentences below |
| `plugins` | An object for each plugin: `id`, `name`, `version` (`null` when undeclared), `schema`, `assetModules` (each with `module`, and `renderer`, `null` for custom elements) and `configSection` (`set`, `none` or `default`) |
| `resources` | An object for each resource: `slug`, `policy` (each with `ability` and `method`) and `findings` |

`--json` combines with `--strict`, so a script reads the report and the exit code together.

## Fix what the doctor reports

### A relation's key with no index

Index the relation's key with its columns at the start of the index. Relation managers, filters, counts and cascades look it up.

```text
`orders.customer_id` is a relation's key with no index, which its relation managers, filters, counts and cascades look up.
```

```rust,standalone_crate {title="database/migrations/2026_12_10_019000_index_the_order_lookups.rs"}
use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("orders", |table| {
            table.index(["customer_id"]);
            table.index(["total"]);
        })
        .await
}
# fn main() {}
```

### A sort with no index

Index the sortable columns and the default sort's columns. The tenant's and the parent's equality columns come before the sort's column, in either order.

```text
`orders.total` sorts the list with no index, so each sort reads the whole table.
```

### A uniqueness rule without a unique index [#a-unique-field-without-a-unique-index]

Back a uniqueness rule with a unique index on the field alone, or on the tenant and the field for a tenant's column. Validation can't serialize two saves at once. The doctor skips a custom `unique_where`, which you review yourself.

```text
`products.sku` is `.unique()` with no unique index on it alone, so two saves at once can both pass the check.
```

### A nullability mismatch

Match the model's `Option` and the migration's nullability. The doctor compares the columns that a form binds, which would otherwise fail to load or to insert without a value.

```text
`orders.notes` is `NOT NULL`, but the model's field is an `Option`, so a save without a value fails.
```

```text
`orders.notes` allows `NULL`, but the model's field isn't an `Option`, so a record with none fails to load.
```

### A missing table or column

Run the migrations on the model's connection, then check that the model's names and the migration's agree.

```text
The table `orders` doesn't exist: run its migration.
```

```text
`orders.shipped_at` is missing, which the model reads.
```

### A large table searched or counted on every page

From 100,000 rows, review the search's index and pagination without a count. These are prompts: the doctor doesn't verify search indexes, and doesn't account for every search mode and count limit.

```text
`customers.name` is searched in 250000 rows, each of which a search reads: give it a trigram or full-text index.
```

```text
`customers` holds 250000 rows, which each page of the list counts: `simple_paginate()` or `cursor_paginate()` skip the count.
```

### Whole records sent to the pages

Keep the projection unless every column that the model serializes is safe for the page. A field that the schema hides stays among the attributes of a whole record.

```text
`without_projection` sends the pages whole records, every column a user may not see included.
```

### The imports' tables

An import writes through the workflow tables and records each written row in the `imported_rows` table, on the connection of the model it creates. The doctor looks for `imported_rows` on the connection of each import's model: a resource's own model for a resource's import, and the related model for a relation manager's import. It checks each connection once, and names the first import that writes there. When the panel imports at all and the default workflow store keeps its runs in the database, it also looks for each of that store's tables on its connection. A memory store or a store of another driver adds no finding. `halogen:install --imports` writes the missing migrations; then run `migrate`.

```text
The database has no imported_rows table, which the `subscribers` import records its written rows in: run `halogen:install --imports` and migrate.
```

```text
The database has no imported_rows table, which the import of the `customers` resource's `orders` relation manager records its written rows in: run `halogen:install --imports` and migrate.
```

```text
The database has no `workflow_runs` table, which the imports' workflow runs in: run `halogen:install --imports` and migrate.
```

[Run workers, scheduling and pruning](workers.md#give-imports-their-tables) shows both migrations.

### The panel's own findings

Fix the setting or create the missing table, then inspect again with the production settings. An error while inspecting the storage counts as a finding too.

| Finding | Action |
|---|---|
| `any_user` outside `local` and `testing` | [Decide who may use a panel](../users-and-access/panel-access.md) through a policy method. |
| A `sync` default queue outside development | [Run a queue worker](workers.md#run-a-queue-worker) and choose its connection. |
| The panel's files disk can't be written to | Check the credentials and the write and delete permissions, as [Store uploads and files](files.md) describes. |
| `without_history_encryption` | Remove the opt-out and serve the panel over HTTPS. |
| `allow_public_files_disk` | [Keep the files disk private](files.md#keep-the-files-disk-private). |
| Missing notifications table | Run the [database notifications](../notifications/database.md) migration. |
| Missing personal access tokens table | Run the token store's migration for the AI access. |
| Missing saved views table | Run the migration of the [saved views](../tables/saved-views.md). |
| Missing activity log table | Run the [activity log](../resources/activity-log.md) migration. |
| Missing discussion messages table | Run the [discussions](../realtime/discussions.md) migration. |
| Missing `imported_rows` or workflow table | Run `halogen:install --imports`, then `migrate`, for the [imports](../resources/imports.md). |

## Stop a deploy on a problem

Without `--strict` the command exits zero whatever it finds; with it, it exits one when it finds a problem. An error while inspecting a resource fails either. Run the strict inspection with the production environment before the release takes traffic.

```shell
./halogen-shop halogen:doctor --strict
```

## Probe a release before it takes traffic

`readiness_route()` adds a probe that needs no sign-in. It answers `204` without findings and `503` with findings, without saying which. An error while inspecting propagates. While `halogen:down` holds the application in [maintenance](deployment.md#hold-the-panels-in-maintenance), it answers `503` with the command's `Retry-After` before it inspects anything, so a release waits for `halogen:up`.

The probe inspects the tables, counts rows, and writes and deletes a test file. It takes six requests a minute from each address. Use it to admit a release, and keep frequent liveness checks on `/up`.

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::Panel;
use halogen_react::React;

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .readiness_route()
}
# fn main() {}
```

## What the doctor doesn't check

The doctor doesn't compare the database's column types, verify full-text or trigram indexes, or inspect the tables of models that no resource registers. It lists the plugins without judging them: a plugin built for another schema version, or with a config section that the application doesn't set, stops the boot before the doctor runs. It can't prove the proxy's trust, HTTPS, the debug settings, that the workers run or that the scheduler runs. The [production checklist](checklist.md) covers the infrastructure.

## See also

- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
- How-to: [Run workers, scheduling and pruning](workers.md)
- How-to: [Install and configure a plugin](../plugins/install.md)
- Testing: [Smoke-test every resource](../testing/smoke-tests.md)
- Reference: [Testing helpers and assertions](../testing/reference.md)
