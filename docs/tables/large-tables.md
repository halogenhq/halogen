---
title: Keep large tables fast
description: Reduce large-list query costs with indexes, capped counts, keyset pagination and indexed search.
type: how-to
related:
  - tables/pagination
  - tables/search
  - production/doctor
  - core-concepts/performance
  - production/performance
prerequisites:
  - core-concepts/performance
filament: Large tables
---

Reduce work on large resource lists with indexes, bounded counts, cursor pagination and indexed search.

Before you start: declare a working list as described in [Tables](index.md), and read [Performance](../core-concepts/performance.md) for the request's query costs.

## Know where the time goes

A list reads its records and, when needed, a count. Relationship values and aggregates add batched queries rather than a query per row. Counted tabs add deferred counts of their own.

Exact counts and contains searches grow with the result set. A B-tree index cannot serve `LIKE '%term%'` as an indexed prefix lookup. Use the repository's benchmark procedure in [Performance](../core-concepts/performance.md) to measure those costs on your data and database.

## Index what the list sorts and filters by

Index the columns used by default sorts, user sorts and filters. Match composite indexes to the query's column order:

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

An index on `placed_at` supports the orders' default sort. `(status, placed_at)` supports a status restriction followed by that sort. Index foreign keys used by relationship lookups and aggregates too.

Run [Check a release with halogen:doctor](../production/doctor.md). It reports unindexed foreign keys and sort columns, and flags searched columns on tables with at least 100,000 rows.

## Stop the count early

Cap counts when users search for a subset rather than navigate the entire collection:

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Customer>) -> Table<Customer> {
table.count_limit(10_000)
# }
# fn main() {}
```

A limit of 10,000 reads at most one additional match to detect overflow, then displays "10000+". Narrower results retain exact totals. Page links carry totals for reuse; the server can recount when needed and can read late exact pages backward to reduce their offset.

For a feed without a total, choose `simple_paginate()`. [Paginate and count](pagination.md#choose-how-the-list-counts) compares the modes.

Use `badge_count()` only on tabs whose totals help the team act. Each badge still needs its own deferred count query.

## Page by keyset

Use `cursor_paginate()` or `infinite_scroll()` to read after sort values instead of skipping preceding rows:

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

Cursor tables cannot sort by nulls, counts, custom sort methods or full-text relevance. Their group columns must also be non-null. The boot check rejects incompatible declarations. Index the sort columns to support range reads. Streamed exports also use keyset reads over the list sort and record key.

## Search through an index

Choose a search mode for the kind of match users need:

- `Trigram` supports substring matches through PostgreSQL's `gin_trgm_ops` index.
- `FullText` finds words through the database's full-text index, using FTS5 on SQLite.
- `Engine` uses the model's search engine and limits the list to at most 1,000 returned keys within its scope.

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

Relationship search can read up to 1,000 matching related keys and look them up through the foreign key index; broader matches use a subquery. A search term that parses as a key can use equality on that key. [Search a table](search.md#choose-a-search-mode) provides the index migrations.

## Ask for less on each visit

Partial reloads compute the requested props. Page turns can retain the navigation and schema, cell writes reload their row, and polling refreshes records. Relationship filter options load separately, with server search above 50 matches.

Limit costly row decorations to those the team uses. Each `exists`, `sum` or `avg` column adds an aggregate query per page, and per-record closures execute for every returned row.

## See also

- Guide: [Paginate and count](pagination.md)
- Guide: [Search a table](search.md)
- Guide: [Check a release with halogen:doctor](../production/doctor.md)
- Concept: [Performance](../core-concepts/performance.md)
