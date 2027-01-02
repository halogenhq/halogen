# Performance

Find what makes a page slow, keep large tables fast and show the first page sooner.

## Introduction

A list of thousands of records is fast without any settings. As a table grows, a few parts of its list become slow, most often the count, the search and the order.

This list of orders covers all three. It stops counting at 10,000, and the latest orders come first. On PostgreSQL, it also searches through an index:

```rs title="src/admin/resources/orders.rs"
use halogen::table::{SearchMode, SortDirection, Table, TextColumn};

use crate::models::Order;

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
```

The sections below explain each part, and the indexes your database needs for it.

## Finding what is slow

Measure before you change anything. Use a copy of your real data, and log in as somebody who sees most of it. Look at the first visit to a page and at a change of filter separately, since they do different work.

To see where a request spends its time, turn on [tracing](health-checks.md#observability). It shows the permission checks, the queries and the writes apart from each other.

If a page runs more queries when it shows more rows, it has an N+1 query. Look for:

- A policy that reads the database for each record.
- A column or a value of your own that [loads a related record](#loading-related-records) for each row.

A [navigation badge](../panels/navigation.md) that counts records runs its query on every page. Also look at the size of the response in your browser. A select that loads all its options with the page makes every visit heavier.

You may compare your numbers with [the benchmark of our demo application](https://github.com/halogenhq/halogen/blob/main/rust/examples/demo/README.md#running-the-benchmark), which you can run on your own machine.

### Loading related records

A [relationship column](../tables/relationship-columns.md) loads the related records of the whole page in one query. Counts and sums are part of the list's own query.

A function of your own is different, since Halogen can't see what it reads. If it uses a related record, load that record with the list. Add it to the query in the resource's `query` method, as in `query.with(Order::customer)`.

### Keeping the database near the server

Run your application and its database in the same region, and in the same zone if you can. A page of the panel sends ten or more queries, most of them one after another, so it waits for the network that many times. In our demo application in Go, a list sends 17 queries and takes 10 ms. With a delay of 1 ms added to each query it takes 34 ms, and with 5 ms it takes 109 ms. An edit page goes from 7 to 77 ms, and a dashboard from 8 to 65 ms.

## Speeding up large tables

### Adding indexes

An index lets the database find rows without reading the whole table. Add one for the order of your list, and one for each filter your team uses with that order:

```rs title="database/migrations/0001_01_01_000006_create_orders_table.rs"
use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("orders", |table| {
            table.id();
            table.foreign_id("customer_id").constrained();
            table.string("number").length(20).unique();
            table.string("status").default("pending");
            table.decimal("total", 10, 2);
            table.string("shipping_country").length(100);
            table.text("notes").nullable();
            table.timestamp("placed_at");
            table.timestamp("shipped_at").nullable();
            table.timestamps();

            // The list, newest first on each status's tab, and the dashboard's days.
            table.index(["placed_at"]);
            table.index(["status", "placed_at"]);
        })
        .await
}
```

The index on `placed_at` serves the whole list. The one on `status` and then `placed_at` serves a tab such as **Pending**.

Halogen always sorts by the record's key last, so that records with equal values keep one order. For a large table, end the index of your default order with the key as well, such as `(placed_at, id)`. If the list belongs to one tenant or one parent record, put that column first, as in `(store_id, placed_at, id)`. If a column of the order may be empty, take the index from [this table](../reference/databases.md#adding-an-index-for-a-column-that-may-be-empty), or the database can't use it.

Once a table reaches 100,000 rows, the [health checks](health-checks.md#large-tables) tell you when a column that your list sorts by, or that holds the key of a related record, has no index.

### Adding an index while people work

On PostgreSQL, nobody can save to a table while it builds an index, which takes a while on a large table. To keep the writes going, add the index with `online`, in a migration of its own:

```rs title="database/migrations/2026_12_10_020000_index_orders_by_member.rs"
use laravel::db::Connection;

pub async fn migrate(db: &Connection) -> laravel::Result<()> {
    db.schema()
        .alter("orders", |table| {
            table.index(["user_id", "placed_at"]).online();
        })
        .await
}
```

PostgreSQL can't build this index in a transaction, so the migration takes a `&Connection`. If the build fails, it leaves an invalid index behind. Drop that index before you run the migration again. Other databases ignore `online`.

### Counting less

To show the total and the last page, the database counts every record that matches.

If your team doesn't need an exact total, stop the count early using `count_limit`, as in the first example. A longer list then shows `10,000+` and has no last page, while a shorter one keeps its exact total. The counts on your tabs stop there too.

You may also [leave out the count](../tables/sorting-and-pagination.md#skipping-the-count) using `simple_paginate`. The list then has no total, and only buttons to the next and the previous page. You can't combine it with a count limit.

### Reading far into a list

With page numbers, the database reads past every earlier record to reach a page. If your team goes hundreds of pages deep, use `cursor_paginate` to continue from the last record instead:

```rs title="src/admin/resources/orders.rs"
table
    .cursor_paginate()
    .default_sort(Order::placed_at, SortDirection::Desc)
```

The list then has no total and no page numbers. This works only with [columns that can't be empty](../tables/sorting-and-pagination.md#keep-a-cursor-stable).

### Searching through an index

By default, a search reads every row. You may choose a search that can use an index with the `search_mode` method:

- [Trigram](../tables/searching.md#trigram) finds part of a number or an email address. It needs PostgreSQL with the `pg_trgm` and `unaccent` extensions, and an index on each column. On other databases, it searches like the default mode.
- [Full text](../tables/searching.md#fulltext) finds words, on every database. It needs one index over the columns you search. On SQLite, this is an FTS5 table.

The mode alone makes nothing faster, so create the index in a migration too. The page on searching shows how. In a full-text search, a user who may not see a searched column gets the default mode.

If you run a search engine, [your table may use it](../tables/searching.md#engine) instead.

### Showing the page before its records

If a query stays slow, you may show the page first and load the records after it using `lazy_loaded`. The query takes as long as before, but your team sees the title and the filters at once:

```rs title="src/admin/resources/customers.rs"
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Customer, CustomerPolicy};

#[halogen::resource(model = Customer, policy = CustomerPolicy)]
impl halogen::ResourceHooks for CustomerResource {
    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            TextInput::new(Customer::name).required().max_length(255),
            TextInput::new(Customer::email).email().required().unique(),
            TextInput::new(Customer::country).required().max_length(100),
        ))
    }

    fn table(table: Table<Customer>) -> Table<Customer> {
        table
            .columns([TextColumn::new(Customer::email).searchable()])
            .count_limit(10_000)
            .lazy_loaded()
    }
}
```

You can't combine this with infinite scroll. A relation manager can't use it either, since it already loads its records when its tab opens.

A test may check both steps. Check first that the page has no records, because `load_table` also accepts a page that already has them:

```rs title="tests/customers.rs"
use app::models::{Customer, User};
use app::policies::AdminPolicy;
use halogen::Panel;
use halogen::testing::prelude::*;
use halogen_react::React;
use laravel::testing::prelude::*;
use test_and_deploy::performance::show_list_records::CustomerResource;

/// The shop's panel with the page's customers.
/// Shop's `create_with` serves this panel in place of the shop's own. A test of the
/// app's own panel leaves out `app = ..`, and `#[laravel::test]` serves its app.
fn with_lazy_customers() -> Application {
    let panel = Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .resource::<CustomerResource>();
    app::testing::create_with(panel)
}

#[laravel::test(app = with_lazy_customers)]
async fn the_customers_arrive_after_the_list(
    app: Application,
) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let customer = Customer::factory().create().await?;

    app.halogen()
        .search(&customer.email)
        .index::<CustomerResource>()
        .acting_as(&admin)
        .await
        .assert_halogen()
        .missing("records")
        .load_table()
        .await
        .assert_can_see_table_records([customer.id]);
    Ok(())
}
```

## Loading less with each page

These settings also make a page lighter:

- An expensive column may [load after the rest](../tables/relationship-columns.md#lazy) using `lazy`.
- A relationship select loads 50 options at a time, [as your team searches](../forms/relationship-select.md#loading-the-options). Change this number with `options_limit`. If you call `preload`, the options come with the page.
- A bulk action runs on 1,000 records at most. You may [lower this](../tables/sorting-and-pagination.md#limiting-bulk-selection) with `max_selectable_records`.
- An [export](../resources/exporting.md#exporting-in-the-background) above 50,000 rows runs on the queue, if the panel has database notifications. Without them, your team has to narrow the list. Change the limit with `max_rows`, or queue every export with `queued`.

A page receives only the values it shows, the record's key and its title. If you turn this off with the `without_projection` option of `#[halogen::resource]`, each page [sends whole records](security.md#sending-whole-records).

## Keeping the results of a widget

A dashboard adds up its numbers each time somebody opens it. You may keep a [widget's](../widgets/index.md) result for a while using `cache`:

```rs title="src/admin/dashboard.rs"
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
            .add_with::<RevenuePerWeek>(|widget| {
                widget.cache(10.minutes(), 1.hours())
            })
            .add::<OrdersByStatus>()
    }
}
```

For ten minutes, the revenue comes from the cache. For the rest of the hour, the old result still shows at once while a fresh one is prepared. Each user has a result of their own.

Widgets load after the page by default. If one is quick to read, send it with the page using `eager`.

## Caching the panel's files

Browsers keep the panel's scripts and fonts for a year. This applies to a file whose address changes with its content, through its name or an `id` at the end. For any other file, the browser asks each time whether it has changed.

If a proxy stands in front of your application, let the `ETag` and `Vary` headers through, and leave the compression as it is.

:::warning
Never let a proxy or a CDN cache the panel's pages. They hold one user's data, and the next visitor would see it. [Using a CDN](deployment.md#using-a-cdn) lists what it may keep.
:::

## Rendering on the server

By default, the browser draws the panel after its scripts arrive. You may draw the first page on the server instead, so that your team sees it sooner:

```rs title="src/admin/mod.rs"
.ssr()
```

The renderer's script for Node adds a few megabytes to your application, so you turn it on with the `ssr` feature of its crate:

```sh tab="React" tab-group="renderer"
cargo add halogen-react --features ssr
```

```sh tab="Svelte" tab-group="renderer"
cargo add halogen-svelte --features ssr
```

```sh tab="Vue" tab-group="renderer"
cargo add halogen-vue --features ssr
```

You also need Node 26 or later beside your application. Turn on server rendering in the environment:

```ini
INERTIA_SSR=true
```

With each release, write the script that Node runs, and restart Node:

```sh
./shop halogen:ssr
node bootstrap/ssr/app.js
```

Keep Node running with your process manager. It listens on `127.0.0.1:13714`, and `GET /health` tells you whether it is up.

:::warning
Never open this port to the internet. Node receives everything your users see.
:::

The server draws only the first page of a visit. This works for the dashboard, your [pages with a form](../panels/custom-pages.md), the pages of a resource and the activity log. The browser still draws the login, the error pages, the pages you wrote as components and every custom component. If Node doesn't answer, the browser draws the whole page.

If your application already renders pages of its own, the command keeps your `app.js`. In it, pass each page whose name starts with `Halogen/` to `halogen.render(page)` from the `halogen.js` beside it. In Vite, use `output.entryFileNames` to keep the name `app.js`.

All panels that use this must share one renderer. If you wrote your own, it has to [bring a script for Node](../shared/renderer-contract.md#render-on-the-server).

## Available methods

These methods go on a table:

| Option | Method | Does |
|---|---|---|
| Count | `count_limit`, `simple_paginate` | Stop counting at a limit, or don't count. |
| Deep pages | `cursor_paginate` | Continue from the last record shown. |
| Search | `search_mode` | Choose a search that uses an index. |
| Loading | `lazy_loaded` | Show the page before its records. |
| Selection | `max_selectable_records` | Limit how many records a bulk action runs on. |

The first of these goes on a column, and the other two on a widget:

| Option | Method | Does |
|---|---|---|
| Column | `lazy` | Load an expensive column after the rest. |
| Cache | `cache` | Keep a widget's result for a while. |
| First page | `eager` | Send a widget with the page. |

These go on a select, an export, a resource and the panel:

| Option | Method | Does |
|---|---|---|
| Options | `options_limit`, `preload` | Choose how many options load, or send them with the page. |
| Export | `max_rows`, `queued` | Choose when an export runs on the queue. |
| Whole records | `without_projection` | Send every column of a record. |
| Server rendering | `ssr` | Draw the first page on the server. |
