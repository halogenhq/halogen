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

The panel repeats middleware and access checks for every protected request. Lazy prop closures then limit work to the values the visit asks for. A bell-only reload doesn't query the orders list.

A full list response includes records, query state and per-row abilities. Tab counts arrive in a deferred request, each one count query that reads no record. Widgets have independent data props: eager widgets arrive with the page, while charts can wait until visible. A lazy computed column's values arrive in a request of their own, for the rows in view that wait for them.

Reusable Inertia props keep the schema and the navigation from being sent again. Relationship filter options stay request data, because their permitted choices depend on the visit. Selected labels load together, one `in (..)` query rather than one per selected value.

## Counts and pagination

Exact pagination counts the matching records and supports numbered pages. Other choices trade that total for less database work:

| Choice | Result |
|---|---|
| Default pagination | Exact total and numbered pages |
| `simple_paginate` | Previous and next without a total |
| `cursor_paginate` | Cursor navigation without deep offsets |
| `count_limit` | Exact totals within a cap, bounded counting above it, for the list and its tab badges |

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

A capped total reads as capped, "10000+", rather than as an estimate that looks exact. The count reads at most one record past the cap, so its cost stops growing with the table. Page turns reuse the earlier count within the same query. Counts remain work even when a page contains few records.

Default page-size choices are 10, 25, 50 and 100. `max_selectable_records` defaults to 1,000 and bounds configured larger choices and bulk selections. Raising a limit increases the records whose values and abilities the server may compute.

## Search and related records

Contains search may scan a large table. Trigram and full-text modes use their engine's index support; external search retrieves a bounded key set before applying the resource's scope. A user-selected sort can change the plan again.

Search input is bounded to 1,000 characters. Term splitting also has a limit, and an over-limit input is searched whole. These protections limit input processing, not database cost. Maintain indexes for the selected search mode and common filters.

A [relationship column](../tables/relationship-columns.md) through a `#[belongs_to]` relation reads the shown column alone, through the relation with its owner key and filter, so a list of orders reads its customers' names and never their other columns. Count, presence, sum and average columns are aggregates of the same kind. Each aggregate is a subquery of the list's own query, or, when that query joins another table, as a sort by a relationship does, one query for the page. A relationship through another kind of relation, or over a column whose type doesn't order, loads the related records of the page in one batched query. Avoid application closures that query the database once per row, and inspect the actual query count when combining these features.

The list's own records are model reads: the query selects every column of the model, since the policy, the hooks and the computed columns receive the whole record. Keep large text and binary columns on a related model when a list never shows them.

Bulk operations authorize and write each selected record, with per-record events. Their work grows with the selection's size. Exports need their own row caps and queue configuration; moving an export to a worker changes where its cost occurs.

## Browser loading and published measurements

The renderer uses dynamic imports for pages and optional controls. Editors, charts and modal content load on demand. Content-versioned asset URLs allow immutable caching between visits.

The budget definitions in [`packages/react/package.json`](https://github.com/halogenhq/halogen/blob/main/packages/react/package.json) identify the measured file groups. Treat those limits as checks on the reference page, rather than a transfer promise for every custom panel.

The Forge's [`panel` benchmark](https://github.com/halogenhq/halogen/tree/main/rust/examples/demo/benches/panel) exercises routing, middleware, authorization and the database without a network socket. It covers lists, searches, writes, exports and dashboard work at configured data sizes. Reports include latency distributions, query counts, response sizes and memory.

Run a benchmark from the Cargo workspace with a dedicated database:

```shell
DATABASE_URL=postgres://127.0.0.1/halogen_bench BENCH_ROWS=10000,1000000 \
    cargo bench -p halogen-demo --bench panel
```

Use comparable data, build settings and database state when judging a difference. A benchmark excludes the browser and the network; measure those separately for a user-visible diagnosis.

## Why it works this way

Partial visits and deferred props use Inertia's loading primitives, while database choices stay explicit in table declarations. You reduce work without maintaining a second cache protocol.

Per-record policies cost more than a single broad permission check. Halogen accepts that cost to keep record-dependent rules. A small result set with expensive abilities can still be slow; a large table with indexed cursor navigation has bounded page work.

A related record's column is read as an aggregate through the declared relation because a list shows one column of it, and the relation's owner key and filter say which record that is. The list's own records stay whole models because your policy and hooks take the model. Filament's Eloquent queries select every column of both by default, and its PHP request lifecycle differs, so a request count alone isn't a useful comparison. Compare the complete task, its permitted records and its transferred data.

## See also

- How-to: [Keep large tables fast](../tables/large-tables.md)
- How-to: [Paginate and count](../tables/pagination.md)
- How-to: [Tune production performance](../deployment/performance.md)
- Reference: [Relationship and aggregate columns](../tables/relationship-columns.md)
