---
title: Keep large tables fast
description: Reduce large-list query costs with indexes, capped counts, keyset pagination, indexed search and records loaded after the page.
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

A long order history can spend more time counting matches than fetching a page. Measure each part of the [list](index.md) before changing its indexes or navigation.

## Know where the time goes

Time the count and records queries separately. Include what loads after the rows: the query that counts every tab with a badge, the [counts of the header's actions](../actions/url-actions.md#open-a-list-from-its-header) and the [summaries](summaries.md) of every match. [Relationship columns](relationship-columns.md) and aggregates use subqueries or a separate query for the page when the list joins another table. They avoid a lookup per row.

Check the search plan too. A leading wildcard in a substring search prevents a B-tree prefix lookup. [Where a panel spends its time](../concepts/performance.md) covers measurement.

## Index what the list sorts and filters by

Match the index to the query. In the orders migration, `placed_at` supports a chronological list. The pair `(status, placed_at)` supports the same ordering within a status tab. Both indexes belong inside the `create` closure.

::include[../../../rust/examples/shop/database/migrations/0001_01_01_000006_create_orders_table.rs#tables/large-tables/1]{meta='title="database/migrations/0001_01_01_000006_create_orders_table.rs"'}

Check indexes on foreign keys and on the keys used to find related records. `halogen:doctor` reports missing foreign-key and sort indexes. On tables with at least 100,000 rows it flags searched columns and [names the index](../deployment/doctor.md#a-large-list-with-no-index-in-its-default-order) that the list's whole default order lacks, with the column of its tenant or parent first.

## Stop the count early

In the resource's `table` method, set a positive `Table::count_limit` when users rarely need the exact size of a broad result.

::include[../../../rust/examples/shop/docs/tables/src/large_tables.rs#tables/large-tables/2]

The count stops after 10,001 matches. Beyond 10,000 the footer shows **10000+** with **Previous** and **Next**. Tab badges use the same cap. A narrower result keeps its exact count. To skip counting, use [simple pages](pagination.md#page-without-a-count) and omit tab counts.

## Page by keyset

Index the stored sort keys and read after the last values on each page. For the orders list, import `SortDirection` from `halogen::table` and use `Order::placed_at` in descending order.

::include[../../../rust/examples/shop/docs/tables/src/large_tables.rs#tables/large-tables/3]

`Table::cursor_paginate` and `infinite_scroll` require non-null sort and group values. Boot rejects count sorts, named sorts and full-text relevance. Streamed exports also use keyset paging. They break ties by record key and read related sort values with each batch.

## Search through an index

For PostgreSQL, make the customer's email searchable and select `SearchMode::Trigram`. Create the matching [trigram index](search.md#trigram) so the database can use it for substrings.

::include[../../../rust/examples/shop/docs/tables/src/large_tables.rs#tables/large-tables/4]

Choose `FullText` for indexed words, with a [stored search vector](search.md#fulltext) when a search matches many long texts on PostgreSQL, or `Engine` for an indexed model. The engine supplies at most 1,000 keys before scope and filters apply. A related search switches to a subquery beyond 1,000 foreign keys.

## Show the list before its records

If a filtered count still delays the page, call `Table::lazy_loaded`. This customer table combines a searchable email column with a capped count.

::include[../../../rust/examples/shop/docs/tables/src/large_tables.rs#tables/large-tables/5]

The first response draws the header, widgets, tabs, filters and table frame. Row placeholders announce **Loading customers…**. One Inertia partial reload brings in `records`, `can` and `query` along with row URLs, actions, versions, groups, the page's summaries and filter indicators. The tabs' counts and the summaries of every match load in requests of their own.

Subsequent searches, sorts and page changes reload the rows as usual. Guest lists can defer records too. Table widgets already load rows with their own data.

Infinite scrolling appends records, so combining it with deferred loading fails boot.

```text
CustomerResource can't load its records after its page and scroll infinitely, which appends each page's records to those it holds: remove `lazy_loaded()` or `infinite_scroll()`
```

A relation manager already waits for its tab to open.

```text
ItemsRelationManager can't load its records after its tab: a relation manager's tab loads them as it opens. Remove `lazy_loaded()`
```

Use `load_table().await` after `assert_halogen()` to follow the browser's reload before checking a customer ID. The test imports the application's `CustomerResource` and acts as an admin.

::include[../../../rust/examples/shop/docs/tables/tests/samples/large_tables.rs#tables/large-tables/8]{meta='title="tests/customers.rs"'}

If the initial response already contains the rows, `load_table` returns it unchanged. To test deferral itself, check that the first response omits `records` before loading the table.

## Ask for less on each visit

Page changes reuse the schema and navigation. Polling refreshes records. On infinite lists a cell write reloads the affected row. Lazy computed columns request missing values for visible rows, and relationship filters fetch their choices separately. Each record callback runs per returned row, so check its cost at the largest page size.

## See also

- Explanation: [Where a panel spends its time](../concepts/performance.md)
- How-to: [Paginate and count](pagination.md)
- How-to: [Search a table](search.md)
- How-to: [Set content widths and navigation layout](../panels/layout.md)
- Testing: [Test tables](../testing/tables.md)
