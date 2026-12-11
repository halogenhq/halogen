---
title: Keep large tables fast
description: Reduce large-list query costs with indexes, capped counts, keyset pagination and indexed search.
type: how-to
related:
  - tables/pagination
  - tables/search
  - deployment/doctor
  - concepts/performance
  - deployment/performance
prerequisites:
  - concepts/performance
filament: Large tables
---

Bound the work a list performs as the catalog and order history grow.

Before you start, declare a resource and its typed table as described in [Tables, queries and filters](index.md).

## Know where the time goes

Measure the records query and its count separately. Relationship values and aggregates add batched reads rather than queries per row. Counted tabs add deferred queries of their own. Contains matching with a leading wildcard cannot use a B-tree prefix lookup. [Performance](../concepts/performance.md) gives the measurement procedure.

## Index what the list sorts and filters by

Create indexes for default sorts, frequent filters and foreign-key lookups. Match composite-index order to the query’s restrictions and sort. An index on `(status, placed_at)` supports a status queue ordered by placement.

Run `halogen:doctor` for unindexed foreign keys and sort columns. It also flags searched columns on tables with at least 100,000 rows.

```rust,standalone_crate {title="database/migrations/0001_01_01_000006_create_orders_table.rs"}
use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("orders", |table| {
            table.id();
            table.foreign_id("customer_id").constrained();
            table.string("number").length(20).unique();
            table.string("status").default("pending");
            table.decimal("total", 10, 2);
            table.string("shipping_country").length(100);
            table.text("notes").nullable();
            table.timestamp("placed_at");
            table.timestamp("shipped_at").nullable();
            table.timestamps();

            // The list, newest first on each status's tab, and the dashboard's days.
            table.index(["placed_at"]);
            table.index(["status", "placed_at"]);
        })
        .await
}
# fn main() {}
```

## Stop the count early

Set a positive `count_limit` for users who search for subsets. The query reads at most one match beyond the cap; narrower results retain exact totals. Choose simple pagination if no total is useful. Avoid counted tabs whose figures do not help the team, because each adds a count query.

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Customer>) -> Table<Customer> {
table.count_limit(10_000)
# }
# fn main() {}
```

## Page by keyset

Choose `cursor_paginate()` or `infinite_scroll()` to read after stored sort values. Index those columns. Sort and group values must be non-null; counts, named sort methods and full-text relevance fail the boot check. Streamed exports also use keyset reads with a record-key tie-breaker.

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Order>) -> Table<Order> {
table
    .cursor_paginate()
    .default_sort(Order::placed_at, SortDirection::Desc)
# }
# fn main() {}
```

## Search through an index

Choose Trigram for PostgreSQL substring indexes, FullText for indexed words, or Engine for an indexed model. Engine results are limited to 1,000 keys before resource scope and filters apply. Related search can use up to 1,000 foreign keys before falling back to a subquery. [Search a table](search.md) supplies matching index examples.

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Customer>) -> Table<Customer> {
table
    .columns((TextColumn::new(Customer::email).searchable(),))
    .search_mode(SearchMode::Trigram)
# }
# fn main() {}
```

## Ask for less on each visit

Use the list’s partial reloads so page turns retain schema and navigation. Cell writes reload their row; polling refreshes records. Relationship filter choices load separately. Each record-dependent closure still runs per returned row, so avoid decorations the team does not use.

## See also

- Reference: [Column basics](column-basics.md)
- How-to: [Search a table](search.md)
- Explanation: [Policies and record scopes](../concepts/authorization.md)
- Testing: [Test tables](../testing/tables.md)
