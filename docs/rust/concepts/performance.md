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

A panel request spends its time on access checks, database queries, prop serialization, network transfer and browser rendering, and making one of them faster leaves the others as they were. Measure a representative visit, with the real scopes, sorts and fields, before choosing a tuning option. [The benchmark](#the-benchmark) at the end of this page measures the server's share of The Forge's visits on four engines at 10,000 and 1,000,000 rows.

## Work per visit

Every protected request runs the middleware and the access checks again. The page's props are closures, so a visit runs only the ones it asks for: a partial reload of the bell runs the unread count and nothing of the list, 2 queries and 0.2 kB of gzip, where a visit of the posts list runs 15 queries and sends 21 kB.

A list response holds the records, the query state and each row's abilities. Tab counts arrive in a deferred request, each one count query that reads no record. Widgets have props of their own: eager widgets arrive with the page, while charts can wait until they're visible. A lazy computed column's values arrive in a request of their own, for the rows in view that wait for them. A [lazily loaded](../tables/large-tables.md#show-the-list-before-its-records) list paints its page first and fetches its records in a partial reload, which runs the list's queries: 4 queries and 2.2 kB for a page of 50 subscribers.

Reusable Inertia props keep the schema and the navigation from being sent again. Relationship filter options stay request data, because their permitted choices depend on the visit, and the selected labels load together, one `in (..)` query rather than one per value.

The list's own records are model reads: the query selects every column of the model, since the policy, the hooks and the computed columns receive the whole record. Keep large text and binary columns on a related model when a list never shows them. A [relationship column](../tables/relationship-columns.md) through a `#[belongs_to]` relation reads the shown column alone, through the relation with its owner key and filter. Count, presence, sum and average columns are aggregates of the same kind, each a subquery of the list's own query or, when that query joins another table as a sort by a relationship does, one query for the page. A relationship through another kind of relation, or over a column whose type doesn't order, loads the page's related records in one batched query. Avoid application closures that query the database once per row, and inspect the actual query count when combining these features.

Bulk operations authorize and write each selected record, with per-record events, so their work grows with the selection: deleting 50 subscribers takes 203 queries.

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

A capped total reads as capped, "10000+", rather than as an estimate that looks exact. The count reads at most one record past the cap, so its cost stops growing with the table: The Forge's subscribers count to 10,000 in under 3 ms at 1,000,000 rows on PostgreSQL and SQLite, where the posts' exact count reads all of a publication's posts. Page turns reuse the earlier count within the same query. Counts remain work even when a page holds few records.

A page in the second half of a list ordered by its columns reads its records from the end, in the reverse order, so the last of 100,000 pages costs about what the first does: on PostgreSQL the posts' last page plans a backward index scan.

Default page-size choices are 10, 25, 50 and 100. `max_selectable_records` defaults to 1,000 and bounds configured larger choices and bulk selections. Raising a limit increases the records whose values and abilities the server may compute.

## Search modes and their plans

Contains search may scan a large table. Trigram and full-text modes use their engine's index, and [search-engine mode](../tables/search.md#engine) retrieves a bounded key set before applying the resource's scope. A user-selected sort can change the plan again. Search input is bounded to 1,000 characters; term splitting also has a limit, and an over-limit input is searched whole. These protections limit input processing, not database cost, so maintain the indexes of the selected search mode and of the common filters.

[Trigram matching](../tables/search.md#trigram) reads a `gin_trgm_ops` index of each column on PostgreSQL and falls back to contains matching elsewhere. The subscribers' search counts its matches through a BitmapOr of the three, while its page, in key order under a limit, may walk the key until it holds 50 matches:

```text
Aggregate
  ->  Limit
        ->  Bitmap Heap Scan on subscribers
              ->  BitmapAnd
                    ->  BitmapOr
                          ->  Bitmap Index Scan on subscribers_email_trigram
                          ->  Bitmap Index Scan on subscribers_first_name_trigram
                          ->  Bitmap Index Scan on subscribers_last_name_trigram
                    ->  Bitmap Index Scan on subscribers_publication_id_status_created_at_index
```

With no sort of the user's, a [full-text search](../tables/search.md#fulltext) orders by relevance. The page query joins the scores of the rows that the index matches, by key, so the database ranks those rows alone, and the records that the search finds through a relation, such as by their author's name, follow in the list's order. The count reads no score. On PostgreSQL the posts' search for an author's name reads the full-text index and the author's index in one BitmapOr, and ranks the full-text matches in a join of their own:

```text
Limit
  ->  Gather Merge
        ->  Sort
              ->  Parallel Hash Left Join
                    ->  Parallel Bitmap Heap Scan on posts
                          ->  BitmapOr
                                ->  Bitmap Index Scan on posts_title_slug_excerpt_content_fulltext
                                ->  Bitmap Index Scan on posts_user_id_published_index
                    ->  Parallel Hash
                          ->  Parallel Bitmap Heap Scan on posts posts_1
                                ->  Bitmap Index Scan on posts_title_slug_excerpt_content_fulltext
```

That bitmap holds the author's 142,567 posts. A bitmap larger than `work_mem`, 4 MB by default, keeps some heap blocks whole rather than their rows, and PostgreSQL rechecks every row of such a block against the condition, which parses the searched columns with `to_tsvector` again. `EXPLAIN ANALYZE` of the search's count, without parallel workers, reads 33,075 of its 66,564 blocks that way and rechecks 358,644 rows, in 21.6 s; with `work_mem` at 32 MB every block stays exact, and the count takes 137 ms. [Diagnose and tune performance](../deployment/performance.md) covers the server's settings.

On SQLite the scores are the FTS5 table's `rank`, in a subquery that SQLite materializes once and joins by key:

```text
MATERIALIZE halogen_ranked
  SCAN posts_fts VIRTUAL TABLE INDEX 0:M4
SEARCH posts USING INDEX posts_publication_id_updated_at_index (publication_id=?)
LIST SUBQUERY 2
  SCAN posts_fts VIRTUAL TABLE INDEX 0:M4
  CREATE BLOOM FILTER
SCAN halogen_ranked LEFT-JOIN
USE TEMP B-TREE FOR ORDER BY
```

MySQL and MariaDB score with `MATCH .. AGAINST` over their FULLTEXT index, and explain a statement only with its values.

## Exports

An [export](../resources/exports.md) streams its file during the request up to 50,000 rows, the default of `ExportAction::max_rows`. It reads 500 records a query, paging by a keyset on the sort's columns and the key, so a late chunk costs what the first does, and it never holds the whole file: 10,000 posts stream in 106 queries and about 200 ms. Above the cap, for a format that can't stream such as XLSX, or for an action marked `queued`, the export runs over a queue batch: a job writes the matching keys in ranges of 10,000, a job for each range writes its part, and a database notification links the user to the file. At 1,000,000 posts the batch runs 10,223 queries, and its heap peaks at 8.9 MB, since each job reads its range a page at a time; the benchmark fails a queued export above 16 MB.

## Browser loading and budgets

The renderer uses dynamic imports for pages and optional controls. Editors, charts and modal content load on demand. Content-versioned asset URLs allow immutable caching between visits.

The budget definitions in [`packages/react/package.json`](https://github.com/halogenhq/halogen/blob/main/packages/react/package.json) name the measured file groups: the shell that every page loads, the posts list's page and table, and the posts list's whole first load. Treat those limits as checks on the reference page, rather than a transfer promise for every custom panel. The benchmark's [initial JavaScript per page](#initial-javascript-per-page) adds up every file that a page's entry imports.

## The benchmark

The Forge's [`panel` benchmark](https://github.com/halogenhq/halogen/tree/main/rust/examples/demo/benches/panel) runs routing, middleware, authorization, Halogen and the database in the release profile, without a network socket. It grows The Forge's subscribers, posts and comments to each scale, then measures the visits and writes its staff make most: each request's p50 and p99 latency, its queries, its payload's gzip size and its peak heap, with the plans of its queries on PostgreSQL and SQLite. A case takes up to 30 samples, or as many as fit in 10 seconds past its first 5.

### Machine and engines

| | |
|---|---|
| Commit | `f3be9245e`, 2026-12-12 |
| Machine | Apple M4 Pro, 12 cores, 24 GB |
| OS | macOS 27.0.1 |
| PostgreSQL | 17.11, default settings: `work_mem` 4 MB, `shared_buffers` 128 MB |
| MariaDB | 13.0.2, default settings: InnoDB buffer pool 128 MB |
| SQLite | 3.54.1, built into the driver, in WAL mode |
| Load | The machine ran other work. Each run started under a 1-minute load average of 7.5; at 1,000,000 rows the load went from 7.3 to 15.7 on PostgreSQL, from 7.4 to 52.5 on MariaDB, and from 6.7 to 5.9 on SQLite |

MySQL 8.4.13 ran in CI, in [run 48934892953](https://github.com/halogenhq/halogen/actions/runs/48934892953) of commit `6c97208e0` on a GitHub-hosted `ubuntu-26.04` runner, so its numbers sit in a table of their own, with the cases whose queries that commit shares with `f3be9245e`.

### Latency at 1,000,000 rows

p50 / p99, on the M4 Pro:

| Case | PostgreSQL | MariaDB | SQLite |
|---|--:|--:|--:|
| Subscribers: list | 2.4 ms / 10.6 ms | 102 ms / 120 ms | 935 ms / 1.0 s |
| Subscribers: search | 17.3 ms / 23.1 ms | 1.5 s / 1.7 s | 48.3 ms / 50.4 ms |
| Subscribers: sort by name | 94.7 ms / 172 ms | 6.9 s / 7.7 s | 1.0 s / 1.1 s |
| Subscribers: filter | 5.5 ms / 7.7 ms | 20.3 ms / 50.6 ms | 3.7 ms / 4.0 ms |
| Subscribers: deep page | 65.3 ms / 13.3 s | 227 ms / 268 ms | 4.1 s / 4.8 s |
| Subscribers: store | 2.0 ms / 9.5 ms | 2.3 ms / 5.8 ms | 0.7 ms / 1.3 ms |
| Subscribers: bulk delete | 157 ms / 274 ms | 64.5 ms / 119 ms | 25.3 ms / 26.8 ms |
| Posts: list | 138 ms / 153 ms | 2.6 s / 3.1 s | 421 ms / 624 ms |
| Posts: search | 631 ms / 1.1 s | 1.4 s / 1.4 s | 288 ms / 314 ms |
| Posts: search an author | 12.3 s / 22.2 s | 2.2 s / 2.3 s | 267 ms / 274 ms |
| Posts: search for pho | 10.8 ms / 12.5 ms | 2.9 ms / 5.7 ms | 166 ms / 171 ms |
| Posts: last page | 206 ms / 218 ms | 3.7 s / 8.6 s | 342 ms / 354 ms |
| Posts: sort by title | 75.1 ms / 195 ms | 2.8 s / 3.1 s | 316 ms / 332 ms |
| Posts: filter | 404 ms / 7.3 s | 7.4 s / 10.7 s | 1.9 s / 1.9 s |
| Posts: bell reload | 1.8 ms / 4.4 ms | 0.7 ms / 1.0 ms | 0.4 ms / 0.5 ms |
| Posts: edit | 5.8 ms / 14.8 ms | 1.7 ms / 2.6 ms | 1.1 ms / 1.3 ms |
| Posts: queued export | 39.2 s / 109 s | 60.6 s / 344 s | 18.3 s / 18.9 s |
| Comments: list | 170 ms / 320 ms | 4.6 s / 6.8 s | 918 ms / 1.2 s |
| Dashboard | 216 ms / 352 ms | 611 ms / 1.3 s | 914 ms / 952 ms |

MySQL 8.4 in CI, p50 / p99:

| Case | 10,000 rows | 1,000,000 rows |
|---|--:|--:|
| Subscribers: store | 4.6 ms / 6.9 ms | 4.9 ms / 6.5 ms |
| Subscribers: bulk delete | 211 ms / 305 ms | 209 ms / 222 ms |
| Posts: list | 36.8 ms / 41.6 ms | 4.2 s / 4.3 s |
| Posts: last page | 37.0 ms / 49.9 ms | 4.4 s / 4.5 s |
| Posts: sort by title | 18.0 ms / 18.9 ms | 2.2 s / 2.3 s |
| Posts: filter | 37.8 ms / 50.6 ms | 166 s / 169 s |
| Posts: bell reload | 1.8 ms / 1.9 ms | 2.1 ms / 2.3 ms |
| Posts: edit | 4.9 ms / 5.8 ms | 6.1 ms / 7.6 ms |
| Posts: export, streamed at 10,000 rows and queued at 1,000,000 | 650 ms / 672 ms | 366 s / 373 s |
| Dashboard | 10.5 ms / 11.7 ms | 93.6 s / 94.1 s |

### Latency at 10,000 rows

p50 / p99, on the M4 Pro:

| Case | PostgreSQL | MariaDB | SQLite |
|---|--:|--:|--:|
| Subscribers: list | 1.6 ms / 1.9 ms | 7.8 ms / 8.4 ms | 2.5 ms / 2.9 ms |
| Subscribers: search | 20.4 ms / 22.7 ms | 5.4 ms / 5.7 ms | 1.7 ms / 1.9 ms |
| Subscribers: sort by name | 1.5 ms / 1.7 ms | 9.5 ms / 10.0 ms | 2.7 ms / 3.1 ms |
| Subscribers: filter | 1.0 ms / 1.2 ms | 2.8 ms / 3.2 ms | 0.9 ms / 1.0 ms |
| Subscribers: deep page | 1.6 ms / 1.9 ms | 2.6 ms / 3.0 ms | 6.5 ms / 7.3 ms |
| Subscribers: store | 1.5 ms / 2.1 ms | 1.0 ms / 1.6 ms | 0.7 ms / 4.0 ms |
| Subscribers: bulk delete | 61.4 ms / 78.7 ms | 66.3 ms / 287 ms | 25.0 ms / 31.6 ms |
| Posts: list | 8.2 ms / 13.1 ms | 12.0 ms / 85.1 ms | 5.9 ms / 7.3 ms |
| Posts: search | 31.4 ms / 34.7 ms | 6.2 ms / 29.5 ms | 4.4 ms / 5.4 ms |
| Posts: search an author | 44.3 ms / 53.7 ms | 16.9 ms / 125 ms | 4.4 ms / 4.7 ms |
| Posts: search for pho | 3.4 ms / 12.2 ms | 2.9 ms / 22.5 ms | 3.2 ms / 3.8 ms |
| Posts: last page | 6.3 ms / 7.9 ms | 15.3 ms / 17.3 ms | 4.8 ms / 5.8 ms |
| Posts: sort by title | 3.6 ms / 4.1 ms | 4.1 ms / 4.4 ms | 4.8 ms / 5.5 ms |
| Posts: filter | 6.5 ms / 8.3 ms | 8.4 ms / 9.0 ms | 11.8 ms / 17.0 ms |
| Posts: bell reload | 0.6 ms / 0.7 ms | 0.6 ms / 0.7 ms | 0.5 ms / 0.7 ms |
| Posts: edit | 1.7 ms / 2.5 ms | 1.6 ms / 1.9 ms | 1.2 ms / 1.5 ms |
| Posts: export | 207 ms / 240 ms | 256 ms / 272 ms | 180 ms / 186 ms |
| Comments: list | 3.4 ms / 6.3 ms | 3.8 ms / 4.7 ms | 4.2 ms / 4.8 ms |
| Dashboard | 2.5 ms / 4.0 ms | 3.3 ms / 4.1 ms | 3.7 ms / 4.0 ms |

### Work per request

A case runs the same queries on the three engines of the M4 Pro and at both scales, and its payload differs by a few bytes. At 1,000,000 rows on PostgreSQL:

| Case | Queries | gzip | Peak heap |
|---|--:|--:|--:|
| Subscribers: list | 4 | 2.2 kB | 601 KiB |
| Subscribers: search | 4 | 2.6 kB | 603 KiB |
| Subscribers: sort by name | 4 | 2.2 kB | 600 KiB |
| Subscribers: filter | 4 | 2.2 kB | 601 KiB |
| Subscribers: deep page | 3 | 2.8 kB | 604 KiB |
| Subscribers: store, a redirect | 6 | 20 B | 654 KiB |
| Subscribers: bulk delete, a redirect | 203 | 20 B | 729 KiB |
| Posts: list | 15 | 21.1 kB | 871 KiB |
| Posts: search | 15 | 21.1 kB | 871 KiB |
| Posts: search an author | 16 | 21.3 kB | 871 KiB |
| Posts: search for pho | 13 | 20.3 kB | 871 KiB |
| Posts: last page | 14 | 21.3 kB | 872 KiB |
| Posts: sort by title | 14 | 21.1 kB | 871 KiB |
| Posts: filter | 14 | 21.2 kB | 872 KiB |
| Posts: bell reload | 2 | 0.2 kB | 651 KiB |
| Posts: edit | 12 | 20.2 kB | 894 KiB |
| Posts: export, 10,000 rows streamed | 106 | 225.2 kB | 4,138 KiB |
| Posts: queued export, with the list it returns to | 10,223 | 25.2 kB | 8,942 KiB |
| Comments: list | 10 | 19.7 kB | 760 KiB |
| Dashboard | 7 | 15.7 kB | 584 KiB |

### Initial JavaScript per page

Every file that a page's entry imports, from the renderer's bundle that CI built for run 48934892953, whose frontend `f3be9245e` shares:

| Page | Files | Size | gzip |
|---|--:|--:|--:|
| `Resources/Index` | 95 | 1,009.0 kB | 356.1 kB |
| `Resources/Create` | 84 | 896.2 kB | 317.6 kB |
| `Resources/Edit` | 126 | 1,146.3 kB | 409.7 kB |
| `Resources/View` | 134 | 1,174.5 kB | 421.2 kB |
| `Dashboard` | 106 | 1,091.1 kB | 385.2 kB |
| `Pages/Show` | 128 | 1,179.3 kB | 421.4 kB |
| `Auth/Login` | 43 | 742.3 kB | 255.9 kB |

### What the numbers show

- A visit's work is fixed by the page, not by the table: each case runs the same queries at 10,000 and 1,000,000 rows. What grows is the rows those queries read.
- A partial reload stays small at any size: the bell's reload answers in under 5 ms at 1,000,000 rows on every engine.
- A bounded count stops early: the subscribers' list answers in 2.4 ms on PostgreSQL at 1,000,000 rows. On SQLite it takes 935 ms, since SQLite reads the list through the index of its default filter and sorts the matches in a temporary B-tree.
- An order that no index serves sorts every row. The posts list's default order, stage then publication date with the unpublished last, sorts by the expression `(published_at is null)`: PostgreSQL sorts each stage incrementally from the stage's index, 138 ms, while MariaDB sorts all 1,000,000 posts, 2.6 s, and 7.4 s with a filter. MySQL takes 4.2 s and 166 s in CI.
- A full-text search ranks only what its index finds: 288 ms on SQLite and 631 ms on PostgreSQL for a search that matches tens of thousands of posts. On PostgreSQL a search that also matches through a relation can outgrow `work_mem`, and its recheck parses the text again: 12.3 s for the author's 142,567 posts at the default 4 MB.
- "pho" finds "Phở" through each engine's full-text index, in 2.9 to 166 ms at 1,000,000 rows.
- A queued export's heap peaks at 8.9 MB on every engine at 1,000,000 rows, since each job reads its range a page at a time.
- Other work on the machine shows in the p99s, as the PostgreSQL deep page's 13.3 s does; compare the p50s.

### Running the benchmark

Run the benchmark from the Cargo workspace with a dedicated database, whose name must contain `bench`, since the run empties it:

```shell
DATABASE_URL=postgres://127.0.0.1/halogen_bench BENCH_ROWS=10000,1000000 \
    cargo bench -p halogen-demo --bench panel
```

Build with `--no-default-features --features mysql` for MySQL and MariaDB, or `--no-default-features --features sqlite` for SQLite. [`benches/panel/main.rs`](https://github.com/halogenhq/halogen/blob/main/rust/examples/demo/benches/panel/main.rs) documents the other variables: the samples of a case, the report's path, reusing a seeded database, and a baseline report that fails the run where a case regressed. The report goes to `target/bench/<engine>.json`, and its tables to stdout as Markdown.

On PostgreSQL and SQLite each case keeps the plans of the queries it read, the slowest first. A query listener sees a statement's placeholders and never its values, so the plan is the one the database makes without them: on PostgreSQL the generic plan of the prepared statement, which a server may settle on after a statement's first five runs, and on SQLite `EXPLAIN QUERY PLAN` with each placeholder NULL. MySQL and MariaDB explain no statement without its values, so their cases have none. The Markdown shows each case's three slowest plans in a folded block. A plan that lacks a node its case counts on fails the run: the full-text index of a search, the BitmapOr of the full-text and the author's indexes for a search by an author's name, the backward index scan of the last page, the trigram indexes of the subscribers' count from 100,000 rows, and the `posts_fts` table on SQLite.

Use comparable data, build settings and database state when judging a difference. A benchmark excludes the browser and the network; measure those separately for a user-visible diagnosis.

## Why it works this way

Partial visits and deferred props use Inertia's loading primitives, while database choices stay explicit in table declarations. You reduce work without maintaining a second cache protocol.

Per-record policies cost more than a single broad permission check. Halogen accepts that cost to keep record-dependent rules. A small result set with expensive abilities can still be slow; a large table with indexed cursor navigation has bounded page work.

A full-text search ranks the rows its index matches and no other. Scoring a record that the search found through a relation would parse its text for a score that says nothing about it, for each of an author's posts. A cap on the ranked rows would bound that cost too, but it would rank an arbitrary part of a broad search's matches and change which records come first, so the ranking stays complete and the relation's matches follow it. Filament matches each word with `LIKE` on each searchable column, keeps the table's sort, and leaves full-text search to a `searchUsing()` callback, such as one over Laravel Scout's keys.

A related record's column is read as an aggregate through the declared relation because a list shows one column of it, and the relation's owner key and filter say which record that is. The list's own records stay whole models because your policy and hooks take the model. Filament's Eloquent queries select every column of both by default, and its PHP request lifecycle differs, so a request count alone isn't a useful comparison. Compare the complete task, its permitted records and its transferred data.

## See also

- How-to: [Keep large tables fast](../tables/large-tables.md)
- How-to: [Paginate and count](../tables/pagination.md)
- How-to: [Search a table](../tables/search.md)
- How-to: [Export records](../resources/exports.md)
- How-to: [Diagnose and tune performance](../deployment/performance.md)
- Reference: [Relationship and aggregate columns](../tables/relationship-columns.md)
