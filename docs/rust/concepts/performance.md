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

Start with the visit that feels slow. Measure the query, response size and browser work separately. In The Forge, reloading the notification bell on a page of a million posts takes two queries. Opening the list takes 15. The difference comes from the props each visit asks the server to compute.

The [benchmark](#the-benchmark) measures the server at 10,000 and 1,000,000 records. Use its cases to choose a comparable visit in your panel. Keep the user's scope, filters, sort order and visible columns in the measurement.

## Work per visit

Every protected request runs middleware and checks access. Halogen builds page props with closures so a partial reload can skip unrelated work. The bell asks for the unread count. Its compressed response is 0.2 kB. The posts list sends 21.1 kB, including records, query state and row abilities.

Tab counts arrive later. One query counts every tab with a badge, without loading models. The [summaries](../tables/summaries.md) of every matching record arrive in another request, so the rows wait for neither. Eager widgets arrive with the page. A chart can wait until it enters the viewport. A lazy computed column can fetch values for the rows in view.

A [lazy list](../tables/large-tables.md#show-the-list-before-its-records) draws the page before fetching its records. Check the partial reload when measuring the list query. In the subscriber case a page of 50 records takes four queries and 2.2 kB compressed.

Inertia can reuse the schema and navigation. Relationship filter options depend on the request's permissions, so they stay separate. Halogen fetches selected labels together with one `IN` query.

A list loads whole models for policies, hooks and computed columns. The fields that reach the browser are a separate [projection](schema-and-renderers.md#schema-and-request-values). If the list never uses a large document or binary value, consider keeping it on a related model.

A [relationship column](../tables/relationship-columns.md) on a belongs-to relation can read the displayed column through the relation's owner key and filter. Counts, presence checks, sums and averages use subqueries or a query for the page when the list already joins another table. A different relation kind or a value that can't be ordered can require a batch of related records.

Look for application callbacks that issue one query per row. Bulk operations also grow with the selection because each record has its own authorization, write and events. Deleting 50 subscribers took 203 queries.

## Counts and pagination

Choose pagination by what the user needs to know before moving on.

| User needs | Table choice |
|---|---|
| Numbered pages and an exact total | Default pagination |
| Previous and next without a total | `simple_paginate` |
| Navigation without deep offsets | `cursor_paginate` |
| Exact counts up to a threshold on the list and its tabs | `count_limit` |

This `CustomerResource` names `CustomerPolicy` and uses the customer's name as the record title. Its form requires the name. Its table makes that column searchable and sortable and sets the count limit on the table itself.

::include[../../../rust/examples/shop/docs/concepts/src/performance.rs#concepts/performance/1]{meta='title="src/admin/resources/customers.rs"'}

Keep the other fields required on Create, including email and country, in the full customer form. The count setting affects list queries independently of those fields.

At most 10,000 matches give an exact count. One more match lets the panel display **10000+**. The database can stop counting there. Finding those matches can still be expensive if few rows pass the filters.

The Forge's capped subscriber count took under 3 ms on PostgreSQL and SQLite at a million rows. The exact posts count reads all matching posts. Page turns can reuse a count while the query stays the same.

When a numbered page falls in the second half of a list ordered by columns, Halogen can read from the end in reverse order. The last page of posts uses a backward index scan on PostgreSQL. That avoids walking the preceding 99,999 pages.

The default page choices are 10, 25, 50 and 100. `max_selectable_records` defaults to 1,000 and bounds both larger page choices and bulk selections. Raising a page size increases the number of records the server loads and authorizes.

## Search modes and their plans

A contains search can scan the table. PostgreSQL [trigram search](../tables/search.md#trigram) can use a `gin_trgm_ops` index for each searchable column. Other engines use contains matching for that mode. [Engine search](../tables/search.md#engine) obtains a bounded set of keys and applies the resource scope.

Search accepts up to 1,000 characters. Beyond the term count limit Halogen searches the input as a whole. Neither limit bounds the number of rows the database must examine. Check the plan with the user's sort and filters in place.

The subscriber count combines three trigram indexes with `BitmapOr`. The `BitmapAnd` narrows the matches to the publication and filter. The page query can use a different plan, walking the key index until it finds 50 matches.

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

Without an explicit sort, [full-text search](../tables/search.md#fulltext) puts the highest-scoring matches first. The server reads such a search as a union of key sets, one for the full-text index and one for each column or relationship beside it. It scores only what the index finds. A post found through its author's name alone follows the ranked posts in list order, and the count skips scoring.

```sql
select posts.id
from posts
left join (/* the keys that the full-text index finds, with their scores */) ranked on ranked.id = posts.id
where posts.publication_id = ?
  and posts.id in (
    select id from posts where /* the full-text index matches */
    union
    select id from posts where user_id in (/* the authors whose name matches */)
  )
order by /* the score, then the list's order */
```

Each set starts from its own index, and the plan of neither depends on the other. Reading both indexes into one bitmap costs PostgreSQL far more once a search matches many rows. With `work_mem` at 4 MB, the bitmap of an author's 142,567 posts couldn't keep an exact set of rows for 33,075 of its 66,564 blocks. PostgreSQL rechecked every row on those blocks and parsed its text with `to_tsvector` again, which took a count to 21.6 seconds. With 32 MB all blocks stayed exact and the same count took 137 ms. Check [server settings](../deployment/performance.md) against your workload before changing them.

Ranking parses the text of each match on PostgreSQL too. A [stored search vector](../tables/search.md#fulltext) holds the parsed words in a column that your migration adds.

On SQLite, an FTS5 subquery gives the `rank` values once and the search joins them by key. MySQL and MariaDB compute relevance with `MATCH … AGAINST` on the full-text index. They explain a statement only with its values in place, so copy it from the slow query log when you inspect its plan.

## Exports

An [export](../resources/exports.md) can stream up to `ExportAction::max_rows`, 50,000 rows by default. It reads 500 records per query. Each chunk starts after the preceding sort values and key. The server can write the file without holding all its rows in memory. Streaming 10,000 posts took 106 queries and about 200 ms on PostgreSQL.

Larger exports, formats such as XLSX and actions marked `queued` use a batch. A planning job freezes the matching keys in ranges of 10,000. Each range job writes its part a page at a time. A database notification links to the assembled file.

At a million posts, the queued case took 10,223 queries and peaked at 8,942 KiB on PostgreSQL. The benchmark fails the case above 16 MiB of heap.

## Browser loading and budgets

The renderer splits pages and optional controls with dynamic imports. Editors, charts and modal content can load on demand. Versioned asset URLs let the browser cache unchanged files across visits.

The renderer keeps a [size budget](https://github.com/halogenhq/halogen/blob/main/packages/react/.size-limit.js) for the login, the dashboard, a list and the Create, Edit and View pages. Each counts the JavaScript that the page loads before it shows, with its layout and every file they import. The [per-page figures](#initial-javascript-per-page) show one build.

The Forge has a second set of [budgets](https://github.com/halogenhq/halogen/blob/main/conformance/browser/trace-budgets.ts), for the round trips, requests and bytes that a browser needs to open its dashboard, posts list and post form. They cover a first visit and a repeat visit with a warm cache. The trace opens the same pages [rendered on the server](../deployment/server-rendering.md#decide-whether-you-need-it) too, whose content shows with the document. Measure your own extensions separately.

## The benchmark

The Forge's [panel benchmark](https://github.com/halogenhq/halogen/tree/main/rust/examples/demo/benches/panel) runs the release build through routing, middleware, policies, Halogen and the database without opening a network socket. It grows the subscribers, posts and comments tables to each requested size.

Each case reports median and 99th-percentile latency, query count, compressed payload, peak heap and allocations, with the plans of its queries. It takes at least five samples and up to 30, with a ten-second sampling budget after the minimum. MySQL and MariaDB also report the rows that the queries read.

### Machine and engines

| Setting | Local run |
|---|---|
| Commit | `f3be9245e` |
| Machine | Apple M4 Pro, 12 cores, 24 GB |
| System | macOS 27.0.1 |
| PostgreSQL | 17.11 with 4 MB `work_mem` and 128 MB `shared_buffers` |
| MariaDB | 13.0.2 with a 128 MB InnoDB buffer pool |
| SQLite | 3.54.1 in the driver, with write-ahead logging |

The machine also ran other work. Each run began below a one-minute load average of 7.5. At a million rows, load moved from 7.3 to 15.7 for PostgreSQL, 7.4 to 52.5 for MariaDB and 6.7 to 5.9 for SQLite.

That commit joins the scores of a search to its other matches in one pass, sorts missing values by an expression and sums every match before it sends the rows. Measure your own build before you compare the searches, the posts list and its filter with these figures.

MySQL 8.4.13 ran separately on a GitHub-hosted `ubuntu-26.04` runner at commit `6c97208e0`. The [CI report](https://github.com/halogenhq/halogen/actions/runs/48934892953) supplies the cases whose queries match the local run.

### Latency at 1,000,000 rows

Each cell gives p50 followed by p99. These three engines ran on the M4 Pro.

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

Compare the two sizes within the MySQL CI run. The machine and build differ from the local measurements.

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

These are the corresponding p50 and p99 values for the smaller local dataset.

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

The local page visits use the same query counts at both scales. The payloads vary by a few bytes. These measurements use PostgreSQL at a million rows except for the streamed export.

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

The bundle of `2dc91ff34`. Each row counts the files that one page and its layout import, with the entry's. Pages share most of them, so adding the rows would count those more than once. Both backends send the Brotli copies that the build writes.

| Page | Files | Size | Brotli |
|---|--:|--:|--:|
| `Resources/Index` | 10 | 1,082.6 kB | 301.7 kB |
| `Resources/Create` | 10 | 1,022.9 kB | 284.8 kB |
| `Resources/Edit` | 10 | 1,023.8 kB | 284.7 kB |
| `Resources/View` | 10 | 1,024.0 kB | 284.8 kB |
| `Dashboard` | 9 | 923.2 kB | 256.2 kB |
| `Pages/Show` | 13 | 1,065.0 kB | 298.4 kB |
| `Auth/Login` | 8 | 776.1 kB | 218.7 kB |

### What the numbers show

- Compare the posts list with its bell reload. At a million records every engine returned the bell's p99 in under 5 ms.
- Check the rows each query reads. The capped subscriber list took 2.4 ms at the median on PostgreSQL and 935 ms on SQLite. SQLite used the default filter's index and a temporary B-tree for the sort.
- Check ordering expressions. The posts list orders by stage and publication date with unpublished posts last, which the measured commit writes as `published_at is null`. No index serves that expression: PostgreSQL used the stage index and incremental sorting for a 138 ms median, and MariaDB sorted the full set in 2.6 seconds. Filtering took 7.4 seconds on MariaDB and 166 seconds on the separate MySQL runner. Where an engine's own order puts missing values in place, [the column alone sorts them](../tables/sort.md), and an index over the whole order spares the sort.
- Compare a direct text search with a relationship match. PostgreSQL took 631 ms for the posts search and 12.3 seconds for the author search at the median, read into one bitmap. The rechecks explain why a similar query count can hide much more work.
- Search for **pho** to exercise accent matching on **Phở**. The three local medians ranged from 2.9 to 166 ms.
- Inspect outliers alongside machine load. The PostgreSQL deep page had a median of 65.3 ms and a p99 of 13.3 seconds.

### Running the benchmark

:::warning
The benchmark recreates the database in `DATABASE_URL`. Use a disposable database whose name contains `bench`.
:::

Run from the Cargo workspace.

```shell
DATABASE_URL=postgres://127.0.0.1/halogen_bench BENCH_ROWS=10000,1000000 \
    cargo bench -p halogen-demo --bench panel
```

Choose `--no-default-features --features mysql` for MySQL or MariaDB and `--no-default-features --features sqlite` for SQLite. On MySQL and MariaDB the database user needs the right to run `SET GLOBAL`. The [benchmark settings](https://github.com/halogenhq/halogen/blob/main/rust/examples/demo/benches/panel/main.rs) control sampling, the cases to run, seed reuse, output location and baseline comparisons. The default report is `target/bench/<engine>.json`. Standard output includes Markdown tables.

Against a baseline, the run fails when a case's queries, payload or heap grow, or a page's JavaScript. The report lists slower medians without failing, because latency depends on the machine.

The query listener sees placeholders without their bound values. PostgreSQL supplies generic plans and SQLite runs `EXPLAIN QUERY PLAN` with null placeholders. For MySQL and MariaDB, the benchmark turns on the server's slow query log during one request of each case and reads the statements with their values from it. It runs them again under `EXPLAIN ANALYZE` on MySQL and `ANALYZE FORMAT=JSON` on MariaDB. Those runs share a limit of 20 minutes, past which the report shows the server's estimate. Open the folded block for a case to see its three slowest plans.

Missing expected plan nodes fail the run. Checks include the full-text index, an author search without a `BitmapOr`, SQLite's `posts_fts` scan, and an index that serves the whole order of the posts list, its filter and its last page without a sort. At 100,000 subscribers and above the count must use the trigram indexes.

Compare runs with equivalent data, build settings and database state. Measure network and browser time separately.

## Why it works this way

Inertia partial reloads and deferred props let the server skip unrelated work. The table declaration controls whether a user needs a total or a ranked search. Those choices affect which records appear and how users move through them.

Ranking every direct text match preserves relevance across the result set. An arbitrary cap could hide the best match. Scoring posts found only by author would parse text unrelated to the match. Halogen keeps those posts in list order after the ranked results.

Filament's default word search uses `LIKE` and the table's sort. A `searchUsing()` callback can supply other results. For a useful comparison, measure the same task with the same permitted records and include what the browser receives.

Halogen reads a related label through the declared relationship, while policies and hooks receive whole models for the main list. A small page can still be slow if each policy makes a costly query. Measure those checks before changing pagination.

## See also

- **How-to** [Keep large tables fast](../tables/large-tables.md)
- **How-to** [Paginate and count](../tables/pagination.md)
- **How-to** [Search a table](../tables/search.md)
- **How-to** [Export records](../resources/exports.md)
- **How-to** [Diagnose and tune performance](../deployment/performance.md)
