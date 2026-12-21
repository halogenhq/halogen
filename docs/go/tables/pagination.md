---
title: Paginate and count
description: Choose page sizes, and whether a resource list counts exactly, counts up to a limit, pages by cursor or scrolls without a pager.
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

A [resource list](index.md) pages by number and counts its matches unless you choose otherwise. Keep numbered pages where staff need a total or jump to a page. Choose simple pages to skip the count, and a cursor to work through a long list in order.

## Pick the page sizes

In the orders resource's `Table`, `Paginated` offers 25, 50 and 100 orders a page, and `DefaultPaginationPageOption` opens the list at 50. `ExtremePaginationLinks` adds buttons to the first and the last page, when the list knows both ends. A narrow footer keeps **Previous** and **Next**.

::include[../../../go/examples/shop/docs/tables/pagination/admin/tables.go#tables/pagination/1]{meta='title="admin/orders.go"'}

Without `Paginated`, a list offers 10, 25, 50 and 100. The first size is the default, unless `DefaultPaginationPageOption` names another of the sizes. A default outside them fails the boot. A `per_page` in the URL that the table doesn't offer gets the default.

`MaxSelectableRecords` caps a page at 1,000 records unless set, and a larger size fails the boot. `AllPaginationPageOption` adds **All**, a page of as many records as that cap, and the later records stay a page away.

## Choose how the list counts

A numbered list counts its matches exactly, beside the first page's records. The exact total lets staff jump to the last page, or select every match within the [selection limit](../actions/bulk-actions.md#how-a-bulk-run-goes). A link to another page carries the list's `total`, so that page reads its records alone. A query that the browser kept leaves it out, and the list counts again on return.

The list reads the pages of its second half from the end, which keeps the last pages as fast as the first. It counts again for those, and when the rows contradict the total. An order by a count, a function, a group's labels or a [search's relevance](search.md#fulltext) reads from the start alone.

To bound that work, cap the count. To skip it, choose simple or cursor pages. [Keep large tables fast](large-tables.md) weighs the choice for a list of many records.

## Count up to a limit

`CountLimit(10_000)` on the customers' table reads up to 10,001 matches. Past the limit, the footer shows **10000+** and offers **Previous** and **Next**, with no last page. Narrowing the search to 10,000 matches or fewer brings back the exact total and the page links.

::include[../../../go/examples/shop/docs/tables/pagination/admin/tables.go#tables/pagination/2]{meta='title="admin/customers.go"'}

The limit is at least 1. A limit on simple pages, cursor pages, infinite scrolling or a list without pagination fails the boot, since none of them counts.

## Page without a count

`SimplePaginate` offsets the query by the page's number, and reads one more order than it shows to tell whether another page follows. The footer reaches the first page, and the last page stays unknown.

::include[../../../go/examples/shop/docs/tables/pagination/admin/tables.go#tables/pagination/3]{meta='title="admin/orders.go"'}

## Page by cursor

For a long order history, `CursorPaginate` reads before or after the sort's values in `cursor`, starting here at the latest placement time. The database starts at those values without skipping every row before them, and staff move in either direction.

::include[../../../go/examples/shop/docs/tables/pagination/admin/tables.go#tables/pagination/4]{meta='title="admin/orders.go"'}

Sort and group by columns that are never null, in the default sort's levels too. A sort by a count and a named sort fail the boot, and so does a full-text search, which orders by relevance.

## Scroll without a pager

`InfiniteScroll` keeps the same placement order, and appends the next cursor page as staff reach the end of the loaded rows.

::include[../../../go/examples/shop/docs/tables/pagination/admin/tables.go#tables/pagination/5]{meta='title="admin/orders.go"'}

A selection spans the loaded pages. Changing the search, a filter, the sort, a group or the tab starts the list over. The URL keeps the starting cursor, so a reload resumes there, and an [editable cell](editable-cells.md#what-the-user-sees) reloads its own row after a save.

A list that [polls](../realtime/live-data.md#poll-data-that-changes-outside-the-panel) does so while it shows its first page alone, and holds back once it appends another. A relation manager and a table widget offer **Previous** and **Next** in place of the scroll. A resource's list needs its first rows with the page, so infinite scrolling with `LazyLoaded` fails the boot.

## Show every record on one page

A short category list fits in one batch. `WithoutPagination` removes the size menu and reads up to `MaxSelectableRecords`, and **Previous** and **Next** reach the records past them. Beside `CursorPaginate` or `InfiniteScroll`, it fails the boot.

::include[../../../go/examples/shop/docs/tables/pagination/admin/tables.go#tables/pagination/6]{meta='title="admin/categories.go"'}

To search and sort that batch in the browser, use a [browser table](client-side.md).

## Troubleshooting

### Cursor declaration rejected [#the-panel-refuses-to-boot-after-cursor_paginate]

Find the column or the group that the boot error names, and sort by a column that is never null. Orders sort by their placement time, since an order that waits has no shipment time. Choose simple pages when the list must sort by the nullable value.

### The list doesn't offer to select every matching record

Selecting every match needs an exact total, which simple pages, cursor pages and a count past `CountLimit` lack. The offer also needs no more matches than `MaxSelectableRecords`, and `SelectCurrentPageOnly` turns it off.

## See also

- How-to: [Keep large tables fast](large-tables.md)
- How-to: [Search a table](search.md)
- How-to: [Group rows](grouping.md)
- Explanation: [Policies and record scopes](../../users-and-access/authorization.md#policies-and-scopes)
- Testing: [Test tables](../testing/tables.md)
