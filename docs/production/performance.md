---
title: Performance
description: Find what makes a page slow, keep large tables fast and show the first page sooner.
---

## Introduction

A list of thousands of records is fast without any settings. As a table grows, a few parts of its list become slow, most often the count, the search and the order.

:rust[This list of orders covers all three. It stops counting at 10,000, and the latest orders come first. On PostgreSQL, it also searches through an index:]:go[This list of orders covers all three. It stops counting at 10,000, and the latest orders come first. On PostgreSQL, it also searches through an index:]:php[This list of orders doesn't count its records, and the latest orders come first. Only the order number is searched:]

::include[../../rust/examples/shop/docs/test-and-deploy/src/performance.rs#test-and-deploy/performance/1]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/performance/admin/orders.go#test-and-deploy/performance/1]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Production/Performance/OrderResource.php#test-and-deploy/performance/1]{meta='title="app/Admin/OrderResource.php"'}

The sections below explain each part, and the indexes your database needs for it.

## Finding what is slow [#where-the-time-goes]

Measure before you change anything. Use a copy of your real data, and log in as somebody who sees most of it. Look at the first visit to a page and at a change of filter separately, since they do different work.

To see where a request spends its time, :rust[turn on [tracing](health-checks.md#observability). It shows the permission checks, the queries and the writes apart from each other.]:go[turn on [tracing](health-checks.md#observability). It shows the permission checks, the queries and the writes apart from each other.]:php[open it in [a tool such as Telescope](health-checks.md#observability). It shows the permission checks and the queries. Run `php artisan optimize` first, or you also measure the [work that the cache saves](#caching-the-panels-files).]

If a page runs more queries when it shows more rows, it has an N+1 query. Look for:

- A policy that reads the database for each record.
- A column or a value of your own that [loads a related record](#loading-related-records) for each row.

A [navigation badge](../panels/navigation.md) that counts records runs its query on every page. Also look at the size of the response in your browser. A select that loads all its options with the page makes every visit heavier.

You may compare your numbers with [the benchmark of our demo application](https://github.com/halogenhq/halogen/blob/main/rust/examples/demo/README.md#running-the-benchmark), which you can run on your own machine.

### Loading related records

A [relationship column](../tables/relationship-columns.md) loads the related records of the whole page in one query. Counts and sums are part of the list's own query.

A function of your own is different, since Halogen can't see what it reads. If it uses a related record, load that record with the list. Add it to the query in the resource's :rust[`query` method, as in `query.with(Order::customer)`]:go[`Scope`, as in `query.With("customer")`]:php[`query` method, as in `$query->with('customer')`].

:::php
To find what you missed, call Laravel's `Model::shouldBeStrict` while you develop. It reports each related record that loads by itself. Halogen's own pages work with it.
:::

### Keeping the database near the server

Run your application and its database in the same region, and in the same zone if you can. A page of the panel sends ten or more queries, most of them one after another, so it waits for the network that many times. In our demo application in Go, a list sends 17 queries and takes 10 ms. With a delay of 1 ms added to each query it takes 34 ms, and with 5 ms it takes 109 ms. An edit page goes from 7 to 77 ms, and a dashboard from 8 to 65 ms.

## Speeding up large tables [#large-tables]

### Adding indexes

An index lets the database find rows without reading the whole table. Add one for the order of your list, and one for each filter your team uses with that order:

::include[../../rust/examples/shop/database/migrations/0001_01_01_000006_create_orders_table.rs#test-and-deploy/performance/large-tables-1]{meta='title="database/migrations/0001_01_01_000006_create_orders_table.rs"'}

::include[../../go/examples/shop/database/migrations/migrations.go#test-and-deploy/performance/large-tables-1]{meta='title="database/migrations/migrations.go"'}

::include[../../php/examples/shop/database/migrations/0001_01_01_000006_create_orders_table.php#test-and-deploy/performance/large-tables-1]{meta='title="database/migrations/0001_01_01_000006_create_orders_table.php"'}

The index on `placed_at` serves the whole list. The one on `status` and then `placed_at` serves a tab such as **Pending**.

Halogen always sorts by the record's key last, so that records with equal values keep one order. For a large table, end the index of your default order with the key as well, such as `(placed_at, id)`. If the list belongs to one tenant or one parent record, put that column first, as in `(store_id, placed_at, id)`. If a column of the order may be empty, take the index from [this table](../reference/databases.md#adding-an-index-for-a-column-that-may-be-empty), or the database can't use it.

Once a table reaches 100,000 rows, the [health checks](health-checks.md#large-tables) tell you when a column that your list sorts by, or that holds the key of a related record, has no index.

### Adding an index while people work

On PostgreSQL, nobody can save to a table while it builds an index, which takes a while on a large table. To keep the writes going, add the index with :rust[`online`]:go[`Online`]:php[`online`], in a migration of its own:

::include[../../rust/examples/shop/docs/test-and-deploy/src/performance.rs#test-and-deploy/performance/online-index]{meta='title="database/migrations/2026_12_10_020000_index_orders_by_member.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/performance/large-tables/migrations/index_orders_by_member.go#test-and-deploy/performance/online-index]{meta='title="database/migrations/index_orders_by_member.go"'}

::include[../../php/examples/shop/docs/database/samples/2026_12_10_020000_index_orders_by_member.php#test-and-deploy/performance/online-index]{meta='title="database/migrations/2026_12_10_020000_index_orders_by_member.php"'}

PostgreSQL can't build this index in a transaction, so :rust[the migration takes a `&Connection`]:go[the migration sets `NoTransaction`]:php[the migration sets `$withinTransaction` to `false`]. If the build fails, it leaves an invalid index behind. Drop that index before you run the migration again. Other databases ignore :rust[`online`]:go[`Online`]:php[`online`].

### Counting less

To show the total and the last page, the database counts every record that matches.

If your team doesn't need an exact total, stop the count early using :rust[`count_limit`]:go[`CountLimit`]:php[`countLimit`]:rust[, as in the first example]:go[, as in the first example]. A longer list then shows `10,000+` and has no last page, while a shorter one keeps its exact total. The counts on your tabs stop there too.

You may also [leave out the count](../tables/sorting-and-pagination.md#skipping-the-count) using :rust[`simple_paginate`]:go[`SimplePaginate`]:php[`simplePaginate`]:php[, as in the first example]. The list then has no total, and only buttons to the next and the previous page. You can't combine it with a count limit.

### Reading far into a list

With page numbers, the database reads past every earlier record to reach a page. If your team goes hundreds of pages deep, use :rust[`cursor_paginate`]:go[`CursorPaginate`]:php[`cursorPaginate`] to continue from the last record instead:

::include[../../rust/examples/shop/docs/test-and-deploy/src/performance.rs#test-and-deploy/performance/large-tables-3]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/performance/large-tables/admin/orders.go#test-and-deploy/performance/large-tables-3]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/performance.php#test-and-deploy/performance/large-tables-3]{meta='title="app/Admin/OrderResource.php"'}

The list then has no total and no page numbers. This works only with [columns that can't be empty](../tables/sorting-and-pagination.md#keep-a-cursor-stable).

### Searching through an index

By default, a search reads every row. You may choose a search that can use an index with the :rust[`search_mode`]:go[`SearchMode`]:php[`searchMode`] method:

- [Trigram](../tables/searching.md#trigram) finds part of a number or an email address. It needs PostgreSQL with the `pg_trgm` and `unaccent` extensions, and an index on each column. On other databases, it searches like the default mode.
- [Full text](../tables/searching.md#fulltext) finds words:rust[, on every database]:go[, on every database]. It needs one index over the columns you search. On SQLite, :rust[this is an FTS5 table]:go[this is an FTS5 table]:php[it searches like the default mode].

The mode alone makes nothing faster, so create the index in a migration too. The page on searching shows how. In a full-text search, a user who may not see a searched column gets the default mode.

If you run a search engine, [your table may use it](../tables/searching.md#engine) instead.

### Showing the page before its records

If a query stays slow, you may show the page first and load the records after it using :rust[`lazy_loaded`]:go[`LazyLoaded`]:php[`lazyLoaded`]. The query takes as long as before, but your team sees the title and the filters at once:

::include[../../rust/examples/shop/docs/test-and-deploy/src/performance.rs#test-and-deploy/performance/large-tables-5]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/performance/large-tables/admin/customers.go#test-and-deploy/performance/large-tables-5]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/tables/performance.php#test-and-deploy/performance/large-tables-5]{meta='title="app/Admin/CustomerResource.php"'}

You can't combine this with infinite scroll. A relation manager can't use it either, since it already loads its records when its tab opens.

:rust[A test may check both steps. Check first that the page has no records, because `load_table` also accepts a page that already has them:]:go[A test may check both steps. Check first that the page has no records, because `LoadTable` also accepts a page that already has them:]

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/performance.rs#test-and-deploy/performance/large-tables-8]{meta='title="tests/customers.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/performance/large-tables/tests/customers_test.go#test-and-deploy/performance/large-tables-8]{meta='title="tests/customers_test.go"'}

## Loading less with each page

These settings also make a page lighter:

- An expensive column may [load after the rest](../tables/relationship-columns.md#lazy) using :rust[`lazy`]:go[`Lazy`]:php[`lazy`].
- A relationship select loads 50 options at a time, [as your team searches](../forms/relationship-select.md#loading-the-options). Change this number with :rust[`options_limit`]:go[`OptionsLimit`]:php[`optionsLimit`]. If you call :rust[`preload`]:go[`Preload`]:php[`preload`], the options come with the page.
- A bulk action runs on 1,000 records at most. You may [lower this](../tables/sorting-and-pagination.md#limiting-bulk-selection) with :rust[`max_selectable_records`]:go[`MaxSelectableRecords`]:php[`maxSelectableRecords`].
- An [export](../resources/exporting.md#exporting-in-the-background) above 50,000 rows runs on the queue, if the panel has database notifications. Without them, your team has to narrow the list. Change the limit with :rust[`max_rows`]:go[`MaxRows`]:php[`maxRows`], or queue every export with :rust[`queued`]:go[`Queued`]:php[`queued`].

A page receives only the values it shows, the record's key and its title.:rust[ If you turn this off with the `without_projection` option of `#[halogen::resource]`, each page [sends whole records](security.md#sending-whole-records).]:go[ If you turn this off with `WithoutProjection`, each page [sends whole records](security.md#sending-whole-records).]

## Keeping the results of a widget

A dashboard adds up its numbers each time somebody opens it. You may keep a [widget's](../widgets/index.md) result for a while using :rust[`cache`]:go[`Cache`]:php[`cache`]:

::include[../../rust/examples/shop/docs/test-and-deploy/src/performance.rs#test-and-deploy/performance/2]{meta='title="src/admin/dashboard.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/performance/admin/dashboard.go#test-and-deploy/performance/2]{meta='title="admin/dashboard.go"'}

::include[../../php/examples/shop/docs/app/Production/ShopDashboard.php#test-and-deploy/performance/2]{meta='title="app/Admin/Dashboards/ShopDashboard.php"'}

For ten minutes, the revenue comes from the cache. For the rest of the hour, the old result still shows at once while a fresh one is prepared. Each user has a result of their own.

Widgets load after the page by default. If one is quick to read, send it with the page using :rust[`eager`]:go[`Eager`]:php[`eager`].

## Caching the panel's files

:::php
PHP builds your application again for each request, and your panel with it. In production, `php artisan optimize` caches the parts that stay the same until the next release, such as the list of resources and pages that the panel [discovers](../panels/index.md#adding-pages-to-a-panel). Run it [in each release](deployment.md#building-the-application). To cache the panel alone, use `php artisan halogen:cache`. To delete that cache, use `php artisan halogen:clear`.

Turn on [OPcache](https://www.php.net/manual/en/book.opcache.php) too, so that PHP doesn't read its files again for each request.

[Laravel Octane](https://laravel.com/docs/octane) goes further and keeps your application in memory between requests. The panel runs on it without a change. Since a worker lives through many requests, memory can build up before PHP clears it. Two settings of Octane limit this:

- The `CollectGarbage` listener makes PHP clear that memory once the worker uses more megabytes than the `garbage` option allows, which is 50 by default. Octane's `config/octane.php` lists it under `OperationReleased` as a comment, so uncomment it to turn it on.
- Octane restarts a worker after 500 requests. To change this number, use `php artisan octane:start --max-requests=250`.
:::

:rust[Browsers]:go[Browsers]:php[With the [right headers](deployment.md#using-a-cdn), browsers] keep the panel's scripts and fonts for a year. This applies to a file whose address changes with its content, through its name or an `id` at the end. For any other file, the browser asks each time whether it has changed.

If a proxy stands in front of your application, let the `ETag` and `Vary` headers through, and leave the compression as it is.:php[ Halogen compresses its pages itself, unless PHP's `zlib.output_compression` is on.]

:::warning
Never let a proxy or a CDN cache the panel's pages. They hold one user's data, and the next visitor would see it. [Using a CDN](deployment.md#using-a-cdn) lists what it may keep.
:::

## Rendering on the server [#server-rendering]

By default, the browser draws the panel after its scripts arrive. You may draw the first page on the server instead, so that your team sees it sooner:

::include[../../rust/examples/shop/docs/test-and-deploy/src/performance.rs#test-and-deploy/performance/server-rendering-panel]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/performance/server-rendering/admin/panel.go#test-and-deploy/performance/server-rendering-panel]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Production/ServerRendering/AdminPanelProvider.php#test-and-deploy/performance/server-rendering-panel]{meta='title="app/Providers/AdminPanelProvider.php"'}

:::rust
The renderer's script for Node adds a few megabytes to your application, so you turn it on with the `ssr` feature of its crate:

```sh
cargo add halogen-{renderer} --features ssr
```
:::

:::go
The renderer's script for Node adds a few megabytes to your application, so it is in a package of its own. Import the one of your renderer:

| Renderer | Package |
|---|---|
| React | `halogenhq.dev/halogen/react/ssr` |
| Vue | `halogenhq.dev/halogen/vue/ssr` |
| Svelte | `halogenhq.dev/halogen/svelte/ssr` |
:::

:::rust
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
:::

:::go
You also need Node 26 or later beside your application. Turn on server rendering in the environment:

```ini
INERTIA_SSR=true
```

With each release, write the script that Node runs, and restart Node:

```sh
./shop halogen:ssr
node bootstrap/ssr/app.js
```

Keep Node running with your process manager. It listens on `127.0.0.1:13714`, and `GET /health` tells you whether it is up. If it runs somewhere else, set its address in `INERTIA_SSR_URL`.
:::

:::php
You also need Node 26 or later beside your application. With each release, write the script that Node runs, and restart Node:

```sh
php artisan halogen:ssr
php artisan inertia:start-ssr
```

Keep the second command running with your process manager. Node listens on `127.0.0.1:13714`, and `php artisan inertia:check-ssr` tells you whether it is up. If it runs somewhere else, set its address in `INERTIA_SSR_URL`.

The first command writes to `bootstrap/ssr`. Add this directory to your `.gitignore`.

A page waits for Node before it reaches the browser. Set `INERTIA_SSR_TIMEOUT` to the number of seconds after which the browser should draw the page instead. To turn server rendering off in one environment, set `INERTIA_SSR_ENABLED` to `false`.

While Vite's development server runs, the browser draws the panel.
:::

:::warning
Never open this port to the internet. Node receives everything your users see.
:::

The server draws only the first page of a visit. This works for the dashboard, your [pages with a form](../panels/custom-pages.md), the pages of a resource and the activity log. The browser still draws the login, the error pages, the pages you wrote as components and every custom component. If Node doesn't answer, the browser draws the whole page.

:::rust
If your application already renders pages of its own, the command keeps your `app.js`. In it, pass each page whose name starts with `Halogen/` to `halogen.render(page)` from the `halogen.js` beside it. In Vite, use `output.entryFileNames` to keep the name `app.js`.
:::

:::go
If your application already renders pages of its own, the command keeps your `app.js`. In it, pass each page whose name starts with `Halogen/` to `halogen.render(page)` from the `halogen.js` beside it. In Vite, use `output.entryFileNames` to keep the name `app.js`.
:::

:::php
If your application already renders pages of its own, the command keeps your script, such as `bootstrap/ssr/ssr.js`. In it, pass each page whose name starts with `Halogen/` to `halogen.render(page)` from the `halogen.js` beside it. Build your script first, because Vite empties the folder.
:::

All panels that use this must share one renderer. If you wrote your own, it has to [bring a script for Node](../shared/renderer-contract.md#render-on-the-server).

## Available methods

These methods go on a table:

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Count | `count_limit`, `simple_paginate` | `CountLimit`, `SimplePaginate` | `countLimit`, `simplePaginate` | Stop counting at a limit, or don't count. |
| Deep pages | `cursor_paginate` | `CursorPaginate` | `cursorPaginate` | Continue from the last record shown. |
| Search | `search_mode` | `SearchMode` | `searchMode` | Choose a search that uses an index. |
| Loading | `lazy_loaded` | `LazyLoaded` | `lazyLoaded` | Show the page before its records. |
| Selection | `max_selectable_records` | `MaxSelectableRecords` | `maxSelectableRecords` | Limit how many records a bulk action runs on. |

The first of these goes on a column, and the other two on a widget:

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Column | `lazy` | `Lazy` | `lazy` | Load an expensive column after the rest. |
| Cache | `cache` | `Cache` | `cache` | Keep a widget's result for a while. |
| First page | `eager` | `Eager` | `eager` | Send a widget with the page. |

These go on a select, an export, a resource and the panel:

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Options | `options_limit`, `preload` | `OptionsLimit`, `Preload` | `optionsLimit`, `preload` | Choose how many options load, or send them with the page. |
| Export | `max_rows`, `queued` | `MaxRows`, `Queued` | `maxRows`, `queued` | Choose when an export runs on the queue. |
| Whole records | `without_projection` | `WithoutProjection` | | Send every column of a record. |
| Server rendering | `ssr` | `SSR` | `ssr` | Draw the first page on the server. |
