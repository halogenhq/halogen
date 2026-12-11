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

Choose the page sizes, totals and navigation that suit the team's list.

Before you start: define a resource table as described in [Tables](index.md).

## Pick the page sizes

Numbered pages offer 10, 25, 50 and 100 records by default (`PER_PAGE_OPTIONS`). Set the offered sizes with `paginated`:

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

`default_pagination_page_option` chooses the initial size; otherwise the first offered size applies. An unsupported requested size falls back to that default.

The selection limit bounds page sizes. It defaults to 1,000 and can be lowered with [`max_selectable_records`](../actions/bulk-actions.md). Declarations exceeding the limit fail at boot.

Use `all_pagination_page_option()` to offer **All**, still bounded by the selection limit. Further batches remain reachable if more records match.

The pager includes previous, next, nearby pages and the first and last two pages. Gaps have an ellipsis and a **Go to page** field. `extreme_pagination_links()` adds first and last controls. Narrow footers show previous, next and the page count; numbered buttons appear from `5xl`, and the jump field from `6xl`.

## Choose how the list counts

| The list | Pagination |
|---|---|
| Up to some hundred thousand records, or records users read to the end | Numbered pages with an exact count, the default |
| Millions of records users search and filter | Numbered pages with a [`count_limit`](#count-up-to-a-limit) |
| Records read from the top, seldom deeply | [`simple_paginate()`](#page-without-a-count) |
| A feed read deeply in stored-column order | [`cursor_paginate()`](#page-by-cursor) or [`infinite_scroll()`](#scroll-without-a-pager) |

An exact count runs concurrently with the records query. Links carry `total=1250` so the server can reuse that count. The server recounts near the end or when the returned page contradicts it. Remembered queries omit the carried total, causing a recount on return.

For column-sorted pages in the second half of exact results, the server can read backward from the end and restore the requested order. This reduces the offset near the final page.

## Count up to a limit

Bound the count query with `count_limit`:

```rust,standalone_crate
# use app::*;
use halogen::table::{Table, TextColumn};
use crate::models::*;

fn table(table: Table<Customer>) -> Table<Customer> {
    table
        .columns((TextColumn::new(Customer::name),))
        .count_limit(10_000)
        .extreme_pagination_links()
}
# fn main() {}
```

A limit of 10,000 reads at most 10,001 matches through a limited subquery on each database. Above the limit, the footer says "Showing 1 to 50 of 10000+ results". It offers previous, next and the current page number, without exact page links or selection of all matches. Refining below the limit restores exact navigation.

The boot check rejects zero limits and combinations with `simple_paginate()`, `cursor_paginate()`, `infinite_scroll()` or `without_pagination()`.

## Page without a count

Use `simple_paginate()` for previous and next navigation without a total:

```rust,standalone_crate
# use app::*;
use halogen::table::{Table, TextColumn};
use crate::models::*;

fn table(table: Table<Order>) -> Table<Order> {
    table
        .columns((TextColumn::new(Order::number),))
        .simple_paginate()
}
# fn main() {}
```

The query reads an extra record to detect the next page. With `extreme_pagination_links`, this mode can offer only a first-page link.

## Page by cursor

Read from stored sort values rather than skipping an offset with `cursor_paginate()`:

```rust,standalone_crate
# use app::*;
use halogen::table::{SortDirection, Table, TextColumn};
use crate::models::*;

fn table(table: Table<Order>) -> Table<Order> {
    table
        .columns((
            TextColumn::new(Order::number),
            TextColumn::new(Order::placed_at).date_time(),
        ))
        .cursor_paginate()
        .default_sort(Order::placed_at, SortDirection::Desc)
}
# fn main() {}
```

Cursor pages have no count. Every sort and group column, including the default sort, must be non-null. Counts, `Sort::named` methods and full-text relevance are incompatible; the boot error names the offending declaration. `Order::placed_at` is non-null.

## Scroll without a pager

Use `infinite_scroll()` to load cursor pages as the end of the list enters view:

```rust,standalone_crate
# use app::*;
use halogen::table::{SortDirection, Table, TextColumn};
use crate::models::*;

fn table(table: Table<Order>) -> Table<Order> {
    table
        .columns((
            TextColumn::new(Order::number),
            TextColumn::new(Order::placed_at).date_time(),
        ))
        .infinite_scroll()
        .default_sort(Order::placed_at, SortDirection::Desc)
}
# fn main() {}
```

Rows or cards append to the loaded records, and screen readers hear "Loading more". Selection covers loaded pages. Changing search, filters, sort, group or tab restarts the list. The URL retains its initial page, so reloading starts there.

[Polling](../realtime-and-collaboration/live-data.md) refreshes a list only while it holds its first page. Relation-manager and widget tables use previous and next navigation instead of infinite scrolling.

## Show every record on one page

For a small collection, use `without_pagination()`:

```rust,standalone_crate {preview="The Headphones category on a list with no page-size selector."}
# use app::*;
use halogen::table::{Table, TextColumn};
use crate::models::*;

fn table(table: Table<Category>) -> Table<Category> {
    table
        .columns((TextColumn::new(Category::name),))
        .without_pagination()
}
# fn main() {}
```

The selection limit still bounds each batch. When more records match, previous and next controls reach them. Combining this mode with cursor or infinite pagination fails at boot.

For browser sorting and searching over the loaded records, use [`client_side()`](client-side.md#sort-and-search-in-the-browser).

## Troubleshooting

### The panel refuses to boot after `cursor_paginate()`

Inspect the sort or group named by the error. Remove nullable columns, counts, custom methods or full-text relevance from that declaration, or choose `simple_paginate()`.

### The list doesn't offer to select every matching record

Selecting all matches requires an exact total. Uncounted pages and totals above `count_limit` cannot offer it. See [Act on many records](../actions/bulk-actions.md).

## See also

- Guide: [Keep large tables fast](large-tables.md)
- Guide: [Act on many records](../actions/bulk-actions.md)
- Concept: [Performance](../core-concepts/performance.md)
- Testing: [Test tables](../testing/tables.md)
