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

Choose page sizes, totals and navigation to suit how the team reads a list.

Before you start: declare a resource table as described in [Tables](index.md).

## Pick the page sizes

Numbered pagination is the default, with page sizes of 10, 25, 50 and 100 (`PER_PAGE_OPTIONS`). Pass other sizes to `paginated`:

```rust,standalone_crate {title="src/admin/resources/orders.rs" preview="Orders 10263 to 10265 with their totals in dollars, over a pager with a page-size select on 50 and first, previous, next and last buttons."}
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Order, OrderPolicy};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((TextInput::new(Order::number).required(),))
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table
            .columns((
                TextColumn::new(Order::number),
                TextColumn::new(Order::total).money("USD"),
            ))
            .paginated([25, 50, 100])
            .default_pagination_page_option(50)
            .extreme_pagination_links()
    }
}
# fn main() {}
```

`default_pagination_page_option` selects the default size; otherwise the first offered size applies. Unsupported requested sizes fall back to that default. A page cannot exceed the selection limit, which is 1,000 unless [`max_selectable_records`](../actions/bulk-actions.md) lowers it. Oversized declarations fail at boot.

`all_pagination_page_option()` adds **All**, bounded by the same selection limit. If more records match, navigation continues beyond that batch.

The pager shows previous and next, nearby pages, and the first and last two pages. Omitted page ranges get an ellipsis and a **Go to page** field. `extreme_pagination_links()` adds first and last controls. Narrow containers reduce the footer to previous, next and the page count; page buttons appear from `5xl`, and the jump field from `6xl`.

## Choose how the list counts

| The list | Pages |
|---|---|
| Up to some hundred thousand records, or one that users read to its end | By number, counted exactly: the default |
| Millions of records that users search and filter rather than read through | By number, up to a [`count_limit`](#count-up-to-a-limit) |
| Records that users read from the top, and seldom far | [`simple_paginate()`](#page-without-a-count) |
| A feed that users page or scroll through deeply, in the order of its columns | [`cursor_paginate()`](#page-by-cursor) or [`infinite_scroll()`](#scroll-without-a-pager) |

Exact pagination runs the count concurrently with the records query. Page links carry `total=1250`, allowing the server to reuse the count. It recounts for the last pages and when the returned page contradicts that total. Remembered queries omit the carried total, so returning to a list counts again.

For column-sorted pages in the second half of an exact result, the server can read backward from the far end, then restore the requested order. This reduces the offset needed near the end.

## Count up to a limit

Use `count_limit` to bound the count query:

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Customer>) -> Table<Customer> {
table.count_limit(10_000).extreme_pagination_links()
# }
# fn main() {}
```

A limit of 10,000 reads at most 10,001 matches, using a limited subquery on each database. Above the limit, the footer reports "Showing 1 to 50 of 10000+ results". Navigation offers previous, next and the current page number; exact page links and selection of all matches are unavailable. Narrowing the result below the limit restores exact navigation.

A zero limit fails at boot. So does `count_limit` combined with `simple_paginate()`, `cursor_paginate()`, `infinite_scroll()` or `without_pagination()`.

## Page without a count

Use `simple_paginate()` for previous and next navigation without a total:

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Order>) -> Table<Order> {
table.simple_paginate()
# }
# fn main() {}
```

The query reads one extra record to detect a next page. With `extreme_pagination_links`, only a first-page link is available.

## Page by cursor

Use `cursor_paginate()` to read from stored sort values rather than skip an offset:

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

Cursor pagination does not count. Its sort and group columns must be non-null, including the default sort. Count columns, `Sort::using` methods and full-text relevance are incompatible; the boot error names the offending declaration. The example uses the non-null `Order::placed_at`.

## Scroll without a pager

Use `infinite_scroll()` to load cursor pages as the end of the list enters view:

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Order>) -> Table<Order> {
table
    .infinite_scroll()
    .default_sort(Order::placed_at, SortDirection::Desc)
# }
# fn main() {}
```

Rows or cards append to the loaded records, with "Loading more" announced to screen readers. Selection includes loaded pages. Changing search, filters, sort, group or tab restarts the list. The URL stays on the initial page, so reloading starts there too.

A [polling](../realtime-and-collaboration/live-data.md) list refreshes only while it holds its first page. Embedded tables in relation managers and widgets use previous and next navigation instead of infinite scrolling.

## Show every record on one page

Use `without_pagination()` for small collections:

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Category>) -> Table<Category> {
table.without_pagination()
# }
# fn main() {}
```

The selection limit still bounds each batch. If more records match, previous and next controls reach the remaining batches. Combining this mode with cursor or infinite pagination fails at boot.

To sort and search the loaded records in the browser, use [`client_side()`](client-side.md#sort-and-search-in-the-browser).

## Troubleshooting

### The panel refuses to boot after `cursor_paginate()`

Read the named sort or group in the error. Remove incompatible nullable columns, counts, custom methods or full-text relevance, or choose `simple_paginate()`.

### The list doesn't offer to select every matching record

Selection of all matches requires an exact total. Uncounted pagination and results above `count_limit` cannot offer it. See [Act on many records](../actions/bulk-actions.md).

## See also

- Guide: [Keep large tables fast](large-tables.md)
- Guide: [Act on many records](../actions/bulk-actions.md)
- Concept: [Performance](../core-concepts/performance.md)
- Testing: [Test tables](../testing/tables.md)
