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

Keep a panel's pages quick when Shop has a million orders: find the slow part, index it, and choose how the large lists count and search.

Before you start: [Performance](../core-concepts/performance.md) explains what a request does by default and why. This page is about the choices that are yours.

## Find the slow part

Two tools show where time goes before you change anything:

- **`halogen:doctor`** reads each resource's table and reports a relation's key or a sorted column without an index, and at 100,000 rows, searchable columns and default pagination. It does not verify search indexes. [Check a release with `halogen:doctor`](doctor.md) lists its checks.
- **Traces** show each request's queries under the panel's spans, `halogen.authorize`, `halogen.validate`, `halogen.write` and `halogen.query`, labelled with the resource and the action, so a slow list reads as `halogen.query` on `orders`. [Trace requests and audit security](observability.md#export-traces) turns them on.

## Index what the lists sort and look up

Each sortable column, the default sort's column, and each relation's key needs an index, or each sort and lookup reads the whole table. A list that every query filters by equality first, such as a tenant's or a parent's records, sorts through an index that starts with those columns. The doctor names each missing index, and a migration adds them, as [Fix what the doctor reports](doctor.md#fix-what-the-doctor-reports) shows.

## Count large lists with a limit

A paginated list counts its records exactly by default, which is right for most tables and costs a full count on each page of a large one. A large list opts in, per table, to another mode:

| Mode | Shows | Choose it for |
|---|---|---|
| Exact, the default | Every page number and the total | Tables users page through to the end |
| `count_limit(10_000)` | The total up to the limit, then "10,000+" with previous and next and no last page | Large tables users search and filter |
| `simple_paginate()` | Previous and next, no count | Feeds read from the top |
| `cursor_paginate()` | Previous and next after a cursor, no count and no offset | Deep paging in key order |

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

`count_limit(10_000)` counts with `SELECT count(*) FROM (SELECT 1 … LIMIT 10001)` over the filtered query, so the count reads at most 10,001 keys on every engine. Below the limit the count is exact. No mode shows an estimate from the engine's statistics, since each engine keeps them its own way and they are inexact. A partial reload that changes only the page carries the total in the query, so the count doesn't run again. [Paginate and count](../tables/pagination.md) covers each mode in full.

## Search large lists through an index

The default search, `SearchMode::Contains`, matches a substring anywhere in a value. An ordinary B-tree index does not make that lookup selective. On a large table, search through an index instead:

- `SearchMode::Trigram` finds the same matches through a trigram index on PostgreSQL, and matches as `Contains` does on the other engines.
- `SearchMode::FullText` finds words through a full-text index on every engine, the most relevant records first while the user hasn't picked a sort.
- `SearchMode::Engine` hands the search to the model's search engine.

Each needs its index in a migration, which [Search a table](../tables/search.md) shows; [Databases](databases.md#search) lists what each engine runs.

## Send only what a page shows

A request does only the work it was asked for:

- **Projection.** A list selects the route key, the title, the columns it shows and the keys its relationship columns need, and the pages receive only those, never whole records. A relationship column loads the related records' key and title alone. `without_projection` sends whole records and selects every column, and the doctor reports it.
- **Partial reloads.** Every prop of a list or record page is evaluated only when a visit asks for it, so the bell's reload of the unread count runs the count query alone, and a badge or one widget reloads without the list.
- **The schema and the navigation.** The resource schema is sent as an Inertia `once` prop, keyed by a hash of the schema visible to the user in their locale. The browser keeps it across visits until that hash changes. The navigation uses a `once` prop too, per user and release.
- **Options.** A relationship select loads options from its own endpoint when it opens, or when it shows with `preload()`. It returns keys and titles, 50 at a time, and searches as the user types.

## Load widgets after the page, and cache the slow ones

A dashboard sends the page first, and each widget's data right after it, in a partial reload of its own, so the slowest widget never holds the page. A widget the user sees at once can come with the page instead, with `eager()`, as Shop's overview does. A widget whose numbers can be a few minutes old caches them:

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

For 10 minutes the cached data shows as it is, and for up to an hour it still shows while the panel computes it again in the background. The cache key holds the widget, the page's filters, the user, whose query scope the data follows, and the tenant, so a cache never shows one user another's numbers. [Write a widget](../dashboards-and-widgets/write-a-widget.md) covers the other options.

## What the panel caches and compresses for you

The panel sets cache headers for its assets and compresses eligible responses. Keep authenticated page responses out of shared proxy caches:

- **The bundle's chunks, fonts and icons** carry a hash of their content in their names. The browser keeps them for a year as `immutable` and never asks for them again, so a reload of a page it has seen requests none of them. A release that changes one gives it another name.
- **The entry script, the stylesheets and the modules of the import map** keep fixed names, such as `app.js` and `app.css`. Pages link them with their content hash in the query string, which makes them `immutable` too, and without that hash they are sent `no-cache`. A plugin's and your own stylesheets are linked the same way.
- **Responses are compressed** with Brotli or gzip, whichever the browser accepts: the bundle, the pages and their Inertia visits alike. A body under 32 bytes, an image and an event stream go out as they are, and so does a CSV export, which the panel streams as it reads the rows. An application that adds tower-http's `CompressionLayer` to its own middleware still sends the panel's responses compressed once.

The renderer loads what a page doesn't draw at first on demand: an action's modal and the form renderer with its fields load when a modal opens, so opening a list does not load the modal's form renderer. CI holds the bundle to budgets with size-limit: 131.21 kB of gzip for the shell and 34.05 kB for the list’s page and table. A separate 346.04 kB budget covers the list’s whole first load, including its layout and imported chunks. A release that exceeds a budget fails.

## See also

- Concept: [Performance](../core-concepts/performance.md)
- How-to: [Keep large tables fast](../tables/large-tables.md)
- How-to: [Check a release with `halogen:doctor`](doctor.md)
- Reference: [Databases](databases.md)
