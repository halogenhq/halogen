---
title: Performance
description: Find slow queries, bound list work and decide whether rendering the first document on the server helps your users.
type: how-to
related:
  - test-and-deploy/doctor
  - tables/search
  - tables/relationship-columns
  - widgets
  - resources/exports
---

Time the first visit and a change of filter separately. Compare the request trace, SQL plans, response bytes and time until someone can type. Use the same role, tenant and data size for both runs.

Shop lists recent orders first. Separate the cost of sorting them from counting matches and searching order numbers.

::include[../../rust/examples/shop/docs/test-and-deploy/src/performance.rs#test-and-deploy/performance/1]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/performance/admin/orders.go#test-and-deploy/performance/1]{meta='title="admin/orders.go"'}

## Where the time goes

Use [request spans](doctor.md#observability) to separate policy checks, validation, queries and writes. If query counts grow with the page size, look for a relationship or an authorization check that reads once per record. Check :rust[`navigation_with`, `view_any`]:go[`NavigationFunc`, `ViewAny`] and badges even when the list query is fast.

Limit a broad customer count. Time the count and the first page independently. Include [tab badges](../tables/saved-views.md#tabs) and summaries over all matches.

::include[../../rust/examples/shop/docs/test-and-deploy/src/performance.rs#test-and-deploy/performance/performance-1]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/performance/performance/admin/customers.go#test-and-deploy/performance/performance-1]{meta='title="admin/customers.go"'}

Keep record projection enabled. Use partial reloads for changing data. Avoid preloading a large relationship select. Compare response sizes with and without the field's choices.

| Option | Rust | Go | Does |
|---|---|---|---|
| Choice list | `preload`, `options_limit` | `Preload`, `OptionsLimit` | Loads options up front or limits results. |
| Single column | `lazy` | `Lazy` | Defers an expensive [column](../tables/relationship-columns.md#lazy). |
| Widget | `eager`, `cache` | `Eager`, `Cache` | Includes data immediately or reuses a result. |
| Selection | `max_selectable_records` | `MaxSelectableRecords` | Bounds a selection. |
| Export | `max_rows`, `queued` | `MaxRows`, `Queued` | Limits the export or hands work to [workers](workers.md). |

Load a headline figure eagerly if it's cheap. For weekly revenue, serve cached data for ten minutes, then refresh in the background until the hour ends.

::include[../../rust/examples/shop/docs/test-and-deploy/src/performance.rs#test-and-deploy/performance/2]{meta='title="src/admin/dashboard.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/performance/admin/dashboard.go#test-and-deploy/performance/2]{meta='title="admin/dashboard.go"'}

Hashed chunks and fonts can stay cached for a year. Fixed filenames need the matching version query for immutable caching. At the proxy, preserve `ETag` and `Vary: Accept-Encoding` for assets. Check `Content-Encoding` in the browser. Keep authenticated documents and Inertia responses out of shared caches.

Compare your measurements with [The Forge's benchmark reports](https://github.com/halogenhq/halogen/actions/workflows/bench.yml). Check the plan with your own distribution of statuses and dates.

## Large tables

Compare the plans for all orders and a single status tab. Shop indexes `placed_at` for the first and puts `status` before `placed_at` for the second. Include the tenant or parent first when every query constrains it.

::include[../../rust/examples/shop/database/migrations/0001_01_01_000006_create_orders_table.rs#test-and-deploy/performance/large-tables-1]{meta='title="database/migrations/0001_01_01_000006_create_orders_table.rs"'}

::include[../../go/examples/shop/database/migrations/migrations.go#test-and-deploy/performance/large-tables-1]{meta='title="database/migrations/migrations.go"'}

### Bound the count

On numbered pages, :rust[`count_limit`]:go[`CountLimit`] stops after one match beyond the limit. At 10,001 matches the footer reports a lower bound and drops the last-page link. The cap also applies to tab badges.

::include[../../rust/examples/shop/docs/test-and-deploy/src/performance.rs#test-and-deploy/performance/large-tables-2]

::include[../../go/examples/shop/docs/test-and-deploy/performance/large-tables/admin/customers.go#test-and-deploy/performance/large-tables-2]{meta='title="admin/customers.go"'}

Use :rust[`simple_paginate`]:go[`SimplePaginate`] and omit the badges to skip counting. Deep offsets still skip earlier rows. For long histories, resume from a cursor. Index the sort columns and tie-breaker. Choose [non-null sort and group values](../tables/search.md#keep-a-cursor-stable).

::include[../../rust/examples/shop/docs/test-and-deploy/src/performance.rs#test-and-deploy/performance/large-tables-3]

::include[../../go/examples/shop/docs/test-and-deploy/performance/large-tables/admin/orders.go#test-and-deploy/performance/large-tables-3]{meta='title="admin/orders.go"'}

### Match the search index to the query

Use :rust[`search_mode`]:go[`SearchMode`] with a PostgreSQL [trigram index](../tables/search.md#trigram) for part of an email address. Index the expression the query compares.

::include[../../rust/examples/shop/docs/test-and-deploy/src/performance.rs#test-and-deploy/performance/large-tables-4]

::include[../../go/examples/shop/docs/test-and-deploy/performance/large-tables/admin/customers.go#test-and-deploy/performance/large-tables-4]{meta='title="admin/customers.go"'}

For words, use [full-text search](../tables/search.md#fulltext). A stored PostgreSQL vector avoids parsing descriptions again for ranking. For an external index, use [engine search](../tables/search.md#engine).

### Show the list before its records

Use :rust[`lazy_loaded`]:go[`LazyLoaded`] to show filters while a partial reload fetches rows. Infinite lists and relation managers reject this option.

::include[../../rust/examples/shop/docs/test-and-deploy/src/performance.rs#test-and-deploy/performance/large-tables-5]

::include[../../go/examples/shop/docs/test-and-deploy/performance/large-tables/admin/customers.go#test-and-deploy/performance/large-tables-5]{meta='title="admin/customers.go"'}

Check that the first response omits `records` to prove deferral. The load helper alone also accepts a table whose rows arrived immediately.

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/performance.rs#test-and-deploy/performance/large-tables-8]{meta='title="tests/customers.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/performance/large-tables/tests/customers_test.go#test-and-deploy/performance/large-tables-8]{meta='title="tests/customers_test.go"'}

## Server rendering

Server rendering is off by default. It can show rows sooner on a full page load. The browser still needs the bundle for interaction. Visits inside the panel still use JSON. Measure the extra document size and Node process memory alongside first paint.

::include[../../rust/examples/shop/docs/test-and-deploy/src/performance.rs#test-and-deploy/performance/server-rendering-panel]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/performance/server-rendering/admin/panel.go#test-and-deploy/performance/server-rendering-panel]{meta='title="admin/panel.go"'}

Choose a renderer with `ssr.js` and set `INERTIA_SSR=true`. After building your frontend, run the release binary's `halogen:ssr` command before starting the application. Supervise the generated entry on each host with Node 26 or later.

```sh
node bootstrap/ssr/app.js
```

Keep the process private. It receives each user's props. Check `GET /health` on `127.0.0.1:13714`. :go[Set `INERTIA_SSR_URL` for a separate private endpoint.]

If your application supplies `app.js`, keep that output name and route `Halogen/` components to `halogen.render(page)` from the adjacent `halogen.js`. Use Vite’s `output.entryFileNames` to keep `app.js`. The command preserves your entry. Account pages, errors and custom pages still render in the browser. Restart Node after each build so `halogen.json` matches the assets and catalogs. If rendering fails, the browser draws the page. Check the process log and [doctor](doctor.md).
