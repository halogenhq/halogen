---
title: Tune performance
description: Tune list queries, counts, search and widgets, and understand the panel’s asset caching, compression and bundle budgets.
type: how-to
related:
  - core-concepts/performance
  - tables/large-tables
  - tables/pagination
  - production/doctor
  - production/databases
prerequisites:
  - core-concepts/performance
---

Tune slow panel pages by measuring their queries, choosing suitable indexes and bounding work on large lists.

Before you start: [Performance](../core-concepts/performance.md) explains the panel's request and loading model.

## Find the slow part

Run [Check a release with `halogen:doctor`](doctor.md) against the database. It reports unindexed relation keys and sort paths. At 100,000 rows, it flags searchable columns and default pagination for review; it doesn't verify search indexes.

[Export traces](observability.md#export-traces) to distinguish policy, validation, write and query time. The panel's spans identify the resource and action, so a slow order-list query can be separated from other requests using the same route.

## Index what the lists sort and look up

Index foreign keys, sortable columns and the default sort. When every list query first restricts a tenant or parent, put those equality columns before the sorted column in the index. [Fix what the doctor reports](doctor.md#fix-what-the-doctor-reports) shows a migration and the index checks.

An index must match the query's filtering and ordering to help it. Review the database's execution plan for the queries that remain slow.

## Count large lists with a limit

Configure counting and paging in the resource's `table` method:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{SearchMode, SortDirection, Table, TextColumn};

use crate::models::{Order, OrderPolicy};

#[halogen::resource(model = Order, policy = OrderPolicy)]
impl OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((TextInput::new(Order::number).required(),))
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table
            .columns((
                TextColumn::new(Order::number).searchable(),
                TextColumn::new(Order::placed_at).date_time().sortable(),
            ))
            .default_sort(Order::placed_at, SortDirection::Desc)
            .count_limit(10_000)
            .search_mode(SearchMode::Trigram)
    }
}
# fn main() {}
```

This list caps its displayed total at 10,000 and selects trigram search. Create the corresponding PostgreSQL search index before using that mode on a large table.

| Mode | Result in the list | Use |
|---|---|---|
| Exact, the default | Total and all page numbers | Lists where a complete total is useful. |
| `count_limit(10_000)` | Exact total below the cap; `10,000+` above it, with previous/next and no last page | Large searchable or filtered lists. |
| `simple_paginate()` | Previous/next without a total | Lists where counting adds little value. |
| `cursor_paginate()` | Previous/next using a cursor, without an offset or total | Deep paging in a stable key order. |

A capped count reads a subquery limited to 10,001 rows. It bounds counting on every engine and doesn't depend on estimated statistics. Page-only partial reloads carry the total in the query string to avoid counting again. [Paginate and count](../tables/pagination.md) describes the mode constraints.

## Search large lists through an index

`SearchMode::Contains` matches substrings. A B-tree index generally can't make a leading-wildcard search selective. Choose an indexed mode when searches scan too much data:

| Mode | Behaviour |
|---|---|
| `Trigram` | PostgreSQL substring matching through a trigram index; other engines retain `Contains` matching. |
| `FullText` | Indexed word search on every engine; relevance orders results until the user chooses a sort. |
| `Engine` | Delegates to the model's search engine. |

[Search a table](../tables/search.md) supplies the index migrations. [Databases](databases.md#search) lists each engine's implementation.

## Send only what a page shows

Keep projection enabled. Lists select the route key, record title, displayed columns and required relationship keys. Related records load the key and title needed for their display. `without_projection` selects and serializes whole records, which increases data exposure and is reported by the doctor.

Use partial reloads for work that doesn't need the whole page. List and record props are evaluated when requested, so refreshing an unread count or a widget needn't read the list again.

The resource schema is an Inertia `once` prop keyed by a hash of what the user can see in their locale. Navigation also uses a `once` prop, scoped to the user and release. Relationship selects request options when opened, or on display with `preload()`, and fetch keys and titles in pages of 50.

## Load widgets after the page, and cache the slow ones

Dashboard widget data is deferred by default. Keep that behaviour for expensive widgets, use `eager()` for one that should arrive with the page, and cache data that can tolerate some age:

```rust,standalone_crate {title="src/admin/dashboard.rs"}
# use app::*;
use halogen::widgets::Widgets;
use halogen::{Dashboard, PanelPage};
use laravel::time::ToSpan;

use crate::admin::widgets::{OrdersByStatus, RevenuePerWeek, ShopOverview};
use crate::models::User;

pub struct ShopDashboard;

impl PanelPage for ShopDashboard {
    type User = User;
    const SLUG: &'static str = "";
}

impl Dashboard for ShopDashboard {
    type Filters = ();

    fn widgets(widgets: Widgets<User>) -> Widgets<User> {
        widgets
            .add_with::<ShopOverview>(|widget| widget.eager())
            .add_with::<RevenuePerWeek>(|widget| widget.cache(10.minutes(), 1.hours()))
            .add::<OrdersByStatus>()
    }
}
# fn main() {}
```

The revenue widget serves fresh cached data for 10 minutes. Within the stale interval it can serve the cached result while recomputing in the background. The key includes the widget, page filters, user and tenant so results aren't shared across those boundaries. [Write a widget](../dashboards-and-widgets/write-a-widget.md) explains the cache durations and loading options.

## Use the panel's asset caching and compression

Keep authenticated pages out of shared proxy caches. The panel's public assets have their own caching rules:

| Asset | Cache behaviour |
|---|---|
| Content-hashed chunks, fonts and icons | `public, max-age=31536000, immutable`. Changed content gets another filename. |
| Fixed-name entries, stylesheets and shared modules | Immutable at the matching content-hash query string; otherwise `no-cache`. Plugin and host stylesheets also use versioned URLs. |

The panel compresses eligible asset, HTML and Inertia responses with Brotli or gzip. Bodies under 32 bytes, images, gRPC, event streams and streamed CSV exports are excluded. Adding the framework's documented `CompressionLayer` at application level doesn't compress a response twice.

The renderer loads modal forms when an action modal opens. Opening a list doesn't load that form renderer. CI enforces the gzip budgets declared in `packages/react/package.json`:

| Budget | Limit |
|---|---|
| Shared shell | 131.7 kB |
| List page and table | 34.6 kB |
| List's complete first load, including layout and imported chunks | 344.13 kB |

## See also

- How-to: [Keep large tables fast](../tables/large-tables.md)
- Reference: [Databases](databases.md)
- Reference: [`Table`](../tables/index.md)
