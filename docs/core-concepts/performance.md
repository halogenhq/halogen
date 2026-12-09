---
title: Performance
description: How prop loading, pagination, search indexes and code splitting affect request costs, and how build budgets and benchmarks measure them.
type: concept
related:
  - tables/large-tables
  - tables/pagination
  - production/performance
  - core-concepts/request-lifecycle
---

A list's cost depends on the queries it runs, the props it transfers and the JavaScript needed to draw it. Halogen provides separate controls for each cost. Choose them according to how users navigate the data, then measure the resulting requests rather than treating every large table alike.

## Work on each visit

A request still runs its middleware and access checks. Lazy props restrict the work needed to answer the visit: a partial reload of the bell's unread count does not fetch orders. Props that need the same records share a request-local result.

On a full orders-list visit, rows, row permissions, query state and heading data arrive first. Deferred tab counts follow. Widgets have their own data props: deferred widgets load after the page, charts load when visible by default, and eager widgets load with the page. Resource schemas, navigation, user-menu data and translations use reusable props keyed by the values that affect them.

Relationship filter options are separate from the cached resource schema. They load on a full visit and can be skipped by a records-only reload. Filters switch to server search beyond their option limit, 50 by default; selected labels are fetched together. Relationship columns eager-load related values rather than querying for every displayed row.

## Counting and paging

Exact pagination counts matching records and displays numbered pages. For large matching sets, a table can avoid that count or cap its work:

| Mode | Pager | Database work |
|---|---|---|
| Exact, the default | Numbered pages and total | Exact count of matching records |
| `simple_paginate()` | Previous and next | No total count |
| `cursor_paginate()` | Previous and next by cursor | No total count or deep offset |
| `count_limit(n)` | Numbered pages below the cap; previous/next and a capped total above it | Reads at most `n + 1` matching keys for the count |

For example, the customers list can cap its count at 10,000:

```rust,standalone_crate {title="src/admin/resources/customers.rs"}
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Customer, CustomerPolicy};

#[halogen::resource(
    model = Customer,
    policy = CustomerPolicy,
    record_title_attribute = Customer::name
)]
impl CustomerResource {
    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((TextInput::new(Customer::name).required().max_length(255),))
    }

    fn table(table: Table<Customer>) -> Table<Customer> {
        table
            .columns((TextColumn::new(Customer::name).searchable().sortable(),))
            .count_limit(10_000)
    }
}
# fn main() {}
```

Paging within the same list query can carry its counted total instead of counting again. The modes use exact results or explicit caps rather than database-statistics estimates. [Paginate and count](../tables/pagination.md) covers their behavior.

## Search and indexes

`SearchMode::Contains` matches words inside searchable text columns. Folding ignores case and accents by default where the database supports it; SQLite's `like` folds ASCII case only. Numeric and other typed columns match values that decode as their type.

Contains searches can require scans. The other modes provide different access paths:

- `SearchMode::Trigram` uses a PostgreSQL trigram index for contains matching; other engines retain contains behavior.
- `SearchMode::FullText` searches a full-text index, including FTS5 on SQLite, and ranks results while no user sort overrides it.
- `SearchMode::Engine` asks the model's search engine for at most 1,000 keys, then applies the resource's scope.

Input is capped at 1,000 search characters and 50 words. The mode must match the indexes you maintain. [Keep large tables fast](../tables/large-tables.md) shows the configuration and engine requirements.

## Work per record

A page contains at most 100 records and a selection processes at most 1,000. Bulk operations load and authorize records individually, then perform each operation and emit its event. Their cost grows with the selection because rules and side effects can differ per record.

Exports use keyset traversal over the list's sort and record key, avoiding offsets that grow with progress. Up to 50,000 rows can stream to a download; larger exports run in the queue and deliver the file through a database notification. Indexes still determine how efficiently the database can follow the sort and filters.

## Browser loading and budgets

The renderer uses dynamic imports and `React.lazy` to split pages and optional UI. A page component loads on first visit; modal forms, charts and editors load when needed. Icons have separate chunks. Content-versioned asset URLs allow immutable browser caching.

The renderer's `size-limit` configuration measures gzip size for the shell, the reference list's page and table, and its full first load. Their configured limits are 131.7 kB, 34.6 kB and 344.13 kB respectively. These are build budgets for those measured groups, rather than a limit on every possible panel page. CI rejects a build that exceeds them.

## Request benchmarks

The benchmark in `examples/demo/benches/panel` exercises the reference application through routing, middleware, policies and the database. It runs release builds with 10,000 and 1,000,000 rows on PostgreSQL, MySQL, MariaDB and SQLite. Cases include lists with search, sorting, filters and deep paging, record edits and saves, bulk deletion, notification reloads, exports and the dashboard.

Reports record p50 and p99 latency, query counts, response sizes, peak heap and page JavaScript. The `bench` workflow retains reports and compares pull requests with the main branch's baseline for the same engine. It rejects additional queries, response or bundle growth over 5%, heap growth over 25%, and median latency growth over the configured tolerance, 30% by default. Heap and latency comparisons also require absolute increases above 256 KB and 5 ms respectively. The `accept-bench-regression` label allows an intentional regression.

[Halogen and its alternatives](../project/alternatives.md) publishes release comparisons. For tuning your own application, [Tune performance](../production/performance.md) connects these measures to indexes, reloads and deployment settings.

```shell
DATABASE_URL=postgres://127.0.0.1/halogen_bench BENCH_ROWS=10000,1000000 \
    cargo bench -p halogen-demo --bench panel
```

:::warning
The benchmark empties its database. Use a dedicated database whose name contains `bench`.
:::

## Why it works this way

Lazy, deferred and reusable Inertia props reduce request and transfer work without a separate endpoint for every fragment. Standard code splitting reduces initial JavaScript, while explicit pagination and search modes expose the database decisions in the table declaration.

Exact counting is the default because a complete numbered pager needs an exact total. A large table can choose a cap, a simpler pager or cursor navigation according to what its users need.

Per-record authorization and events deliberately cost more than a bulk SQL statement. Filament's bulk `deleteAny` check makes a different trade-off. Halogen keeps record-dependent rules and listeners active and bounds selection size; benchmarks make that cost reviewable.

## See also

- How-to: [Keep large tables fast](../tables/large-tables.md)
- How-to: [Paginate and count](../tables/pagination.md)
- How-to: [Tune performance](../production/performance.md)
- Concept: [How a panel handles a request](request-lifecycle.md)
