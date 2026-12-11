---
title: Diagnose and tune performance
description: Measure panel requests and bound query, count, widget and asset costs.
type: how-to
related:
  - deployment/index
  - concepts/type-safety
  - concepts/writes
prerequisites:
  - concepts/schema-and-renderers
---

Measure the request before changing its configuration. Read [where the panel spends time](../concepts/performance.md), then use database plans and traces to locate expensive work.

## Find the slow part

Run the doctor against production-like data for missing relation and sort indexes. At 100,000 rows it flags search and exact counts for review, without verifying search indexes. Trace resource and action attributes to separate list queries from authorization, validation and writes.

## Index what the lists sort and look up

Index foreign keys, sortable columns and default ordering. Put tenant and parent equality columns before the sort column. Compare indexes with actual filtering and ordering through the engine’s execution plan.

## Count large lists with a limit

A count cap reads at most cap plus one matching keys and displays an over-cap total with a plus sign. It uses no row estimate. Simple and cursor pagination omit totals; they cannot combine with a count cap. Page-only reloads can carry the total to avoid recounting.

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

| Mode | Result in the list | Use |
|---|---|---|
| Exact, the default | Total and numbered pages | A complete total helps users navigate. |
| `count_limit(10_000)` | Exact total through the cap; `10,000+` beyond it, with previous/next and no last page | Counts need a bound on searchable or filtered lists. |
| `simple_paginate()` | Previous/next without a total | Counting adds little value. |
| `cursor_paginate()` | Previous/next by cursor, without offsets or a total | Users page deeply through a stable sort order. |

## Search large lists through an index

Contains search remains a substring match and can scan despite a B-tree index. Trigram uses PostgreSQL’s matching index and falls back to contains on other engines. Full-text search uses each engine’s index and relevance order. Engine search caps retrieval at 1,000 keys before resource scoping.

| Mode | Behavior |
|---|---|
| `Trigram` | PostgreSQL substring matching through a trigram index; other engines keep contains matching. |
| `FullText` | Full-text search on each engine, ordered by relevance until the user chooses a sort. |
| `Engine` | Retrieval through the model's search engine, capped at 1,000 keys before resource scoping. |

## Send only what a page shows

Keep projection enabled to send declared page attributes. `without_projection` sends whole records, including columns hidden by the schema, and receives a doctor finding. Use partial reloads for data that changes independently.

Projection selects route key, record title, displayed attributes and required relationship keys. Related data loads only keys and titles needed for display. List and record props evaluate when requested. The resource schema is an Inertia once prop keyed by its visible-schema hash. Navigation reuse accounts for user attributes, tenant, locale, messages and application run. Select options load on opening or through `preload()`, up to 50 by default.

## Load widgets after the page, and cache the slow ones

Choose eager, deferred or lazy widget delivery by what the user needs first. Cache expensive calculations with an appropriate user and tenant boundary, and invalidate them when relevant data changes. Test actual query counts and latency.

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

Widget data is deferred by default; charts wait until visible. The example keeps revenue data fresh for ten minutes and permits stale data during background recomputation. Cache identity includes widget type, filters, user, location, scoped table query and tenant ownership scope.

## Use the panel's asset caching and compression

Embedded assets use versioned URLs and caching headers. Keep standard compression and dynamic imports; avoid bundling every optional control into the first page. Treat published bundle budgets as regression limits rather than permission to skip measurement.

Exclude authenticated pages from shared proxy caches. Content-hashed chunks, fonts and icons use a one-year immutable cache. Fixed-name entries and shared modules are immutable with the matching hash query; otherwise they use no-cache. Eligible HTML, Inertia and assets use Brotli or gzip. Compression excludes known bodies below 32 bytes, gRPC, event streams, non-SVG images and CSV, including streamed exports. An outer compression layer does not compress twice.

Action modal forms load when opened. The renderer package’s gzip budgets are 132.8 kB for the shell, 34.7 kB for the reference posts page/table and 347.1 kB for its full first load. These configured file groups can include matching later-loaded chunks; measure actual browser requests for your page.

## See also

- Reference: [Production checklist](checklist.md)
- Testing: [Test events and collaboration](../testing/events-and-notifications.md)
- Explanation: [Security boundaries and responsibilities](../concepts/security.md)
