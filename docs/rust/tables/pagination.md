---
title: Paginate and count
description: Choose page sizes, exact or capped counts, cursor pagination and infinite scrolling for resource lists.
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

Choose numbered pages when staff need a total or want to jump to a page. Use simple pages to skip counting, or a cursor to work through a long [resource list](index.md) in order.

## Pick the page sizes

In `OrderResource::table`, `Table::paginated` offers 25, 50 and 100 orders per page. `default_pagination_page_option` opens the list at 50. `extreme_pagination_links` adds first and last page buttons. Narrow footers keep **Previous** and **Next**.

::include[../../../rust/examples/shop/docs/tables/src/pagination.rs#tables/pagination/1]{meta='title="src/admin/resources/orders.rs" preview="Orders 10263 to 10265 with their totals in dollars, over a pager with a page-size select on 50 and first, previous, next and last buttons."'}

The standard sizes are 10, 25, 50 and 100. The first size is the default unless you choose another offered size. An unsupported `per_page` falls back to that default.

`max_selectable_records` caps a page at 1,000 records by default. Larger declared sizes fail boot. `all_pagination_page_option()` adds **All** within the cap and keeps later batches reachable.

## Choose how the list counts

A numbered list counts its matches exactly, beside the first page's records. A link to another page carries the list's `total`, so that page reads its records alone. Remembered queries omit it.

The list reads the pages of its second half from the end, which keeps the last pages as fast as the first. It counts again for those, and when the rows contradict the total. An order by a count, a closure, a group's labels or a search's relevance reads from the start alone.

To bound that work, cap the count. To skip it, choose simple or cursor pages.

## Count up to a limit

This customer table sets `Table::count_limit` to 10,000. It reads up to 10,001 matches. Above the limit the footer shows **10000+** and offers **Previous** and **Next**. Narrowing the query to 10,000 or fewer restores exact totals and page links.

::include[../../../rust/examples/shop/docs/tables/src/pagination.rs#tables/pagination/2]

The limit must be positive. Boot rejects a limit on simple, cursor, infinite or unpaginated tables.

## Page without a count

This `table` function calls `Table::simple_paginate` on the order numbers list. It uses an offset and asks for one extra record to decide whether to offer **Next**. End controls can reach the first page. The last page is unknown.

::include[../../../rust/examples/shop/docs/tables/src/pagination.rs#tables/pagination/3]

## Page by cursor

For a long order history, `Table::cursor_paginate` reads after the stored sort values. This table starts at the most recent placement time. It skips the count and avoids an offset over earlier pages.

::include[../../../rust/examples/shop/docs/tables/src/pagination.rs#tables/pagination/4]

Check every sort and group, including defaults. Cursor paging needs non-null values. Boot rejects counts as sort keys, named sort methods and full-text relevance.

## Scroll without a pager

Keep the same placement order and call `Table::infinite_scroll` to append cursor pages as the user reaches the end.

::include[../../../rust/examples/shop/docs/tables/src/pagination.rs#tables/pagination/5]

Selection spans loaded pages. Changing a tab, search, filter, group or sort restarts the list. The URL keeps the starting cursor, so reloading begins there. Polling refreshes only the first loaded page. Relation managers and widgets offer **Previous** and **Next**.

## Show every record on one page

For a short category list, `Table::without_pagination` removes the page-size selector. The selection cap still bounds each batch and users can reach further batches. Cursor and infinite modes conflict with this setting.

::include[../../../rust/examples/shop/docs/tables/src/pagination.rs#tables/pagination/6]{meta='preview="The Headphones category on a list with no page-size selector."'}

To search and sort that batch locally, use a [browser table](client-side.md).

## Troubleshooting

### Cursor declaration rejected [#the-panel-refuses-to-boot-after-cursor_paginate]

Find the sort or group in the boot message. Replace nullable keys or unsupported sorts with non-null stored columns. Choose simple pages if the list needs the original ordering.

### The list doesn't offer to select every matching record

Selecting all matches needs an exact total. Check the pagination mode and narrow the search if the count exceeds the cap.

## See also

- Reference: [Column basics](column-basics.md)
- How-to: [Search a table](search.md)
- Explanation: [Policies and record scopes](../concepts/authorization.md)
- Testing: [Test tables](../testing/tables.md)
