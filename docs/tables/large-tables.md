---
title: Keep large tables fast
description: Index common queries, limit counts, page by cursor and let users see the list while its records load.
type: how-to
related:
  - tables/search
  - deployment/doctor
  - concepts/performance
  - testing/tables
prerequisites:
  - concepts/performance
filament: Large tables
---

An order history can take longer to count than to display. Time the count and the query for the first page separately. Check the queries for [tab badges](saved-views.md#tabs) and [summaries of all records](grouping.md#summaries-of-the-page-and-of-all-records) too. They can still read every match when the page shows only ten orders.

## Index what the list sorts and filters by

Compare the query plans for all orders and for a single status tab. Both lists show the most recent orders first. Shop indexes `placed_at` for the full list. The second index starts with `status` so the database can find the orders in one tab and read them in date order.

::include[../../rust/examples/shop/database/migrations/0001_01_01_000006_create_orders_table.rs#tables/large-tables/1]{meta='title="database/migrations/0001_01_01_000006_create_orders_table.rs"'}

::include[../../go/examples/shop/database/migrations/migrations.go#tables/large-tables/1]{meta='title="database/migrations/migrations.go"'}

Run [`halogen:doctor`](../rust/deployment/doctor.md#a-large-list-with-no-index-in-its-default-order) to check the default order on a large table. Include the tenant or parent key first when the list always filters by it.

## Stop the count early

If staff need an exact count only after they narrow a search, set :rust[`Table::count_limit`]:go[`CountLimit`] on a table with numbered pages.

::include[../../rust/examples/shop/docs/tables/src/large_tables.rs#tables/large-tables/2]

::include[../../go/examples/shop/docs/tables/large-tables/admin/customers.go#tables/large-tables/2]{meta='title="admin/customers.go"'}

The count reads up to 10,001 matching keys. Up to 10,000 matches, users see the exact total. Beyond that, the footer shows a lower bound and offers **Previous** and **Next** without a link to the last page. The same limit applies to tab badges.

To skip counting altogether, use [simple pagination](search.md#pagination) and omit the badges.

## Page by keyset

Even without a count, a page far into the order history can be slow if the database skips every earlier row. Use :rust[`Table::cursor_paginate`]:go[`CursorPaginate`] to resume after the last order on the preceding page.

::include[../../rust/examples/shop/docs/tables/src/large_tables.rs#tables/large-tables/3]

::include[../../go/examples/shop/docs/tables/large-tables/admin/orders.go#tables/large-tables/3]{meta='title="admin/orders.go"'}

Index the sort columns and the key that breaks ties. Choose [sort and group values](search.md#keep-a-cursor-stable) that can’t be null.

## Search through an index

To find a customer by part of an email address on PostgreSQL, create a [trigram index](search.md#trigram) on the text the search compares.

::include[../../rust/examples/shop/docs/tables/src/large_tables.rs#tables/large-tables/4]

::include[../../go/examples/shop/docs/tables/large-tables/admin/customers.go#tables/large-tables/4]{meta='title="admin/customers.go"'}

For searches by word, use a [full-text index](search.md#fulltext). On PostgreSQL, a stored search vector saves parsing long descriptions again to rank matches.

## Show the list before its records

If the first query still takes time, call :rust[`Table::lazy_loaded`]:go[`LazyLoaded`]. Staff can see the header and filters while an Inertia partial reload fetches the rows.

::include[../../rust/examples/shop/docs/tables/src/large_tables.rs#tables/large-tables/5]

::include[../../go/examples/shop/docs/tables/large-tables/admin/customers.go#tables/large-tables/5]{meta='title="admin/customers.go"'}

Halogen rejects this option on an infinite list or a relation manager. A relation manager already waits for its tab to open. If only one calculation is slow, [defer that column](relationship-columns.md#lazy) instead.

In a test, :rust[`load_table().await`]:go[`halogentest.LoadTable`] follows the reload when needed. To verify that the table deferred its rows, also check that the first response omits `records`.

::include[../../rust/examples/shop/docs/tables/tests/samples/large_tables.rs#tables/large-tables/8]{meta='title="tests/customers.rs"'}

::include[../../go/examples/shop/docs/tables/large-tables/tests/customers_test.go#tables/large-tables/8]{meta='title="tests/customers_test.go"'}

## See also

- [Where a panel spends its time](../rust/concepts/performance.md)
- [Search, sort and pagination](search.md)
- [Test tables](../rust/testing/tables.md)
