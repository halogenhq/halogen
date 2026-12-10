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

A list spends time querying records, transferring props and loading the JavaScript that draws them. Halogen controls those costs separately. Choose controls that fit how users browse the data, then measure the requests they make.

## Work on each visit

Every request passes through middleware and access checks. Lazy props evaluate the work requested by the visit: reloading the bell's unread count doesn't fetch orders. Props that read the same list share a request-local result.

A full orders-list visit supplies records, row abilities, query state and heading data. Tab badge counts arrive in a deferred request. Widgets have independent data props: deferred widgets load after the page, charts wait until visible by default, and eager widgets arrive with the page. Resource schemas, navigation, user-menu data and translations use reusable Inertia props with keys that reflect their scope.

Relationship filter options live outside the reusable resource schema. A full list visit reads them; a records-only reload can omit them. Beyond the option limit, 50 by default, relationship filters use server search. Selected relationship labels are fetched together, and relationship columns eager-load related values instead of querying for every row.

## Counting and paging

The default pager counts matching records and offers numbered pages. Large lists can bound that count or use navigation that needs no total:

| Mode | Pager | Database work |
|---|---|---|
| Exact, the default | Numbered pages and total | Counts all matching records |
| `simple_paginate()` | Previous and next | Fetches no total count |
| `cursor_paginate()` | Previous and next by cursor | Avoids a total count and deep offsets |
| `count_limit(n)` | Numbered pages through the cap; previous/next and a capped total beyond it | Counts a subquery containing at most `n + 1` matching keys |

For example, cap the customers list's count at 10,000:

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

Page turns within the same list query can carry the counted total to avoid another count. Totals are exact or explicitly capped; these modes don't use database-statistics estimates. [Paginate and count](../tables/pagination.md) explains their constraints.

## Search and indexes

`SearchMode::Contains` finds search words inside text columns. Folding ignores case and accents by default where the engine supports it; SQLite's `like` folds ASCII case only. Searches of numeric and other typed columns match values that decode as the column's type.

Contains matching can scan many rows. Indexed modes offer other access paths:

- `SearchMode::Trigram` uses a PostgreSQL trigram index for contains matching. Other engines keep contains behavior.
- `SearchMode::FullText` searches a full-text index, using FTS5 on SQLite. Relevance determines order until a user sort overrides it.
- `SearchMode::Engine` retrieves at most 1,000 keys from the model's search engine, then applies the resource's scope.

Search input is truncated to 1,000 characters. With term splitting enabled, quoted phrases count as one term; input containing more than 50 terms is searched as a whole rather than split. Maintain the indexes required by the selected mode. [Keep large tables fast](../tables/large-tables.md) covers configuration and engine requirements.

## Work per record

Default page-size choices are 10, 25, 50 and 100 records. A table can configure other sizes, bounded by its `max_selectable_records`, which defaults to 1,000. That setting also bounds bulk selections; 100 is the largest default page-size choice rather than a hard page limit.

Bulk operations load and authorize records individually, perform each permitted operation and emit its event. Their cost grows with selection size because records can have different policies and side effects.

Exports traverse the list's sort and record key with keyset paging, avoiding progressively deeper offsets. CSV exports can stream up to their row cap, 50,000 by default, configurable through `ExportAction::max_rows`. Larger exports, XLSX exports and exports configured to queue run in background jobs and deliver a download link through a database notification. Without database notifications, an export above the streaming cap is refused with a request to narrow it. Indexes still determine the cost of following the sort and filters.

## Browser loading and budgets

Dynamic imports and `React.lazy` split the renderer into pages and optional UI. Page components load on their first visit; modal forms, charts and editors load when needed. Record rows load with the table grid, while expansion controls and their infolist renderer load from a separate module when shown. Icons have individual chunks, and content-versioned URLs support immutable browser caching.

The authoritative gzip budgets are the `size-limit` entries in `packages/react/package.json`:

| Measured group | Limit |
|---|---|
| Shell shared by every page | 132.4 kB |
| Posts list's page and table | 34.7 kB |
| Posts list's whole first load | 346.5 kB |

CI checks these configured file groups. They describe the reference posts list, rather than every possible panel page; the whole-load globs can also include matching chunks used later.

## Request benchmarks

`examples/demo/benches/panel` measures The Forge through routing, middleware, policies and the database, without a network socket. The `bench` workflow runs release builds at 10,000 and 1,000,000 rows on PostgreSQL, MySQL, MariaDB and SQLite. Local runs default to 10,000 rows. Cases cover search, sorting, filtering, deep paging, edits, saves, bulk deletion, notification reloads, exports and the dashboard.

Reports include p50 and p99 latency, query counts, response sizes, peak heap and initial page JavaScript. Pull requests compare against the main branch's report for the same engine when that baseline is available. The comparison rejects extra queries, response-body or gzipped bundle growth over 5%, heap growth over 25%, and median latency growth over the configured tolerance, 30% by default. Heap and latency failures also require absolute increases over 256 KB and 5 ms respectively. The `accept-bench-regression` label permits an intentional regression.

Run against a dedicated benchmark database:

```shell
DATABASE_URL=postgres://127.0.0.1/halogen_bench BENCH_ROWS=10000,1000000 \
    cargo bench -p halogen-demo --bench panel
```

:::warning
The benchmark empties its database. Use a dedicated database whose name contains `bench`.
:::

[Halogen and its alternatives](../project/alternatives.md) covers release comparisons. [Tune performance](../production/performance.md) applies these measurements to application queries and deployment settings.

## Why it works this way

Lazy, deferred and reusable Inertia props reduce query and transfer work while retaining the page's existing request contract. Standard code splitting reduces initial JavaScript. Explicit pagination and search modes put database choices in the table declaration.

Exact counting supplies the total required by a complete numbered pager. A count cap, simpler pager or cursor navigation lets a large table choose a different cost according to its users' needs.

Per-record authorization and events preserve record-dependent rules and listeners. Halogen bounds selections and measures the extra work in benchmarks so that its cost can be reviewed.

## See also

- How-to: [Keep large tables fast](../tables/large-tables.md)
- How-to: [Paginate and count](../tables/pagination.md)
- How-to: [Tune performance](../production/performance.md)
- Concept: [How a panel handles a request](request-lifecycle.md)
