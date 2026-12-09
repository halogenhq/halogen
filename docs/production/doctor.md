---
title: Check a release with halogen:doctor
description: Compare each resource with its table, list the policy method behind each ability, flag unsafe defaults, and stop a deploy or a probe on any problem.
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

Find what the compiler and the boot check can't see, because it lives in the database or the environment: a column the model reads and the table lacks, a `.unique()` field without a unique index, a sorted column without an index, a `sync` queue in production.

Before you start: the panel boots, and its database is migrated. [What the compiler and the boot check catch](../core-concepts/type-safety.md) covers the checks that read the code alone.

## Run the doctor

```shell
laravel halogen:doctor
```

The doctor reads every panel of the application. For each resource it reads the model's table through the model's connection, prints the policy method behind each ability, and reports what it finds. This is Shop with its seed, before its indexes, under `APP_ENV=production`:

```text
Panel
The default queue `sync` is `sync`, so queued exports, imports and notifications run inside the request.

Resource `orders`
┌──────────┬───────────────────────┐
│ Ability  ┆ Policy method         │
╞══════════╪═══════════════════════╡
│ view_any ┆ OrderPolicy::view_any │
│ view     ┆ OrderPolicy::update   │
│ create   ┆ OrderPolicy::create   │
│ update   ┆ OrderPolicy::update   │
│ delete   ┆ OrderPolicy::delete   │
└──────────┴───────────────────────┘
`orders.customer_id` is a relation's key with no index, which its relation managers, filters, counts and cascades look up.
`orders.total` sorts the list with no index, so each sort reads the whole table.

Resource `customers`
...
`customers.country` sorts the list with no index, so each sort reads the whole table.

Resource `products`
...
`products.category_id` is a relation's key with no index, which its relation managers, filters, counts and cascades look up.
`products.price` sorts the list with no index, so each sort reads the whole table.
`products.stock` sorts the list with no index, so each sort reads the whole table.
`products.status` sorts the list with no index, so each sort reads the whole table.

Resource `categories`
...
`categories.name` sorts the list with no index, so each sort reads the whole table.

9 problems found.
```

A part without a problem reads "No problems found.", and so does the last line when nothing is wrong. With several panels, each panel's heading names it, as ``Panel `admin` ``.

The ability table is worth reading even when nothing is wrong. Here every resource's `view` is decided by the policy's `update`, because no resource sets `view = true`: whoever may edit an order may open its View page. [Policy methods](../users-and-access/policies.md) lists which method decides each ability.

## Fix what the doctor reports

Each message names the table and the column. Most fixes are a migration.

### A relation's key with no index

```text
`orders.customer_id` is a relation's key with no index, which its relation managers, filters, counts and cascades look up.
```

A foreign key or a `#[belongs_to]` column that no index starts with. PostgreSQL creates no index for a foreign key, yet the count of a customer's orders, a filter by customer and a relation manager all look records up by it. Index the column:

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

A sortable column, or the column of the default sort, that no index holds in the list's order. The migration above indexes `orders.total`. A list that every query filters by equality first sorts through an index that starts with those columns: a tenant-owned resource's index starts with the tenant's column, as `(store_id, placed_at)`, and a nested resource's with its parent's key.

### A `.unique()` field without a unique index

```text
`products.sku` is `.unique()` with no unique index on it alone, so two saves at once can both pass the check.
```

The field's check reads the table before the save, so two saves at the same moment can both pass it. Only a unique index makes the second one fail. The index holds the column alone, or on a resource that a tenant owns through a column, the tenant's column and the field's, as `(store_id, sku)`. Any other composite index allows the value more than once and doesn't count. A field with `unique_where` is left to the partial or composite index that enforces it.

### A nullability mismatch

```text
`orders.notes` is `NOT NULL`, but the model's field is an `Option`, so a save without a value fails.
```

```text
`orders.notes` allows `NULL`, but the model's field isn't an `Option`, so a record with none fails to load.
```

The model and its table disagree. Change whichever is wrong: the column's `nullable()` in a migration, or the field's type in the model.

### A missing table or column

```text
The table `orders` doesn't exist: run its migration.
```

```text
`orders.shipped_at` is missing, which the model reads.
```

The release's migrations haven't run against this database, or a column was renamed in one place only.

### A large table searched or counted on every page

```text
`customers.name` is searched in 250000 rows, each of which a search reads: give it a trigram or full-text index.
```

```text
`customers` holds 250000 rows, which each page of the list counts: `simple_paginate()` or `cursor_paginate()` skip the count.
```

From 100,000 rows on, a search for part of a value reads every row whatever its B-tree index, and an exact count of the list runs on every page. [Tune performance](performance.md) shows the search modes and the count modes that fix each.

### Whole records sent to the pages

```text
`without_projection` sends the pages whole records, every column a user may not see included.
```

The resource sends each record as the model serializes it. Remove `without_projection`, or keep secrets out of the model's JSON.

### The panel's own findings

| Message | Cause | Fix |
|---|---|---|
| ``The panel lets in every signed-in user (`any_user`): give it a policy method such as `AdminPolicy::view_panel`.`` | `Panel::new(any_user)` outside `local` and `testing` | [Decide who may use a panel](../users-and-access/panel-access.md) |
| ``The default queue `sync` is `sync`, so queued exports, imports and notifications run inside the request.`` | `QUEUE_CONNECTION=sync` outside `local` and `testing` | [Run a queue worker](workers.md#run-a-queue-worker) |
| ``The panel's files disk `local` can't be written to: …`` | The disk's directory or bucket refuses a write, which the doctor tries | [Store uploads and files](files.md) |
| `` `without_history_encryption` lets a browser's history restore the pages a user saw after they log out. `` | `Panel::without_history_encryption()` | Remove it, and serve the panel over HTTPS |
| `` `allow_public_files_disk` lets anyone with a link download the uploads, exports and failed import rows. `` | `Panel::allow_public_files_disk()` | [Keep the files disk private](files.md#keep-the-files-disk-private) |
| `The database has no table of notifications, which the bell reads: run its migration.` | `database_notifications` without its table | [Database notifications](../notifications/database.md) |
| `The database has no table of saved views, which the lists' Views menus read: run its migration.` | `saved_views` without its table | [Save and share views](../tables/saved-views.md) |
| `The database has no activity log table, which the panel records its writes in: run its migration.` | `activity_log` without its table | [Keep an activity log](../realtime-and-collaboration/activity-log.md) |
| `The database has no table of discussion messages, which the discussions keep: run its migration.` | Discussions without their table | [Discuss records and pages](../realtime-and-collaboration/discussions.md) |

`local` and `testing` count as development for the `any_user` and `sync` checks, so run the doctor with the release's environment to see them.

## Stop a deploy on a problem

The doctor only advises: whatever it finds, it exits with `0`. With `--strict` it exits with `1` when it finds a problem, so a deploy step stops there:

```shell
./shop halogen:doctor --strict
```

Run it after the migrations and before the new version takes traffic, with the production environment, so it reads the production database and settings.

## Probe a release before it takes traffic

`readiness_route` adds `GET {panel}/ready`, which runs the same checks for that panel:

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

It answers `204 No Content` when the checks find nothing and `503 Service Unavailable` when they find a problem. It doesn't say which problem; only the command does. It takes no session. Each request reads the table of every resource and counts its rows, so the route allows 6 requests a minute: point a deploy's readiness probe at it, and keep the load balancer's frequent health check on `/up`.

## What the doctor doesn't check

- **Types.** It compares columns by presence, nullability and indexes only, since every database engine names its types its own way.
- **Other tables' keys.** It checks each resource's own table. A related table's keys are checked when its own resource is, so a table with no resource, such as Shop's `order_items`, needs its indexes chosen by hand.
- **The environment around the panel.** Trusted proxies and hosts, HTTPS, `APP_DEBUG` and the scheduler are yours to check: [Production checklist](checklist.md) lists them beside the doctor's.

## See also

- Reference: [Production checklist](checklist.md)
- Reference: [Console commands](../reference/commands.md)
- Reference: [Boot checks and errors](../reference/boot-errors.md)
- Tutorial: [Ship it](../tutorial/ship.md)
