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

If the team jumps to a particular page, give them numbered links. If they work back through the order history one batch at a time, use cursors. Configure either on the [resource's table](../resources/index.md).

## Pick the page sizes

Pass `OrdersTable` to the orders resource's `Table`. The list opens with 50 orders and lets the user switch to 25 or 100.

::include[../../../go/examples/shop/docs/tables/pagination/admin/tables.go#tables/pagination/1]{meta='title="admin/orders.go"'}

`Paginated` replaces the default sizes of 10, 25, 50 and 100. The first size is the default unless you pick another with `DefaultPaginationPageOption`. An unsupported `per_page` in the URL falls back to the default. A default outside the declared sizes fails registration.

`MaxSelectableRecords` bounds each page at 1,000 records unless you change it. A larger page fails registration. `AllPaginationPageOption()` adds **All** at that limit. The next batch stays reachable if there are more matches.

`ExtremePaginationLinks()` adds first and last links when the list knows both ends. A narrow footer keeps previous and next controls.

## Choose how the list counts

A numbered list counts its matches exactly, beside the first page's records. An exact total lets the user jump to the end or select every match within the [selection limit](../actions/bulk-actions.md#how-a-bulk-run-goes). A link to another page carries the list's `total`, so that page reads its records alone.

The list reads the pages of its second half from the end, which keeps the last pages as fast as the first. It counts again for those, and when the rows contradict the total. An order by a count, a function, a group's labels or a search's relevance reads from the start alone.

For a large customer list, decide how much precision helps. A cap preserves exact counts for narrow searches. Simple and cursor pages skip the total query.

## Count up to a limit

`CountLimit` counts up to one match beyond the limit. Give the customers resource this table to show **10000+** when more than 10,000 customers match.

::include[../../../go/examples/shop/docs/tables/pagination/admin/tables.go#tables/pagination/2]{meta='title="admin/customers.go"'}

Above the cap, users can move forward and back. Narrowing the search to 10,000 matches or fewer restores an exact total and numbered links. Use a positive limit on counted pages. Registration rejects a cap with simple or cursor pagination, including infinite scrolling.

## Page without a count

`SimplePaginate()` uses the page number to offset the query. It reads one extra order to tell whether another page follows. The list can offer a first link even though it doesn't know the last page.

::include[../../../go/examples/shop/docs/tables/pagination/admin/tables.go#tables/pagination/3]{meta='title="admin/orders.go"'}

## Page by cursor

`CursorPaginate()` reads before or after the sort values in `cursor`. The database can start at those values without skipping every earlier row. The team can move in either direction.

::include[../../../go/examples/shop/docs/tables/pagination/admin/tables.go#tables/pagination/4]{meta='title="admin/orders.go"'}

Use non-null columns on the record for sorting and grouping. Check the default sort and its later levels too. A sortable count or full-text relevance order fails registration.

## Scroll without a pager

`InfiniteScroll()` appends the next cursor page as the user reaches the end of the loaded rows.

::include[../../../go/examples/shop/docs/tables/pagination/admin/tables.go#tables/pagination/5]{meta='title="admin/orders.go"'}

Selection spans the loaded pages. Changing the search, filters, sort, group or tab starts the list over. The URL keeps the starting cursor, so refreshing resumes there. An [editable cell](editable-cells.md#what-the-user-sees) reloads its own row after a save.

Polling refreshes the first page. Use previous and next controls in a relation manager or table widget. The resource list needs its first rows with the page, so leave off `LazyLoaded()`.

## Show every record on one page

A small category list can fit in one batch. `WithoutPagination()` removes the size menu and requests up to `MaxSelectableRecords`. Further batches remain reachable. Leave off `CursorPaginate()` and `InfiniteScroll()`.

::include[../../../go/examples/shop/docs/tables/pagination/admin/tables.go#tables/pagination/6]{meta='title="admin/categories.go"'}

For local searches and sorts, use a [client-side table](client-side.md).

## Troubleshooting

### Cursor declaration rejected [#the-panel-refuses-to-boot-after-cursor_paginate]

Read the column or group named in the boot error. For example, use the placement time for orders, since a pending order has no shipping time. Choose simple pagination if the list needs to sort by that nullable value.

### The list doesn't offer to select every matching record

Check whether the list has an exact total. Simple pages, cursor pages and results above a count limit lack one. Check `SelectCurrentPageOnly()` too.

## See also

- How-to: [Group records](grouping.md)
- How-to: [Add tabs to a list](tabs.md)
- Reference: [TextColumn](text-column.md)
