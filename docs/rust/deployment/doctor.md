---
title: Check a release with halogen:doctor
description: Inspect resource tables, indexes, storage and unsafe release settings.
type: how-to
related:
  - deployment/index
  - concepts/type-safety
  - concepts/writes
prerequisites:
  - concepts/schema-and-renderers
---

Run the doctor after migrations to decide whether a release can accept traffic. [Declaration checks](../concepts/type-safety.md) must pass before database inspection.

## Run the doctor

The command inspects each registered resource on its model connection. It prints panel findings, ability-to-policy mappings, resource findings and a total. Read the ability table even without findings: record viewing uses update access when a resource has no View page.

```shell
laravel halogen:doctor
```

## Fix what the doctor reports

### A relation's key with no index

Index the relation key with its columns at the index’s start. The lookup supports relation managers, filters, counts and cascades.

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

Back uniqueness with a unique index on the field alone, or tenant plus field for column ownership. Validation cannot serialize simultaneous saves. Review custom `unique_where` constraints yourself; the doctor skips them.

```text
`products.sku` is `.unique()` with no unique index on it alone, so two saves at once can both pass the check.
```

### A nullability mismatch

Match the model’s `Option` and the migration’s nullability. The doctor compares form-bound columns, preventing failed loads or inserts without a value.

```text
`orders.notes` is `NOT NULL`, but the model's field is an `Option`, so a save without a value fails.
```

```text
`orders.notes` allows `NULL`, but the model's field isn't an `Option`, so a record with none fails to load.
```

### A missing table or column

Run migrations on the model’s actual connection, then check model and migration names for disagreement.

```text
The table `orders` doesn't exist: run its migration.
```

```text
`orders.shipped_at` is missing, which the model reads.
```

### A large table searched or counted on every page

At 100,000 rows, review indexed search and count-free pagination. These are prompts: the doctor does not verify search indexes or account for every search mode and count cap.

```text
`customers.name` is searched in 250000 rows, each of which a search reads: give it a trigram or full-text index.
```

```text
`customers` holds 250000 rows, which each page of the list counts: `simple_paginate()` or `cursor_paginate()` skip the count.
```

### Whole records sent to the pages

Retain projection unless every serialized model column is safe for the page. Hidden schema fields do not remove attributes from a whole-record response.

```text
`without_projection` sends the pages whole records, every column a user may not see included.
```

### The panel's own findings

Repair the reported configuration or missing feature table, then inspect again with production settings. Storage inspection errors also count as findings.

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
| Missing activity log table | Run the [activity log](../resources/activity-log.md) migration. |
| Missing discussion messages table | Run the [discussions](../realtime/discussions.md) migration. |

## Stop a deploy on a problem

Ordinary mode returns zero despite findings; strict mode returns one when findings exist. Resource inspection errors can fail either mode. Run strict inspection with the production environment before routing traffic.

```shell
./halogen-shop halogen:doctor --strict
```

## Probe a release before it takes traffic

Enable `readiness_route()` for an unauthenticated probe. It returns `204` without findings and `503` with findings, without disclosing details. Inspection errors propagate.

The probe inspects tables, counts rows and writes/deletes a test file. It allows six requests per minute per address. Use it during release admission and keep frequent liveness checks on `/up`.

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

The doctor does not compare database column types, verify full-text or trigram indexes, or inspect unregistered model tables. It also cannot prove proxy trust, HTTPS, debug settings, worker operation or scheduling. Use the [production checklist](checklist.md) for infrastructure checks.

## See also

- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
- Testing: [Smoke-test every resource](../testing/smoke-tests.md)
- Reference: [Testing helpers and assertions](../testing/reference.md)
