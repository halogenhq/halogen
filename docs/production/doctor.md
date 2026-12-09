---
title: Check a release with halogen:doctor
description: Compare each resource with its table, list the policy behind each ability, flag unsafe defaults, and stop a deploy on any problem.
type: how-to
related:
  - production/checklist
  - production/deployment
  - production/performance
  - reference/commands
  - reference/boot-errors
prerequisites:
  - core-concepts/type-safety
---

Inspect a release's database and environment with `halogen:doctor`, then use its findings to decide whether the release can take traffic.

Before you start: migrate the database and confirm that the panel boots. [What the compiler and the boot check catch](../core-concepts/type-safety.md) explains the checks that don't inspect live storage.

## Run the doctor

```shell
laravel halogen:doctor
```

The command inspects every panel and each resource's table through the model's connection. It prints panel findings, then an ability-to-policy table and findings for each resource. Sections without findings read "No problems found." The final line reports the total problem count or confirms that none were found. With several panels, headings identify each panel.

Read the ability table even when inspection passes. A resource without a View page uses `update` for record viewing; [Policy methods](../users-and-access/policies.md) explains the mapping.

## Fix what the doctor reports

Resource findings name the affected table and column. Apply schema fixes through migrations, then run the command again.

### A relation's key with no index

```text
`orders.customer_id` is a relation's key with no index, which its relation managers, filters, counts and cascades look up.
```

The doctor checks declared foreign keys and `#[belongs_to]` columns for an index with those keys at its start. Add the missing index so relation lookups can use it. This migration indexes Shop's customer lookup and order-total sort:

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

```text
`orders.total` sorts the list with no index, so each sort reads the whole table.
```

The doctor checks sortable model columns and the default sort. For a tenant-owned or nested list, the index must put the equality-scope columns before the sorted column. When both tenant and parent apply, either order of those leading columns is accepted.

### A `.unique()` field without a unique index

```text
`products.sku` is `.unique()` with no unique index on it alone, so two saves at once can both pass the check.
```

Validation alone can't prevent two simultaneous saves from accepting the same value. Add a unique index on the column alone, or, for column-based tenant ownership, on the tenant and field columns. An unrelated composite index doesn't enforce that rule. Fields using `unique_where` require you to choose the corresponding partial or composite constraint; the doctor skips their unique-index check.

### A nullability mismatch

```text
`orders.notes` is `NOT NULL`, but the model's field is an `Option`, so a save without a value fails.
```

```text
`orders.notes` allows `NULL`, but the model's field isn't an `Option`, so a record with none fails to load.
```

The comparison covers model columns bound to form fields. Match the model's `Option` type and the database column's `nullable()` setting to the intended data.

### A missing table or column

```text
The table `orders` doesn't exist: run its migration.
```

```text
`orders.shipped_at` is missing, which the model reads.
```

Run the release's migrations against this connection. If they have run, check for a table or column name that differs between the model and migration.

### A large table searched or counted on every page

```text
`customers.name` is searched in 250000 rows, each of which a search reads: give it a trigram or full-text index.
```

```text
`customers` holds 250000 rows, which each page of the list counts: `simple_paginate()` or `cursor_paginate()` skip the count.
```

At 100,000 rows, the doctor flags each searchable model column and default pagination. These are review prompts: it doesn't inspect trigram or full-text indexes, the active search mode, or whether a count limit bounds the query. [Tune performance](performance.md) explains the choices.

### Whole records sent to the pages

```text
`without_projection` sends the pages whole records, every column a user may not see included.
```

Remove `without_projection` to send only declared page attributes. If you retain it, review the model's entire serialized record for secrets.

### The panel's own findings

| Finding | Action |
|---|---|
| `any_user` outside `local` and `testing` | [Decide who may use a panel](../users-and-access/panel-access.md) through a policy method. |
| A `sync` default queue outside development | [Run a queue worker](workers.md#run-a-queue-worker) and select its connection. |
| The panel's files disk can't be written to | Check credentials and write/delete permissions as described in [Store uploads and files](files.md). |
| `without_history_encryption` | Remove the opt-out and serve the panel over HTTPS. |
| `allow_public_files_disk` | [Keep the files disk private](files.md#keep-the-files-disk-private). |
| Missing notifications table | Run the [database notifications](../notifications/database.md) migration. |
| Missing personal access tokens table | Run the token-store migration for enabled AI access. |
| Missing saved views table | Run the migration for [saved views](../tables/saved-views.md). |
| Missing activity log table | Run the [activity log](../realtime-and-collaboration/activity-log.md) migration. |
| Missing discussion messages table | Run the [discussions](../realtime-and-collaboration/discussions.md) migration. |

Storage-table inspection errors are reported as findings too. Use the production environment to exercise the access and queue checks that development skips.

## Stop a deploy on a problem

```shell
./halogen-shop halogen:doctor --strict
```

Ordinary mode returns `0` even with findings. Strict mode returns `1` when it finds problems. An error inspecting a resource can fail either mode. Run strict mode after migrations and before admitting traffic.

## Probe a release before it takes traffic

Enable `GET {panel}/ready` on the panel:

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

The route runs that panel's checks without a session. It returns `204 No Content` without findings or `503 Service Unavailable` with findings; it doesn't disclose their details. Inspection errors propagate as application errors.

Each probe inspects resource tables, counts rows and writes then deletes a file on the panel's files disk. The route permits 6 requests per minute per address. Use it during deployment, and keep frequent load-balancer health checks on `/up`.

## What the doctor doesn't check

The doctor compares column presence, form-bound nullability and selected index paths. It doesn't compare database types, verify search indexes or inspect tables belonging to models without a registered resource. Choose those tables' indexes yourself.

It also can't validate the surrounding infrastructure: proxy and host trust, HTTPS, `APP_DEBUG`, worker processes and the scheduler. Use the [Production checklist](checklist.md) for those checks.

## See also

- Reference: [Console commands](../reference/commands.md)
- Reference: [Boot checks and errors](../reference/boot-errors.md)
- Tutorial: [Ship it](../tutorial/ship.md)
