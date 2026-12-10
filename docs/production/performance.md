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

Reduce slow panel requests by measuring queries, matching indexes to list access paths and bounding the work of large lists.

Before you start: read [Performance](../core-concepts/performance.md) for the request and loading model.

## Find the slow part

Run [Check a release with `halogen:doctor`](doctor.md) against your database. The command reports unindexed relation keys and sort paths. For tables with at least 100,000 rows, it flags searchable columns and default pagination for review. It doesn't verify search indexes.

[Export traces](observability.md#export-traces) to separate authorization, validation, write and query time. Resource and action fields on the panel's spans distinguish a slow order-list query from other requests to the same route.

## Index what the lists sort and look up

Create indexes for foreign keys, sortable columns and the default sort. If every query first restricts a tenant or parent, place those equality columns before the sorted column. [Fix what the doctor reports](doctor.md#fix-what-the-doctor-reports) covers the checks and a migration.

Compare each index with the query's filtering and ordering. Use the database's execution plan to investigate queries that remain slow.

## Count large lists with a limit

Set count and search behavior in the resource's `table` method:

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

This orders list counts up to 10,000 and uses trigram search. On PostgreSQL, create the corresponding search index before applying that mode to a large table.

| Mode | Result in the list | Use |
|---|---|---|
| Exact, the default | Total and numbered pages | A complete total helps users navigate. |
| `count_limit(10_000)` | Exact total through the cap; `10,000+` beyond it, with previous/next and no last page | Counts need a bound on searchable or filtered lists. |
| `simple_paginate()` | Previous/next without a total | Counting adds little value. |
| `cursor_paginate()` | Previous/next by cursor, without offsets or a total | Users page deeply through a stable sort order. |

The capped count reads a subquery limited to 10,001 matching keys on every engine. It doesn't use estimated statistics. Page-only partial reloads carry the total in the query string to avoid repeating the count. [Paginate and count](../tables/pagination.md) describes mode constraints, including the rejection of a count limit with simple or cursor pagination.

## Search large lists through an index

`SearchMode::Contains` matches substrings, for which a B-tree index generally can't make a leading-wildcard search selective. Choose a mode with a suitable search index when scans dominate the request:

| Mode | Behavior |
|---|---|
| `Trigram` | PostgreSQL substring matching through a trigram index; other engines keep contains matching. |
| `FullText` | Full-text search on each engine, ordered by relevance until the user chooses a sort. |
| `Engine` | Retrieval through the model's search engine, capped at 1,000 keys before resource scoping. |

[Search a table](../tables/search.md) gives index migrations. [Databases](databases.md#search) describes each engine's implementation.

## Send only what a page shows

Keep projection enabled so lists select their route key, record title, displayed columns and required relationship keys. Related records load the keys and titles needed for display. `without_projection` selects and serializes whole records, increasing data exposure; the doctor reports that opt-out.

Use partial reloads when only part of the page needs refreshing. List and record props evaluate when requested, so an unread-count or widget reload needn't read the list.

The resource schema is an Inertia `once` prop keyed by a hash of its visible schema. Navigation and user-menu reuse depends on user attributes, tenant, locale, panel messages and the application's run. Relationship selects request options when opened, or on display with `preload()`, fetching keys and titles up to their option limit, 50 by default.

## Load widgets after the page, and cache the slow ones

Widget data is deferred by default; charts wait until visible. Use `eager()` for a widget that should arrive with the page, and cache expensive data when some age is acceptable:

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

The revenue widget's cached result stays fresh for 10 minutes. During the stale interval it can serve that result while recomputing in the background. Its key includes the widget type, page filters, user identity, location, scoped table query and tenant ownership scope. [Write a widget](../dashboards-and-widgets/write-a-widget.md) explains durations and loading options.

## Use the panel's asset caching and compression

Exclude authenticated pages from shared proxy caches. Public panel assets have separate cache rules:

| Asset | Cache behavior |
|---|---|
| Content-hashed chunks, fonts and icons | `public, max-age=31536000, immutable`; content changes produce another filename. |
| Fixed-name renderer entries, stylesheets and shared modules | Immutable with the matching content-hash query string; otherwise `no-cache`. Plugin and application stylesheets also use versioned URLs. |

Eligible asset, HTML and Inertia responses use Brotli or gzip according to the request. The compression predicate excludes bodies known to be under 32 bytes, gRPC, event streams and images other than SVG. CSV responses, including streamed exports, are excluded too. An application-level framework `CompressionLayer` doesn't compress an already compressed response again.

Action modals load their form renderer on opening. A list visit doesn't load that form renderer. CI checks these gzip budgets from the authoritative `size-limit` section of `packages/react/package.json`:

| Budget | Limit |
|---|---|
| Shared shell | 132.4 kB |
| Posts list's page and table | 34.7 kB |
| Posts list's whole first load, including layout, imported chunks and icons | 346.5 kB |

These budgets apply to configured file groups for the reference posts list. Their globs can also include matching chunks loaded later; use browser measurements to assess your own page's requests.

## See also

- How-to: [Keep large tables fast](../tables/large-tables.md)
- Reference: [Databases](databases.md)
- Reference: [`Table`](../tables/index.md)
