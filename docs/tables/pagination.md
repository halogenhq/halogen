---
title: Paginate and count
description: Choose how a list pages its records, which page sizes it offers, and how far it counts them, from exact totals to cursors and infinite scroll.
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

Choose how a list moves through its records and how much it counts, so a list of a few hundred orders shows every page number and a list of a million customers still loads at once.

Before you start: a resource with a table, as in [Tables](index.md).

## Pick the page sizes

A table pages by number and counts its records unless it says otherwise. Users pick 10, 25, 50 or 100 rows a page (`PER_PAGE_OPTIONS`), and `paginated` offers other sizes:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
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

A request for a size that the table doesn't offer gets the default, which `default_pagination_page_option` sets, or else the first size offered. No page holds more records than a selection may, 1,000 unless [`max_selectable_records`](../actions/bulk-actions.md) sets fewer, and a larger size stops the panel's boot. `all_pagination_page_option()` offers **All** after the sizes: a page of as many records as a selection may hold, so the page stays bounded and further pages follow past that many.

The pager offers the previous and the next page, buttons for the pages near the current one and for the first two and the last two, with an ellipsis for the others, and a **Go to page** field when it leaves some out. `extreme_pagination_links()` adds links to the first and the last page at its ends. The footer lays itself out by the table's own width: a narrow table shows previous and next around "page 3 of 12", and a wider one adds the range of records, the page sizes, the page buttons from the `5xl` container size and the field from `6xl`.

## Choose how the list counts

How a list counts its records decides how it pages:

| The list | Pages |
|---|---|
| Up to some hundred thousand records, or one that users read to its end | By number, counted exactly: the default |
| Millions of records that users search and filter rather than read through | By number, up to a [`count_limit`](#count-up-to-a-limit) |
| Records that users read from the top, and seldom far | [`simple_paginate()`](#page-without-a-count) |
| A feed that users page or scroll through deeply, in the order of its columns | [`cursor_paginate()`](#page-by-cursor) or [`infinite_scroll()`](#scroll-without-a-pager) |

A table that counts runs its `count(*)` at the same time as the page's own query. A page that the pager turns to carries the total in its URL, as `total=1250`, and the server takes it rather than counting again, so turning the pages of a long list costs one query each. It counts again when a page comes back shorter than the total says, as after deletions, and for the last pages. The browser leaves the total out of the query it remembers, so a list the user comes back to counts afresh.

The last pages of a list that sorts by its columns come from its far end: for a page in the second half, the server reads the list in reverse, skips the records after the page rather than those before it, and puts them back in order, so the last page loads as fast as the first.

## Count up to a limit

`count_limit(10_000)` counts at most that many records, as `SELECT count(*) FROM (SELECT … LIMIT 10001)` on every database, which stops reading once the count passes the limit:

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Customer>) -> Table<Customer> {
table.count_limit(10_000).extreme_pagination_links()
# }
# fn main() {}
```

Past the limit, the summary reads "Showing 1 to 50 of 10000+ results", the pager offers previous and next beside the current page's number, without page buttons, the **Go to page** field or a last page, and the list doesn't offer to select every matching record. Below it the count is exact, so a search or a filter that narrows the list shows its exact total and every page again.

A table that pages without a count has nothing to limit, so `count_limit` beside `simple_paginate()`, `cursor_paginate()`, `infinite_scroll()` or `without_pagination()` stops the panel's boot, and so does a limit of 0.

## Page without a count

`simple_paginate()` offers previous and next alone, and reads one record more than the page shows to know whether a next page exists. With `extreme_pagination_links` it links to the first page only, since it knows no last page.

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Order>) -> Table<Order> {
table.simple_paginate()
# }
# fn main() {}
```

## Page by cursor

`cursor_paginate()` offers previous and next too, but pages after a cursor rather than an offset, so a distant page loads as fast as the first, and the list never counts:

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

A cursor holds the values of the sorted columns, which can't be `NULL`. A table that pages by cursor therefore sorts only by columns that never hold `NULL`, its default sort's included. It never sorts by a `count`, a `Sort::using` method or a full-text search's relevance, and it groups only by columns that never hold `NULL`. Any other sort or group stops the panel's boot with an error that names it and its column. Here `Order::placed_at` is a `Timestamp`, never empty.

## Scroll without a pager

`infinite_scroll()` pages by cursor as well, with no pager: when the end of the rows, or the cards, comes into view, the next page loads, announced to screen readers as "Loading more", and its records join those above. The URL doesn't change, so a reload or a link opens the first page again. A change of the search, a filter, the sort, the group or the tab starts over from the first page, and a selection holds the rows of every page loaded so far.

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

A list that [polls](../realtime-and-collaboration/live-data.md) refreshes while it shows its first page alone, and holds still once the user has scrolled further. A table that another page embeds, a relation manager's or a table widget's, pages with previous and next instead.

## Show every record on one page

`without_pagination()` puts every record on one page, without page sizes, for a table that only ever holds a few records, such as the shop's categories. That page holds no more records than a selection may, so when more match, previous and next page past them. A table on one page pages by no cursor, so `cursor_paginate()` or `infinite_scroll()` after it stops the panel's boot.

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Category>) -> Table<Category> {
table.without_pagination()
# }
# fn main() {}
```

[`client_side()`](client-side.md#sort-and-search-in-the-browser) does the same and lets the browser sort and search the rows.

## Troubleshooting

### The panel refuses to boot after `cursor_paginate()`

A sortable column, the default sort or a group uses a column that can hold `NULL`, a count, a `Sort::using` method or full-text relevance. The error names the column. Make that column not sortable, sort by a column that never holds `NULL`, or page with `simple_paginate()`.

### The list doesn't offer to select every matching record

The list doesn't know its exact total: it pages without a count, or it's past its `count_limit`. [Act on many records](../actions/bulk-actions.md) explains the selection.

## See also

- Guide: [Keep large tables fast](large-tables.md)
- Guide: [Act on many records](../actions/bulk-actions.md)
- Concept: [Performance](../core-concepts/performance.md)
- Testing: [Test tables](../testing/tables.md)
