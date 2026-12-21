---
title: Keep large tables fast
description: Cut the query costs of a large list with indexes, capped counts, keyset pages, indexed search and records loaded after the page.
type: how-to
related:
  - tables/search
  - tables/search
  - deployment/doctor
  - concepts/performance
  - deployment/performance
prerequisites:
  - concepts/performance
filament: Large tables
---

A long order history can spend more time counting its matches than reading a page of them. Measure each query of the [list](../../tables/index.md) before you change its indexes or how it pages.

## Know where the time goes

Time the count and the page's records apart. Then add what loads after the rows: the count of each tab with a badge, the [counts of the header's actions](../actions/url-actions.md#open-a-list-from-its-header) and the [summaries](../../tables/grouping.md) of every match. [Relationship columns](../../tables/relationship-columns.md) and aggregates read through a subquery or one more query for the page, never a query per row.

Read each query's plan too, as [where a panel spends its time](../concepts/performance.md) shows. An index in the list's order lets a page read its own rows alone. These parts read every match, or every row before the page, so they grow with the table:

| Part of the list | What it reads | What bounds it |
|---|---|---|
| An exact count | Every match, in the index alone when one holds the filtered columns | A [count that stops early](#stop-the-count-early) |
| A sort by a related record's column | The key of every match with its related value, which it then sorts | An index on the filtered columns, then the [foreign key and the key](#sorts-by-a-related-record), or a copy of the value in the list's own table, with an index |
| A summary of every match | The summed value of every match | An index on the filtered columns, then the summed one |
| A count of records that a [parent's tenant](../../users-and-access/tenancy.md#ownership) owns | The parent of every match | The tenant's key on the records themselves |
| A page far into the list | Every row before it | [Keyset pages](#page-by-keyset) |

MySQL and MariaDB pay the most for them. Their secondary indexes lead to a record by its key, one lookup at a time, so give InnoDB a buffer pool that holds the tables you list.

## Index what the list sorts and filters by

Match each index to a query. In the orders migration, `placed_at` serves the list in placement order, and `("status", "placed_at")` serves the same order within a status tab. Both indexes go in the `schema.Create` function.

::include[../../../go/examples/shop/database/migrations/migrations.go#tables/large-tables/1]{meta='title="database/migrations/migrations.go"'}

Index the foreign keys, and the keys that find related records. `halogen:doctor` reports a relation's key and a sort without an index. From 100,000 rows it also flags searched columns and [names the index](../deployment/doctor.md#a-large-list-with-no-index-in-its-default-order) that the list's whole default order lacks, with the tenant's or the parent's column first.

### Sorts by a related record

No index holds an order by another table's column, so the database joins and sorts every match. Halogen sorts their keys alone, then reads the page's records by key. Give that sort an index that holds all it reads of your table: the columns that the list always filters by, the foreign key, then the key.

For the orders of a store, sorted by their customer:

```sql
CREATE INDEX orders_customer ON orders (store_id, customer_id, id);
```

Over a million posts sorted by their author's name, such an index took The Forge's query from 187 ms to 90 ms on PostgreSQL, from 2.09 s to 367 ms on MySQL and from 1.91 s to 620 ms on MariaDB. A filter on a column outside the index reads the records again. Where that is still too slow, keep a copy of the value in the list's own table.

### Filters that keep half of the records

InnoDB can estimate that a value which half of the rows share is in all of them. The list's order and the same order behind a filter then cost the same, and MySQL or MariaDB may walk the first, past every record that the filter leaves out.

For the orders of a store that users filter by `paid`, give both indexes the same columns, and create the filter's first:

```sql
CREATE INDEX orders_paid_order ON orders (store_id, paid, placed_at DESC, id DESC);
CREATE INDEX orders_order ON orders (store_id, placed_at DESC, id DESC, paid);
```

Of two indexes that cost the same, the database takes the first. The second one's last column lets it check the filter in the index, before it reads a record.

MySQL also costs an index by the lengths that its columns declare. Give a status its own length, such as `Length(20)`, since an index over the default 255 characters can lose to reading the records.

## Stop the count early

In the resource's `Table` function, set `CountLimit` when users rarely need the exact size of a broad result. The boot refuses a limit below 1.

::include[../../../go/examples/shop/docs/tables/large-tables/admin/customers.go#tables/large-tables/2]{meta='title="admin/customers.go"'}

The count reads at most 10,001 matches. Past 10,000, the footer shows **10000+** with **Previous** and **Next**, and no last page. The tab badges stop at the same limit. A narrower result keeps its exact count. To skip the count, use [simple pages](../../tables/search.md#page-without-a-count) and leave out the tab badges.

## Page by keyset

Index the sort's columns, and read each page after the last values of the one before. The orders list pages by `PlacedAt`, newest first.

::include[../../../go/examples/shop/docs/tables/large-tables/admin/orders.go#tables/large-tables/3]{meta='title="admin/orders.go"'}

`CursorPaginate` and `InfiniteScroll` need sort and group values that are never null. The boot refuses a sort by a count, a named sort and a full-text search's relevance on such a list.

## Search through an index

On PostgreSQL, make the customer's email searchable with `schema.SearchModeTrigram`. Create the matching [trigram index](../../tables/search.md#trigram), which the database uses for any part of a value. A B-tree index can't serve a search with a leading wildcard.

::include[../../../go/examples/shop/docs/tables/large-tables/admin/customers.go#tables/large-tables/4]{meta='title="admin/customers.go"'}

Choose `schema.SearchModeFullText` for indexed words, with a [stored search vector](../../tables/search.md#fulltext) when a search matches many long texts on PostgreSQL, or `schema.SearchModeEngine` for a model in a search engine. The engine hands the list at most 1,000 keys, before the scope and the filters apply. A search of a column of a `belongs_to` relationship's record reads the related keys first, in every mode, and filters through a subquery past 1,000 of them. Through any other relationship, a subquery finds the records.

## Show the list before its records

When a filtered count still holds the page back, call `LazyLoaded` on the table. This customer table pairs a searchable email column with a capped count.

::include[../../../go/examples/shop/docs/tables/large-tables/admin/customers.go#tables/large-tables/5]{meta='title="admin/customers.go"'}

The first response draws the header, the widgets, the tabs, the filters and the table's frame. Placeholder rows announce **Loading customers…**. One Inertia partial reload brings `records`, `can` and `query`, with the rows' URLs, actions and versions, the groups, the page's summaries and the filter indicators. The tabs' counts and the summaries of every match load in requests of their own.

Later searches, sorts and pages reload the rows as usual. Guest lists can load their records after the page too. A table widget loads its rows with its own data either way. An `Eager` [widget](../../widgets/write-a-widget.md) holds its page back until its queries finish, so keep that option for figures that stay cheap as the table grows.

Infinite scrolling appends each page's records to those above, so the boot refuses it beside `LazyLoaded`:

```text
halogen: the admin panel's customers resource: its table: InfiniteScroll needs cursor pages loaded with the list: remove LazyLoaded or SimplePaginate
```

A relation manager already waits for its tab to open:

```text
halogen: the admin panel's orders resource's items relation manager: its table can't load its records after its tab: a relation manager's tab loads them as it opens. Remove LazyLoaded()
```

In a test, `halogentest.LoadTable` follows the browser's partial reload before the assertions. This one searches for the customer by name, as an admin.

::include[../../../go/examples/shop/docs/tables/large-tables/tests/customers_test.go#tables/large-tables/8]{meta='title="tests/customers_test.go"'}

When the first response holds the rows already, `LoadTable` returns it unchanged. To test the deferral itself, call `AssertPropMissing("records")` on the first response before you load the table.

## Ask for less on each visit

A change of page reuses the schema and the navigation. Polling refreshes the records. On an infinite list, a cell's write reloads its own row. [Lazy computed columns](../../tables/relationship-columns.md#lazy) ask for the visible rows' values after the rows, and relationship filters fetch their choices apart. Each record function runs once per row, so check its cost at the largest page size.

An export doesn't page. It reads the keys of its records in the list's order, then the records in batches of 500.

## See also

- Explanation: [Where a panel spends its time](../concepts/performance.md)
- How-to: [Paginate and count](../../tables/search.md)
- How-to: [Search a table](../../tables/search.md)
- How-to: [Set content widths and navigation layout](../../panels/branding.md#layout)
- Testing: [Test tables](../testing/tables.md)
