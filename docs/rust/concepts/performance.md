---
title: Performance
description: How prop loading, pagination, search indexes and code splitting affect request costs, and how build budgets and benchmarks measure them.
type: explanation
related:
  - tables/large-tables
  - tables/pagination
  - deployment/performance
  - concepts/request-lifecycle
---

A list spends time querying records, transferring props and loading the JavaScript that draws them. Halogen controls each of those costs on its own. Choose the controls that fit how users browse the data, then measure the requests they make.

## Work on each visit

Every request passes through middleware and access checks. Lazy props evaluate only the work that the visit asks for: reloading the bell's unread count doesn't fetch orders. Props that read the same list share one request-local result.

A full visit to the orders list supplies the records, the row abilities, the query state and the heading's data. Tab badge counts arrive in a deferred request. Widgets have their own data props: deferred widgets load after the page, charts wait until they're visible by default, and eager widgets arrive with the page. Resource schemas, navigation, user-menu data and translations are reusable Inertia props whose keys reflect their scope.

Relationship filter options live outside the reusable resource schema. A full list visit reads them, and a records-only reload can leave them out. Beyond the option limit, 50 by default, relationship filters search on the server. Selected relationship labels are fetched together, and relationship columns eager-load their related values instead of querying for every row.

## Counting and paging

The default pager counts the matching records and offers numbered pages. Large lists can bound that count or use navigation that needs no total:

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

Page turns within the same list query can carry the counted total and skip another count. Totals are exact or explicitly capped; none of these modes uses the database's statistical estimates. [Paginate and count](../tables/pagination.md) explains their constraints.

## Search and indexes

`SearchMode::Contains` finds search words inside text columns. Folding ignores case and accents by default where the engine supports it; SQLite's `like` folds ASCII case only. A search of a numeric or other typed column matches the values that decode as the column's type.

Contains matching can scan many rows. The indexed modes take other access paths:

- `SearchMode::Trigram` uses a PostgreSQL trigram index for contains matching. Other engines keep the contains behavior.
- `SearchMode::FullText` searches a full-text index, through FTS5 on SQLite. Relevance orders the results until a user sort overrides it.
- `SearchMode::Engine` retrieves at most 1,000 keys from the model's search engine, then applies the resource's scope.

Search input is truncated to 1,000 characters. With term splitting on, a quoted phrase counts as one term, and input of more than 50 terms is searched as a whole instead of split. Maintain the indexes that the chosen mode needs. [Keep large tables fast](../tables/large-tables.md) covers their configuration and each engine's requirements.

## Work per record

The default page-size choices are 10, 25, 50 and 100 records. A table can configure other sizes, bounded by its `max_selectable_records`, which defaults to 1,000. That setting also bounds bulk selections, so 100 is the largest default choice, not a hard page limit.

Bulk operations load and authorize each record, perform each permitted operation and emit its event. Their cost grows with the selection, because records can have different policies and side effects.

Exports walk the list's sort and record key with keyset paging, which avoids ever deeper offsets. A CSV export streams up to its row cap, 50,000 by default and set through `ExportAction::max_rows`. Larger exports, XLSX exports and exports configured to queue run in background jobs and deliver a download link through a database notification. Without database notifications, an export above the streaming cap is refused with a request to narrow it. Indexes still decide what following the sort and filters costs.

## Browser loading and budgets

Dynamic imports and `React.lazy` split the renderer into pages and optional UI. Page components load on their first visit; modal forms, charts and editors load when needed. Record rows load with the table grid, while expansion controls and their infolist renderer load from a separate module when shown. Each icon has its own chunk, and content-versioned URLs allow immutable browser caching.

The `size-limit` entries in `packages/react/package.json` hold the authoritative gzip budgets:

| Measured group | Limit |
|---|---|
| Shell shared by every page | 132.4 kB |
| Posts list's page and table | 34.7 kB |
| Posts list's whole first load | 346.6 kB |

CI checks these configured file groups. They describe the reference posts list, not every possible panel page, and the whole-load globs can also take in matching chunks that load later.

## Request benchmarks

The `panel` benchmark in [`rust/examples/demo/benches/panel`](https://github.com/halogenhq/halogen/tree/main/rust/examples/demo/benches/panel) measures The Forge through routing, middleware, policies and the database, with no network socket. The `bench` workflow runs release builds at 10,000 and 1,000,000 rows on PostgreSQL, MySQL, MariaDB and SQLite, and local runs default to 10,000 rows. The cases cover search, sorting, filtering, deep paging, edits, saves, bulk deletion, notification reloads, exports and the dashboard.

Reports give p50 and p99 latency, query counts, response sizes, peak heap and the page's initial JavaScript. A pull request is compared with the main branch's report for the same engine when that baseline exists. The comparison rejects extra queries, response-body or gzipped bundle growth over 5%, heap growth over 25%, and median latency growth over the configured tolerance, 30% by default. Heap and latency failures also need absolute increases over 256 KB and 5 ms. The `accept-bench-regression` label accepts an intended regression.

Run it from the repository's `rust/` workspace against a dedicated benchmark database:

```shell
DATABASE_URL=postgres://127.0.0.1/halogen_bench BENCH_ROWS=10000,1000000 \
    cargo bench -p halogen-demo --bench panel
```

:::warning
The benchmark empties its database. Use a dedicated database whose name contains `bench`.
:::

[Halogen and its alternatives](../getting-started/alternatives.md) covers comparisons between releases. [Tune performance](../deployment/performance.md) applies these measurements to application queries and deployment settings.

## Why it works this way

Lazy, deferred and reusable Inertia props cut query and transfer work while keeping the page's request contract. Standard code splitting cuts the initial JavaScript. Explicit pagination and search modes put the database's choices in the table declaration.

Exact counting supplies the total that a complete numbered pager needs. A count cap, a simpler pager or cursor navigation lets a large table pick another cost to suit its users.

Per-record authorization and events keep record-dependent rules and listeners intact. Halogen bounds selections and measures the extra work in benchmarks, so its cost stays open to review.

## See also

- How-to: [Keep large tables fast](../tables/large-tables.md)
- How-to: [Paginate and count](../tables/pagination.md)
- How-to: [Tune performance](../deployment/performance.md)
- Concept: [How a panel handles a request](request-lifecycle.md)
