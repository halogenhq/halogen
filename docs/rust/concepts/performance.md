---
title: Where a panel spends its time
description: Understand query, prop-transfer and browser costs before choosing pagination, search, loading and measurement controls.
type: explanation
related:
  - tables/large-tables
  - tables/pagination
  - deployment/performance
  - concepts/request-lifecycle
---

Panel latency includes database queries, authorization, prop serialization, network transfer and browser rendering. Improving one stage doesn't remove the others. Measure a representative visit with the real scopes, sorts and fields before choosing a tuning option.

## Work requested by a visit

The panel repeats middleware and access checks for every protected request. Lazy prop closures then limit work to the values the visit asks for. A bell-only reload doesn't need to query the orders list.

A full list response includes records, query state and per-row abilities. Tab counts can arrive in a deferred request. Widgets have independent data props: eager widgets arrive with the page, while charts can wait until visible.

Reusable Inertia props reduce retransmission of schemas and navigation. Relationship filter options remain request data because their permitted choices depend on the visit. Selected labels are loaded together rather than one request per selected value.

## Counts and pagination

Exact pagination counts matching records and supports numbered pages. Other choices trade that total for less database work:

| Choice | Result |
|---|---|
| Default pagination | Exact total and numbered pages |
| `simple_paginate` | Previous and next without a total |
| `cursor_paginate` | Cursor navigation without deep offsets |
| `count_limit` | Exact totals within a cap, bounded counting above it |

This resource bounds the count at 10,000:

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


A capped total is presented as capped, rather than an estimate disguised as an exact count. Page turns can reuse the earlier count within the same query. Counts remain work even when a page contains few records.

Default page-size choices are 10, 25, 50 and 100. `max_selectable_records` defaults to 1,000 and bounds configured larger choices and bulk selections. Raising a limit increases the records whose values and abilities the server may need to compute.

## Search and related records

Contains search may scan a large table. Trigram and full-text modes use their engine's index support; external search retrieves a bounded key set before applying resource scope. A user-selected sort can change the plan again.

Search input is bounded to 1,000 characters. Term splitting also has a limit, and an over-limit input is searched whole. These protections limit input processing, not database cost. Maintain indexes for the selected search mode and common filters.

Relationship columns eager-load values, and count columns aggregate related records. Avoid adding application closures that make a separate database query for every row. Inspect the actual query count when combining those features.

Bulk operations authorize and write each selected record, with per-record events. Their work grows with selection size. Exports need their own row caps and queue configuration; moving an export to a worker changes where its cost occurs.

## Browser loading and published measurements

The renderer uses dynamic imports for pages and optional controls. Editors, charts and modal content can load on demand. Content-versioned asset URLs allow immutable caching between visits.

The budget definitions in [`packages/react/package.json`](https://github.com/halogenhq/halogen/blob/main/packages/react/package.json) identify the measured file groups. Treat those limits as checks on the reference page, rather than a transfer promise for every custom panel.

The Forge's [`panel` benchmark](https://github.com/halogenhq/halogen/tree/main/rust/examples/demo/benches/panel) exercises routing, middleware, authorization and the database without a network socket. It covers lists, searches, writes, exports and dashboard work at configured data sizes. Reports include latency distributions, query counts, response sizes and memory.

Run a benchmark from the Cargo workspace with a dedicated database:

```shell
DATABASE_URL=postgres://127.0.0.1/halogen_bench BENCH_ROWS=10000,1000000 \
    cargo bench -p halogen-demo --bench panel
```


Use comparable data, build settings and database state when judging a difference. A benchmark excludes the browser and network; measure those separately for a user-visible diagnosis.

## Why it works this way

Partial visits and deferred props use Inertia's loading primitives, while database choices remain explicit in table declarations. That lets you reduce work without maintaining a second cache protocol.

Per-record policies cost more than a single broad permission check. Halogen accepts that cost to preserve record-dependent rules. A small result set with expensive abilities can still be slow; a large table with indexed cursor navigation can have bounded page work.

PHP Filament has a different server rendering lifecycle, so its request count alone isn't a useful comparison. Compare the complete task, its permitted records and its transferred data.

## See also

- How-to: [Keep large tables fast](../tables/large-tables.md)
- How-to: [Paginate and count](../tables/pagination.md)
- How-to: [Tune production performance](../deployment/performance.md)
- Reference: [Search modes](../tables/search.md)
