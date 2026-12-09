---
title: Performance
description: What a panel computes on each request, how partial reloads, counts and search modes keep large tables fast, and the budgets and benchmark that hold them.
type: concept
related:
  - tables/large-tables
  - tables/pagination
  - production/performance
  - core-concepts/request-lifecycle
---

A panel's speed comes down to three questions: how much work each request does on the server, how much data the browser receives, and how much JavaScript it loads first. Halogen answers each with a standard mechanism, Inertia's partial reloads, the database's indexes and counts, and code splitting, and holds the result with budgets that CI checks. This page explains what runs when, and where the costs are.

## What each request computes

A request runs the panel's middleware, asks the access rule once, and builds the page's props. Each prop of the list and record pages is a closure that runs only when the visit asks for it:

- **A full visit** to Shop's orders list computes the records of the page, what the user may do with each, the list's query and the page's heading. The tab counts for Pending and Processing load right after the page, so the rows don't wait for them.
- **A partial reload** computes only the props it names. The bell's unread count reloads alone, without reading a single order.
- **The resource's schema**, the sidebar, the user menu and the translations go to the browser once, which keeps them under a key that changes only when what they hold changes.
- **Widgets** load when they come into view, each with its own request.

The queries themselves stay lean. A relationship filter's options are a prop of their own, read on a full visit and skipped by a partial reload, and a filter over more than 50 related records searches them rather than listing them all. The labels of the selected options load in one `in (..)` query. A relationship column eager-loads its related records rather than querying per row.

## Counting and paging

A list counts its records exactly by default, so its pager can number every page. That is right for most tables, and cheap on a table of thousands. On a table of millions, `COUNT(*)` reads every matching row, so a table chooses another mode:

| Mode | The pager shows | Costs | For |
|---|---|---|---|
| Exact, the default | Every page and the total | One count of every matching row | Tables users page through to the end |
| `simple_paginate()` | Previous and next | No count | Feeds, where the end doesn't matter |
| `cursor_paginate()` | Previous and next, after a cursor | No count and no offset | Deep paging in key order |
| `count_limit(n)` | Pages up to `n`, then "10,000+" | A count that reads at most `n + 1` keys | Large tables that users search and filter |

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

A visit to another page of the same list carries the total it counted, so paging doesn't count again. Halogen never shows an estimate from the database's statistics: each engine keeps them its own way, and they are inexact.

## Searching

A table's search matches each word against its searchable columns, ignoring case and accents, except on SQLite, whose `like` folds the case of ASCII letters alone. How it reaches the database is the table's `search_mode`:

- **`SearchMode::Contains`**, the default, matches each word inside each column. No index can serve a match in the middle of a value, so it scans the rows; fine for thousands, slow for millions.
- **`SearchMode::Trigram`** matches the same way through a trigram index on PostgreSQL.
- **`SearchMode::FullText`** searches a full-text index on every engine, FTS5 on SQLite, and lists the most relevant records first until the user sorts.
- **`SearchMode::Engine`** asks the model's search engine for at most 1,000 keys, then keeps those within the user's scope.

A search is at most 1,000 characters, split into at most 50 words. [Keep large tables fast](../tables/large-tables.md) shows each mode with its index.

## Work per record

Some work grows with the records on purpose. A bulk action loads each selected record, asks the policy for it, writes it and dispatches its event, because the policy and the events are per record. Deleting 50 records is about 200 queries. A selection runs on at most 1,000 records, and a page holds at most 100.

A streamed export pages through the list by keyset, on the list's sort and the record's key, so its cost grows with the rows it writes and not with how deep it is. Up to 50,000 rows stream as the user downloads; a longer export is queued, and its file arrives as a database notification.

## The JavaScript the browser loads

The renderer splits its bundle with the standard tools, dynamic `import()` and `React.lazy`. The shell loads on every page, each page component loads when it is first visited, and what a page doesn't draw at first, an action's modal, a form's fields on a list, a chart, an editor, loads when it is needed. Each icon is a chunk of its own. Every file is served at its content hash and cached as immutable, so a returning user's browser revalidates nothing until a release changes a file.

CI holds the size with `size-limit` budgets, gzip measured, on three parts of the reference list page: the shell every page loads, the list's page and table, and the list's whole first load. A list's first load stays under 150 KB of gzip. A change over a budget fails CI.

## The benchmark

The benchmark in `examples/demo/benches/panel` runs Halogen's reference app with 10,000 and 1,000,000 rows in its largest tables, on PostgreSQL, MySQL, MariaDB and SQLite. Each case sends the request the panel's page sends, through the application's routing, middleware, policies, Halogen and the database, built in release mode: a list plain, searched, sorted, filtered and paged deep, an edit page, a save, a bulk delete of 50 records, the bell's partial reload, an export of the whole list and the dashboard. For each case it records the p50 and p99 latency, the queries run, the payload after gzip, the peak memory, and each page's JavaScript.

The `bench` workflow runs it on every engine for each pull request that touches the crates or the demo, and on each push to the main branch, and keeps each run's report. A pull request fails where it does worse than the main branch's latest report: one more query, a payload or bundle over 5% larger, a heap over 25% larger, or a median over 30% slower. A change that is meant to cost more passes with the `accept-bench-regression` label and a reason. The latest reports are the bench workflow's artifacts on GitHub, and [Halogen and its alternatives](../project/alternatives.md) publishes the figures of each release.

```shell
DATABASE_URL=postgres://127.0.0.1/halogen_bench BENCH_ROWS=10000,1000000 \
    cargo bench -p halogen-demo --bench panel
```

The bench empties the database it runs on, so `DATABASE_URL` must name a database made for it, with `bench` in its name.

## Why it works this way

**Standard mechanisms, not custom ones.** Inertia's lazy, deferred and `once` props already let a visit compute one prop, so Halogen builds its pages from them rather than adding an API for each widget or badge. Code splitting is Vite's and React's. Counting modes are SQL.

**Exact counts by default.** An exact count is correct, and cheap where most panels run. Making a large table opt in to another mode keeps that decision visible in its code, rather than hidden behind an estimate.

**Per-record work where correctness needs it.** Filament authorizes a bulk delete with one `deleteAny` call by default. Halogen asks the policy and dispatches the event for each record, so the activity log and your listeners see every write. That costs queries, and the caps keep it bounded.

## See also

- How-to: [Keep large tables fast](../tables/large-tables.md)
- How-to: [Paginate and count](../tables/pagination.md)
- How-to: [Tune performance](../production/performance.md)
- Concept: [How a panel handles a request](request-lifecycle.md)
