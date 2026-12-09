---
title: Keep large tables fast
description: Keep a list fast at a million rows with the right indexes, a count that stops early, keyset pages and a search mode that reads an index.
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

Keep the orders and customers lists answering in milliseconds once the shop has a million of each, by giving the database an index for every query the list runs and by asking it for less.

Before you start: a list that works at its current size, as in [Tables](index.md), and [Performance](../core-concepts/performance.md) for what a request costs.

## Know where the time goes

A list's request runs a handful of queries: the page of records, its count, the related records of its relationship columns and aggregates, one query each, never one per row, and a count for each tab with a badge. At ten thousand rows each takes a few milliseconds on any engine. At a million, two of them grow with the table unless you change them:

- **The count.** Halogen's benchmark over The Forge's posts counted a million rows in 8 ms on SQLite, 39–65 ms on MySQL and PostgreSQL, and 654 ms on MariaDB, on every visit that needs the total.
- **A contains search.** `LIKE '%term%'` can't use a B-tree index, so the same benchmark's search read every row, 0.24–0.94 s at a million.

Everything else, a sorted page, a filter, an edit page, stays near a millisecond when its columns are indexed. [Performance](../core-concepts/performance.md) has the benchmark's figures and how to run it.

## Index what the list sorts and filters by

Give every column that the list sorts by, filters by or orders by default an index, in the order the query uses them. Shop's orders open newest first and filter by status, so their migration indexes both:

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

The index on `placed_at` serves the default sort, and `(status, placed_at)` serves a status tab or filter sorted by date. Index the foreign keys too: a relationship column searches through the foreign key, and a count or sum joins through it.

`halogen:doctor` compares each resource with its table and flags unindexed foreign keys, sort columns and search columns, a searched column only on a table of 100,000 rows or more. Run it before a release, as [Check a release with halogen:doctor](../production/doctor.md) shows.

## Stop the count early

A list that users search and filter, rather than read to its end, doesn't need an exact total of a million. `count_limit` counts at most that many records, reading at most one more key on every engine, and shows "10000+" past it:

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Customer>) -> Table<Customer> {
table.count_limit(10_000)
# }
# fn main() {}
```

A search or a filter that narrows the list below the limit shows its exact total again. The pager carries the total from page to page, as `total=…` in its URL, so turning pages never counts again, and the last pages read the list from its far end, so they load as fast as the first.

A feed read from the top needs no count at all: `simple_paginate()` reads one record more than the page instead. [Paginate and count](pagination.md#choose-how-the-list-counts) compares the modes.

A tab with `badge_count()` runs one count of its own after the list loads. On a very large table, keep badges to the tabs whose number the team acts on, such as **Pending**, and leave them off **All** and **Delivered**.

## Page by keyset

`cursor_paginate()` and `infinite_scroll()` page after the last row's sort values rather than an offset, so the thousandth page loads as fast as the first, and they never count. The same benchmark's cursor-paged list answered its first page in about a millisecond at a million rows as at ten thousand.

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

A cursor can't hold `NULL`, a count or a full-text relevance, so a cursor table sorts and groups only by columns that never hold `NULL`, and the boot refuses any other. An index on the sorted columns, here `placed_at`, makes each page an index range scan. A streamed export pages the same way, by keyset on the list's sort and the record's key.

## Search through an index

The default `Contains` search reads every row. Pick the mode that matches how people search the list:

- `SearchMode::Trigram` finds part of a word, such as part of an email address, through a `gin_trgm_ops` index on PostgreSQL;
- `SearchMode::FullText` finds words in long text, such as product descriptions, through each engine's full-text index, FTS5 on SQLite, most relevant first;
- `SearchMode::Engine` hands the search to the model's search engine, and keeps at most 1,000 of its keys within the list's scope.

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

A relationship column searches the related table first, reads up to 1,000 matching keys and looks them up through the foreign key's index. A term that parses as a key, such as an order number typed into the box, matches through the key's own index. [Search a table](search.md#choose-a-search-mode) has each mode's migration.

## Ask for less on each visit

Halogen already trims what each request does, with no code of yours:

- A partial reload computes only the props it asks for: turning a page reloads the records, not the navigation or the schema, which the browser keeps.
- A relationship filter's options load apart from the list, and a filter over more than 50 related records searches them rather than listing them all.
- A cell's write reloads its own row, and polling refreshes only the records.

What you control is how much each row costs: `exists`, `sum` and `avg` columns each add one aggregate query per page, and closures such as `color_using` run on the server for each row of the page. Keep them to what the team reads.

## See also

- Guide: [Paginate and count](pagination.md)
- Guide: [Search a table](search.md)
- Guide: [Check a release with halogen:doctor](../production/doctor.md)
- Concept: [Performance](../core-concepts/performance.md)
