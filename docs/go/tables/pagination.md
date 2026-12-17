---
title: Paginate and count
description: Choose page sizes and decide whether a list needs an exact count, a capped count, cursors or continuous scrolling.
type: how-to
related:
  - tables/large-tables
  - tables/sort
  - actions/bulk-actions
  - testing/tables
prerequisites:
  - tables
filament: paginated
---

Choose numbered pages when staff need a total or jump to a page. Use simple pages to skip the count, or a cursor to work through a long [resource list](index.md) in order.

## Pick the page sizes

In the orders resource's `Table`, `Paginated` offers 25, 50 and 100 orders a page, and `DefaultPaginationPageOption` opens the list at 50. `ExtremePaginationLinks()` adds first and last page buttons when the list knows both ends. A narrow footer keeps **Previous** and **Next**.

::include[../../../go/examples/shop/docs/tables/pagination/admin/tables.go#tables/pagination/1]{meta='title="admin/orders.go"'}

Without `Paginated`, a list offers 10, 25, 50 and 100. The first size is the default unless `DefaultPaginationPageOption` picks another of the sizes, and a default outside them fails the boot. A `per_page` in the URL that the table doesn't offer falls back to the default.

`MaxSelectableRecords` caps a page at 1,000 records by default, and a larger size fails the boot. `AllPaginationPageOption()` adds **All**, within that cap, and keeps the later batches reachable.

## Choose how the list counts

A numbered list counts its matches exactly, beside the first page's records. The exact total lets staff jump to the end, or select every match within the [selection limit](../actions/bulk-actions.md#how-a-bulk-run-goes). A link to another page carries the list's `total`, so that page reads its records alone.

The list reads the pages of its second half from the end, which keeps the last pages as fast as the first. It counts again for those, and when the rows contradict the total. An order by a count, a function, a group's labels or a [search's relevance](search.md#fulltext) reads from the start alone.

To bound that work, cap the count. To skip it, choose simple or cursor pages. [Keep large tables fast](large-tables.md) weighs the choice for a list of many records.

## Count up to a limit

`CountLimit(10_000)` on the customers' table reads up to 10,001 matches. Above the limit, the footer shows **10000+** and offers **Previous** and **Next**. Narrowing the search to 10,000 matches or fewer restores the exact total and the page links.

::include[../../../go/examples/shop/docs/tables/pagination/admin/tables.go#tables/pagination/2]{meta='title="admin/customers.go"'}

The limit is positive. A limit on simple or cursor pages, infinite scrolling included, fails the boot.

## Page without a count

`SimplePaginate()` offsets the query by the page number, and reads one extra order to tell whether another page follows. The footer reaches the first page, and the last page stays unknown.

::include[../../../go/examples/shop/docs/tables/pagination/admin/tables.go#tables/pagination/3]{meta='title="admin/orders.go"'}

## Page by cursor

For a long order history, `CursorPaginate()` reads before or after the sort values in `cursor`, starting here at the latest placement time. The database starts at those values without skipping every earlier row, and staff move in either direction.

::include[../../../go/examples/shop/docs/tables/pagination/admin/tables.go#tables/pagination/4]{meta='title="admin/orders.go"'}

Sort and group by columns that are never null, in the default sort's levels too. A related record's column sorts when neither it nor the foreign key may hold NULL, and the page reads its records' keys through the join. A sort by a count or a named sort fails the boot, and so does a full-text search, which orders by relevance.

## Scroll without a pager

`InfiniteScroll()` keeps the same placement order and appends the next cursor page as staff reach the end of the loaded rows.

::include[../../../go/examples/shop/docs/tables/pagination/admin/tables.go#tables/pagination/5]{meta='title="admin/orders.go"'}

A selection spans the loaded pages. Changing the search, a filter, the sort, a group or the tab starts the list over. The URL keeps the starting cursor, so a reload resumes there, and an [editable cell](editable-cells.md#what-the-user-sees) reloads its own row after a save.

Polling refreshes the first page alone. A relation manager and a table widget offer **Previous** and **Next** in place of the scroll. A resource's list needs its first rows with the page, so infinite scrolling with `LazyLoaded()` fails the boot.

## Show every record on one page

A short category list fits in one batch. `WithoutPagination()` removes the size menu and asks for up to `MaxSelectableRecords`, and the later batches stay reachable. With `CursorPaginate()` or `InfiniteScroll()`, it fails the boot.

::include[../../../go/examples/shop/docs/tables/pagination/admin/tables.go#tables/pagination/6]{meta='title="admin/categories.go"'}

To search and sort that batch in the browser, use a [browser table](client-side.md).

## Troubleshooting

### Cursor declaration rejected [#the-panel-refuses-to-boot-after-cursor_paginate]

Find the column or the group that the boot error names, and sort by a column that is never null. Orders sort by their placement time, since an order that waits has no shipment time. Choose simple pages when the list must sort by the nullable value.

### The list doesn't offer to select every matching record

Selecting every match needs an exact total, which simple pages, cursor pages and a count above `CountLimit` lack. Check `SelectCurrentPageOnly()` too.

## See also

- How-to: [Keep large tables fast](large-tables.md)
- How-to: [Search a table](search.md)
- How-to: [Group rows](grouping.md)
- Explanation: [Policies and record scopes](../concepts/authorization.md)
- Testing: [Test tables](../testing/tables.md)
