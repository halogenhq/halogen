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

Time the count and records queries separately. Include what loads after the rows: the query that counts every tab with a badge, the [counts of the header's actions](../actions/url-actions.md#open-a-list-from-its-header) and the [summaries](summaries.md) of every match. [Relationship columns](relationship-columns.md) and aggregates read through subqueries or one more query for the page. They avoid a lookup per row.

Check each query's plan too. [Where a panel spends its time](../concepts/performance.md) covers measurement. An index in the list's order lets a page read its own rows alone. These parts read every match, or every row before the page, so they grow with the table:

| Part of the list | What it reads | What bounds it |
|---|---|---|
| An exact count | Every match, in the index alone when one holds the filtered columns | A [count that stops early](#stop-the-count-early) |
| A sort by a related record's column | The key of every match with its related value, then sorts them | An index on the filtered columns, then the [foreign key and the key](#sorts-by-a-related-record), or a copy of the value in the list's own table, with an index |
| A summary of every match | The summed value of every match | An index on the filtered columns, then the summed one |
| A count of records that a [parent's tenant](../tenancy/ownership.md) owns | The parent of every match | The tenant's key on the records themselves |
| A page far into the list | Every row before it | [Keyset pages](#page-by-keyset) |

MySQL and MariaDB pay the most for them. Their secondary indexes lead to a record by its key, one lookup at a time, so give InnoDB a buffer pool that holds the tables you list.

## Index what the list sorts and filters by

Match the index to the query. In the orders migration, `placed_at` supports a chronological list. The pair `("status", "placed_at")` supports the same ordering within a status tab. Both indexes belong inside the `schema.Create` function.

::include[../../../go/examples/shop/database/migrations/migrations.go#tables/large-tables/1]{meta='title="database/migrations/migrations.go"'}

Check indexes on foreign keys and on the keys used to find related records. `halogen:doctor` reports missing foreign-key and sort indexes. On tables with at least 100,000 rows it flags searched columns and [names the index](../deployment/doctor.md#a-large-list-with-no-index-in-its-default-order) that the list's whole default order lacks, with the column of its tenant or parent first.

### Sorts by a related record

No index holds an order by another table's column, so the database joins and sorts every match. Halogen sorts their keys alone, then reads the page's records by key. Give that sort an index that holds all it reads of your table: the columns that the list always filters by, the foreign key, then the key.

For the orders of a store, sorted by their customer:

```sql
CREATE INDEX orders_customer ON orders (store_id, customer_id, id);
```

Over a million posts sorted by their author's name, such an index took the query of The Forge from 187 ms to 90 ms on PostgreSQL, from 2.09 s to 367 ms on MySQL and from 1.91 s to 620 ms on MariaDB. A filter on a column outside the index reads the records again. Where that isn't enough, keep a copy of the value in the list's own table.

### Filters that keep half of the records

InnoDB can estimate that a value which half of the rows share is in all of them. The list's order and the same order behind a filter then cost the same, and MySQL or MariaDB may walk the first, past every record that the filter leaves out.

For orders of a store that users filter by `paid`, give both indexes the same columns and create the filter's first:

```sql
CREATE INDEX orders_paid_order ON orders (store_id, paid, placed_at DESC, id DESC);
CREATE INDEX orders_order ON orders (store_id, placed_at DESC, id DESC, paid);
```

For a page, the database takes the first of two indexes that cost the same. The second one's last column lets it check the filter in the index, before it reads a record.

MySQL also costs an index by the lengths that its columns declare. Give a status its own, such as `Length(20)`, since an index on the default 255 characters can lose to reading the records.

## Stop the count early

In the resource's `Table` function, set a positive `CountLimit` when users rarely need the exact size of a broad result.

::include[../../../go/examples/shop/docs/tables/large-tables/admin/customers.go#tables/large-tables/2]{meta='title="admin/customers.go"'}

The count stops after 10,001 matches. Beyond 10,000 the footer shows **10000+** with **Previous** and **Next**. Tab badges use the same cap. A narrower result keeps its exact count. To skip counting, use [simple pages](pagination.md#page-without-a-count) and omit tab counts.

## Page by keyset

Index the stored sort keys and read after the last values on each page. The orders list sorts by `PlacedAt`, newest first.

::include[../../../go/examples/shop/docs/tables/large-tables/admin/orders.go#tables/large-tables/3]{meta='title="admin/orders.go"'}

`CursorPaginate` and `InfiniteScroll` require non-null sort and group values. A related record's column sorts when neither it nor the foreign key may hold NULL. Boot rejects count sorts, named sorts and full-text relevance.

## Search through an index

For PostgreSQL, make the customer's email searchable and select `schema.SearchModeTrigram`. Create the matching [trigram index](search.md#trigram) so the database can use it for substrings. A leading wildcard keeps a B-tree index out of any other substring search.

::include[../../../go/examples/shop/docs/tables/large-tables/admin/customers.go#tables/large-tables/4]{meta='title="admin/customers.go"'}

Choose `schema.SearchModeFullText` for indexed words, with a [stored search vector](search.md#fulltext) when a search matches many long texts on PostgreSQL, or `schema.SearchModeEngine` for an indexed model. The engine supplies at most 1,000 keys before scope and filters apply. In a full-text search, a related record's column switches to a subquery beyond 1,000 foreign keys.

## Show the list before its records

If a filtered count still delays the page, call `LazyLoaded` on the table. This customer table combines a searchable email column with a capped count.

::include[../../../go/examples/shop/docs/tables/large-tables/admin/customers.go#tables/large-tables/5]{meta='title="admin/customers.go"'}

The first response draws the header, widgets, tabs, filters and table frame. Row placeholders announce **Loading customers…**. One Inertia partial reload brings in `records`, `can` and `query` along with row URLs, actions, versions, groups, the page's summaries and filter indicators. The tabs' counts and the summaries of every match load in requests of their own.

Subsequent searches, sorts and page changes reload the rows as usual. Guest lists can defer records too. Table widgets already load rows with their own data. An `Eager` [widget](../widgets/write-a-widget.md) holds its page back until its queries finish, so keep that option for figures that stay cheap as the table grows.

Infinite scrolling appends records, so combining it with deferred loading fails boot.

```text
halogen: the admin panel's customers resource: its table: InfiniteScroll needs cursor pages loaded with the list: remove LazyLoaded or SimplePaginate
```

A relation manager already waits for its tab to open.

```text
halogen: the admin panel's orders resource's items relation manager: its table can't load its records after its tab: a relation manager's tab loads them as it opens. Remove LazyLoaded()
```

Pass the response through `halogentest.LoadTable` to follow the browser's reload before checking a customer's ID. The test searches for the customer by name and acts as an admin.

::include[../../../go/examples/shop/docs/tables/large-tables/tests/customers_test.go#tables/large-tables/8]{meta='title="tests/customers_test.go"'}

If the initial response already contains the rows, `LoadTable` returns it unchanged. To test deferral itself, check with `AssertPropMissing("records")` that the first response omits them before loading the table.

## Ask for less on each visit

Page changes reuse the schema and navigation. Polling refreshes records. On infinite lists a cell write reloads the affected row. [Lazy computed columns](relationship-columns.md#lazy) request missing values for visible rows, and relationship filters fetch their choices separately. Each record function runs per returned row, so check its cost at the largest page size.

An export doesn't page. It reads the keys of its records in the list's order, then the records in batches of 500.

## See also

- Explanation: [Where a panel spends its time](../concepts/performance.md)
- How-to: [Paginate and count](pagination.md)
- How-to: [Search a table](search.md)
- How-to: [Set content widths and navigation layout](../panels/layout.md)
- Testing: [Test tables](../testing/tables.md)
