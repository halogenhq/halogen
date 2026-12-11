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

Run the doctor after migrations to decide whether a release can accept traffic. It reads each resource's table on the real database, the panel's settings that are unsafe outside development, and the plugins that each panel runs. [Declaration checks](../concepts/type-safety.md) must pass before database inspection, since the application boots first.

## Run the doctor

The command inspects each registered resource on its model's connection. For each panel it prints the panel's findings, its plugins, then each resource's ability-to-policy mapping and findings, and a total at the end. Read the ability table even without findings: viewing a record uses update access when a resource has no View page.

```shell
laravel halogen:doctor
```

An application with several panels gets a report per panel, each headed with the panel's ID.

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

Index the relation key with its columns at the index's start. Relation managers, filters, counts and cascades look it up.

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

Index sortable and default-sort columns. Tenant and parent equality columns precede the sort column; either order of both equality columns is accepted.

```text
`orders.total` sorts the list with no index, so each sort reads the whole table.
```

### A uniqueness rule without a unique index [#a-unique-field-without-a-unique-index]

Back uniqueness with a unique index on the field alone, or on the tenant and the field for column ownership. Validation can't serialize simultaneous saves. Review custom `unique_where` constraints yourself; the doctor skips them.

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

Run migrations on the model's actual connection, then check the model's and the migration's names for disagreement.

```text
The table `orders` doesn't exist: run its migration.
```

```text
`orders.shipped_at` is missing, which the model reads.
```

### A large table searched or counted on every page

At 100,000 rows, review indexed search and count-free pagination. These are prompts: the doctor doesn't verify search indexes or account for every search mode and count cap.

```text
`customers.name` is searched in 250000 rows, each of which a search reads: give it a trigram or full-text index.
```

```text
`customers` holds 250000 rows, which each page of the list counts: `simple_paginate()` or `cursor_paginate()` skip the count.
```

### Whole records sent to the pages

Keep projection unless every serialized model column is safe for the page. Hidden schema fields don't remove attributes from a whole-record response.

```text
`without_projection` sends the pages whole records, every column a user may not see included.
```

### The panel's own findings

Repair the reported configuration or missing feature table, then inspect again with production settings. Storage inspection errors also count as findings.

| Finding | Action |
|---|---|
| `any_user` outside `local` and `testing` | [Decide who may use a panel](../users-and-access/panel-access.md) through a policy method. |
| A `sync` default queue outside development | [Run a queue worker](workers.md#run-a-queue-worker) and select its connection. |
| The panel's files disk can't be written to | Check credentials and write and delete permissions as described in [Store uploads and files](files.md). |
| `without_history_encryption` | Remove the opt-out and serve the panel over HTTPS. |
| `allow_public_files_disk` | [Keep the files disk private](files.md#keep-the-files-disk-private). |
| Missing notifications table | Run the [database notifications](../notifications/database.md) migration. |
| Missing personal access tokens table | Run the token store's migration for enabled AI access. |
| Missing saved views table | Run the migration for [saved views](../tables/saved-views.md). |
| Missing activity log table | Run the [activity log](../resources/activity-log.md) migration. |
| Missing discussion messages table | Run the [discussions](../realtime/discussions.md) migration. |

## Stop a deploy on a problem

Ordinary mode returns zero despite findings; strict mode returns one when findings exist. Resource inspection errors can fail either mode. Run strict inspection with the production environment before routing traffic.

```shell
./halogen-shop halogen:doctor --strict
```

## Probe a release before it takes traffic

Enable `readiness_route()` for an unauthenticated probe. It returns `204` without findings and `503` with findings, without disclosing details. Inspection errors propagate. While `halogen:down` holds the application in [maintenance](deployment.md#hold-the-panels-in-maintenance), it returns `503` with the command's `Retry-After` before it inspects anything, so a release waits for `halogen:up`.

The probe inspects tables, counts rows and writes and deletes a test file. It allows six requests per minute per address. Use it during release admission and keep frequent liveness checks on `/up`.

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

The doctor doesn't compare database column types, verify full-text or trigram indexes, or inspect unregistered model tables. It lists the plugins without judging them: a plugin built for another schema version, or with a config section that the application doesn't set, stops the boot before the doctor runs. It also can't prove proxy trust, HTTPS, debug settings, worker operation or scheduling. Use the [production checklist](checklist.md) for infrastructure checks.

## See also

- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
- How-to: [Install and configure a plugin](../plugins/install.md)
- Testing: [Smoke-test every resource](../testing/smoke-tests.md)
- Reference: [Testing helpers and assertions](../testing/reference.md)
