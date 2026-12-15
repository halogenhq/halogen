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

Measure a slow panel visit before changing it. Use [request traces](observability.md#export-traces) to separate time in the database from authorization, validation and writes. Compare the result with [how the panel loads data](../concepts/performance.md).

## Find the slow part

Run [the doctor](doctor.md) on representative data. Check the resource and action on slow spans. At 100,000 rows the doctor calls out searches and exact counts. Inspect the database plan yourself to see which indexes the query actually uses.

## Index what the lists sort and look up

Cover foreign keys used by counts and relationship filters. Check the default ordering as well as user-selectable sorts. For lists scoped by tenant and parent, put those equality columns ahead of the sort column. Compare the plan for an unfiltered list with the filters users choose most often.

## Count large lists with a limit

This `OrderResource` has a required number field and a two-column table. It searches by number, sorts by placement time descending and caps the count at 10,000.

::include[../../../rust/examples/shop/docs/deployment/src/performance.rs#deployment/performance/1]{meta='title="src/admin/resources/orders.rs"'}

The count reads at most 10,001 matching keys. The extra key distinguishes an exact total from a lower bound. A page-only reload can reuse the total.

| Pagination | Total | Navigation |
|---|---|---|
| Default | Exact | Numbered pages |
| `count_limit(10_000)` | Exact through 10,000, then `10,000+` | Above the cap, previous and next without a last page |
| `simple_paginate()` | None | Previous and next |
| `cursor_paginate()` | None | Move by cursor through a stable order without deep offsets |

Choose a cap only with counted pagination. Simple and cursor modes skip the count.

## Search large lists through an index

A B-tree can still leave a contains search scanning rows. Match the search mode to an index and check the plan for a typical term.

| Mode | Query behavior |
|---|---|
| `SearchMode::Trigram` | The order list above can use a PostgreSQL trigram index for substring matches. Other engines use contains matching. |
| `SearchMode::FullText` | Use the engine's full-text index and relevance ordering until the user chooses a sort. |
| `SearchMode::Engine` | Retrieve up to 1,000 keys through the model's search engine before applying resource scope. |

## Send only what a page shows

Keep projection on. It selects the route key, record title, displayed attributes and required relation keys. Related values need only their display keys and titles. `without_projection` sends whole serialized records, including hidden columns, and raises a doctor finding.

Use partial reloads for independent changes. List and record props evaluate on request. Inertia reuses the resource schema as a once prop keyed by its visible hash. Navigation reuse accounts for the user, tenant, locale, messages and application run.

Selects fetch choices when opened. With `preload()` they load ahead of time, up to 50 by default.

## Load widgets after the page, and cache the slow ones

In `ShopDashboard::widgets`, load `ShopOverview` eagerly, cache `RevenuePerWeek` and leave `OrdersByStatus` on its default loading schedule.

::include[../../../rust/examples/shop/docs/deployment/src/performance.rs#deployment/performance/2]{meta='title="src/admin/dashboard.rs"'}

Widgets defer data by default. Charts wait until visible. Each widget loads in a request of its own, beside the others, so a dashboard can use as many database connections as it shows widgets. The revenue value stays fresh for ten minutes. Until it reaches one hour old, the panel can show it while recomputing in the background.

The cache key accounts for widget type, filters, user, location, table query and tenant ownership scope. Compare query count and latency on a cold load and a repeat visit.

## Use the panel's asset caching and compression

Keep authenticated pages out of shared proxy caches. Content-hashed chunks, fonts and icons have a one-year immutable cache. Fixed-name entries and shared modules need the matching hash query for immutable caching. Otherwise they use `no-cache`.

Eligible HTML, Inertia responses and assets use Brotli or gzip. The compressor skips known bodies under 32 bytes, gRPC, event streams, non-SVG images and CSV, including streamed exports. An outer layer skips already compressed responses.

Keep optional controls in dynamic imports. Modal forms load on opening. The renderer's gzip limits are 135.6 kB for the shell, 36 kB for the reference posts page and table, and 357.8 kB for the full first load. These file groups can include chunks loaded later. Use browser requests to measure your own page.

## See also

- Reference: [Production checklist](checklist.md)
- Testing: [Test events and collaboration](../testing/events-and-notifications.md)
- Explanation: [Security boundaries and responsibilities](../concepts/security.md)
