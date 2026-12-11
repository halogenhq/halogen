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

Choose navigation and count behavior that fits how staff work through the list.

Before you start, declare a resource and its typed table as described in [Tables, queries and filters](index.md).

## Pick the page sizes

Call `paginated` with the allowed sizes. Defaults are 10, 25, 50 and 100. The first size is initial unless `default_pagination_page_option` selects another offered size; unsupported URL sizes fall back to it.

Every page is bounded by `max_selectable_records`, whose default is 1,000. Oversized declarations fail boot. `all_pagination_page_option()` offers **All** within that bound, with further batches reachable. `extreme_pagination_links()` adds end controls; narrow footers retain previous and next navigation.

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

## Choose how the list counts

Numbered pagination uses an exact count by default. The count runs concurrently with the records query. Links can carry `total` for reuse; the server recounts near the end or when returned rows contradict it. Remembered queries omit the carried total. Late exact pages can be read backward to reduce their offset.

Choose `count_limit` for bounded totals, `simple_paginate()` for offset pages without counts, or cursor pagination for deep traversal in stored-column order.

## Count up to a limit

Set a positive `count_limit` to read at most one match beyond the limit. Above 10,000, for example, the footer reports **10000+** and offers previous and next navigation without exact page links or selection of all matches. Refining below the bound restores exact totals. Zero and combinations with simple, cursor, infinite or unpaginated modes fail boot.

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

## Page without a count

Call `simple_paginate()` to avoid a total query. One extra record detects whether another page exists. End links can offer the first page but cannot identify an unknown last page.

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

## Page by cursor

Call `cursor_paginate()` to read after stored sort values. It has no total query and avoids skipping all preceding rows. Sort and group columns must be non-null, including default levels. Counts, named sort methods and full-text relevance are rejected at boot.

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

## Scroll without a pager

Call `infinite_scroll()` to append cursor pages as the end enters view. Changing a search, filter, sort, group or tab restarts the loaded set. Selection covers loaded pages. The URL retains the initial cursor, so a reload begins there.

Polling refreshes only the first loaded page. Relation-manager and widget tables use previous and next controls instead of an infinite feed.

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

## Show every record on one page

Call `without_pagination()` for a collection small enough to load together. The selection limit still bounds each batch and further batches remain reachable. Cursor and infinite modes cannot combine with this declaration. For local querying, see [Search and sort loaded records in the browser](client-side.md).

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

## Troubleshooting

### Cursor declaration rejected [#the-panel-refuses-to-boot-after-cursor_paginate]

Read the sort or group named in the error. Replace nullable columns, counts, named methods or relevance ordering, or choose simple pagination.

### The list doesn't offer to select every matching record

Selecting all matches requires an exact total. Uncounted pagination and results above a count limit cannot offer this operation.

## See also

- Reference: [Column basics](column-basics.md)
- How-to: [Search a table](search.md)
- Explanation: [Policies and record scopes](../concepts/authorization.md)
- Testing: [Test tables](../testing/tables.md)
