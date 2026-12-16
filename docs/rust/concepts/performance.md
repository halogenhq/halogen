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

Every protected request runs middleware and checks access. Halogen builds page props with closures, so a partial reload can skip unrelated work. The bell asks for the unread count. Its compressed response is 0.2 kB. The posts list sends 10.3 kB, including records, query state and row abilities. A browser that kept the schema and the navigation from an earlier page gets 3.7 kB instead.

Tab counts arrive later. One query counts every tab with a badge, without loading models. The [summaries](../tables/summaries.md) of every matching record arrive in another request, so the rows wait for neither. Eager widgets arrive with the page. A chart can wait until it enters the viewport. A lazy computed column can fetch values for the rows in view.

A [lazy list](../tables/large-tables.md#show-the-list-before-its-records) draws the page before fetching its records. Check the partial reload when measuring the list query. In the subscriber case a page of 50 records takes four queries and 2.1 kB compressed.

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

The Forge's capped subscriber count took 2.2 ms on PostgreSQL and 2.8 ms on SQLite at a million rows. The exact posts count reads all matching posts, and took 21.8 ms and 45.3 ms. Page turns can reuse a count while the query stays the same.

When a numbered page falls in the second half of a list ordered by columns, Halogen can read from the end in reverse order. The last page of posts uses a backward index scan on PostgreSQL. That avoids walking the preceding 99,999 pages.

The default page choices are 10, 25, 50 and 100. `max_selectable_records` defaults to 1,000 and bounds both larger page choices and bulk selections. Raising a page size increases the number of records the server loads and authorizes.

## Search modes and their plans

A contains search can scan the table. PostgreSQL [trigram search](../tables/search.md#trigram) can use a `gin_trgm_ops` index for each searchable column. Other engines use contains matching for that mode. [Engine search](../tables/search.md#engine) obtains a bounded set of keys and applies the resource scope.

Search accepts up to 1,000 characters. Beyond 50 terms Halogen searches the input as a whole. Neither limit bounds the number of rows the database must examine. Check the plan with the user's sort and filters in place.

The subscriber count combines three trigram indexes with `BitmapOr`. The `BitmapAnd` narrows the matches to the publication and filter. The page needs 50 matches alone. Its query took 6.8 ms in the same request, against 37.4 ms for the count. MySQL and MariaDB walk the primary key until they find the 50, and read 1,748 rows for them.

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

Each set starts from its own index, and the plan of neither depends on the other. Reading both indexes into one bitmap costs PostgreSQL far more once a search matches many rows. A bitmap that outgrows `work_mem` forgets which rows of a block matched, so PostgreSQL rechecks every row there and parses its text again. Check [server settings](../deployment/performance.md) against your workload before changing them.

Ranking parses the text of each match on PostgreSQL too. A [stored search vector](../tables/search.md#fulltext) holds the parsed words in a column that your migration adds, as The Forge's posts have.

On SQLite, an FTS5 subquery gives the `rank` values once and the search joins them by key. MySQL and MariaDB compute relevance with `MATCH … AGAINST` on the full-text index. They explain a statement only with its values in place, so copy it from the slow query log when you inspect its plan.

## Exports

An [export](../resources/exports.md) can stream up to `ExportAction::max_rows`, 50,000 rows by default. It reads the keys of its records in one query, in the list's order, then the records 500 at a time. The server writes the file as it reads, without holding all its rows in memory. Streaming 10,000 posts took 86 queries and 141 ms on PostgreSQL.

Larger exports, formats such as XLSX and actions marked `queued` use a batch of jobs. A planning job freezes the matching keys in ranges of 10,000. Each range job writes its part a page at a time. A database notification links to the assembled file. At a million posts, the queued case took 8,223 queries and peaked at 9,069 KiB on PostgreSQL. The benchmark fails the case above 16 MiB of heap.

## Browser loading and budgets

The renderer splits pages and optional controls with dynamic imports. Editors, charts and modal content can load on demand. Versioned asset URLs let the browser cache unchanged files across visits.

The renderer keeps a [size budget](https://github.com/halogenhq/halogen/blob/main/packages/react/.size-limit.js) for the login, the dashboard, a list and the Create, Edit and View pages. Each counts the JavaScript that the page loads before it shows, with its layout and every file they import. The [per-page figures](#initial-javascript-per-page) show one build.

The Forge has a second set of [budgets](https://github.com/halogenhq/halogen/blob/main/conformance/browser/trace-budgets.ts), for the round trips, requests and bytes that a browser needs to open its dashboard, posts list and post form. They cover a first visit and a repeat visit with a warm cache. The trace opens the same pages [rendered on the server](../deployment/server-rendering.md#decide-whether-you-need-it) too, whose content shows with the document. Measure your own extensions separately.

## The benchmark

The Forge's [panel benchmark](https://github.com/halogenhq/halogen/tree/main/rust/examples/demo/benches/panel) runs the release build through routing, middleware, policies, Halogen and the database without opening a network socket. It grows the subscribers, posts and comments tables to each requested size.

Each case reports median and 99th-percentile latency, CPU time, queries, policy calls, payload, peak heap and allocations, with the plans of its queries. It takes at least five samples and up to 30, with a ten-second sampling budget after the minimum. MySQL and MariaDB also report the rows that the queries read.

### Machine and engines

| Setting | CI run |
|---|---|
| Report | [49869019993](https://github.com/halogenhq/halogen/actions/runs/49869019993) |
| Commit | `3296bcfe4` |
| Machine | A GitHub-hosted `ubuntu-latest` runner for each engine, with 4 CPUs and 16 GB |
| PostgreSQL | 19.0 with 4 GB `effective_cache_size`, 128 MB `shared_buffers`, 4 MB `work_mem` |
| MySQL | 9.7.4 with 8 GB `innodb_buffer_pool_size`, 256 KB `join_buffer_size`, 256 KB `sort_buffer_size`, 16 MB `tmp_table_size` |
| MariaDB | 12.3.4 with 8 GB `innodb_buffer_pool_size`, 256 KB `join_buffer_size`, 2 MB `sort_buffer_size`, 16 MB `tmp_table_size` |
| SQLite | 3.54.1 |

Hosted runners share their hardware, and each engine ran on a runner of its own. Compare sizes and cases within an engine before you compare engines. InnoDB got a buffer pool of 8 GB, half of the runner's memory, where its default is 128 MB.

### Latency at 1,000,000 rows

Each cell gives p50 followed by p99.

| Case | PostgreSQL | MySQL | MariaDB | SQLite |
|---|--:|--:|--:|--:|
| Subscribers: list | 3.2 ms / 4.8 ms | 35.1 ms / 42.7 ms | 38.6 ms / 39.8 ms | 4.1 ms / 4.5 ms |
| Subscribers: search | 34.1 ms / 36.9 ms | 741 ms / 769 ms | 749 ms / 779 ms | 83.5 ms / 87.7 ms |
| Subscribers: sort by name | 3.0 ms / 3.1 ms | 34.3 ms / 36.2 ms | 36.6 ms / 38.1 ms | 4.4 ms / 4.9 ms |
| Subscribers: filter | 6.5 ms / 8.0 ms | 26.9 ms / 29.5 ms | 21.7 ms / 23.2 ms | 8.3 ms / 9.1 ms |
| Subscribers: deep page | 234 ms / 276 ms | 2.14 s / 2.17 s | 175 ms / 212 ms | 92.7 ms / 94.6 ms |
| Subscribers: store | 1.7 ms / 2.1 ms | 2.3 ms / 2.8 ms | 1.6 ms / 2.4 ms | 1.2 ms / 1.5 ms |
| Subscribers: bulk delete | 45.2 ms / 70.0 ms | 104 ms / 200 ms | 45.2 ms / 80.0 ms | 27.2 ms / 34.7 ms |
| Posts: list | 21.4 ms / 27.7 ms | 59.6 ms / 72.8 ms | 256 ms / 283 ms | 46.1 ms / 49.6 ms |
| Posts: list of 50 | 23.0 ms / 28.8 ms | 60.6 ms / 66.5 ms | 257 ms / 289 ms | 47.5 ms / 50.4 ms |
| Posts: list again | 20.4 ms / 23.0 ms | 57.4 ms / 66.9 ms | 254 ms / 290 ms | 44.8 ms / 45.9 ms |
| Posts: summaries | 103 ms / 119 ms | 872 ms / 916 ms | 258 ms / 268 ms | 267 ms / 269 ms |
| Posts: search | 233 ms / 371 ms | 582 ms / 716 ms | 476 ms / 569 ms | 168 ms / 224 ms |
| Posts: search an author | 1.11 s / 1.17 s | 720 ms / 1.07 s | 795 ms / 819 ms | 313 ms / 319 ms |
| Posts: search for pho | 7.8 ms / 8.3 ms | 3.5 ms / 6.2 ms | 4.2 ms / 9.3 ms | 3.8 ms / 4.0 ms |
| Posts: last page | 21.3 ms / 23.1 ms | 60.8 ms / 66.7 ms | 251 ms / 277 ms | 46.2 ms / 49.4 ms |
| Posts: sort by title | 21.1 ms / 24.2 ms | 60.0 ms / 74.6 ms | 249 ms / 284 ms | 337 ms / 351 ms |
| Posts: sort by author | 270 ms / 284 ms | 3.69 s / 7.57 s | 2.96 s / 3.02 s | 393 ms / 402 ms |
| Posts: filter | 36.8 ms / 39.3 ms | 95.9 ms / 104 ms | 287 ms / 331 ms | 27.8 ms / 28.8 ms |
| Posts: bell reload | 0.5 ms / 0.6 ms | 0.8 ms / 1.0 ms | 0.8 ms / 1.6 ms | 0.4 ms / 0.5 ms |
| Posts: edit | 2.5 ms / 3.2 ms | 2.9 ms / 3.9 ms | 3.7 ms / 5.9 ms | 2.6 ms / 3.0 ms |
| Posts: queued export | 23.0 s / 23.2 s | 25.0 s / 25.8 s | 28.2 s / 30.7 s | 28.6 s / 28.8 s |
| Comments: list | 2.6 ms / 3.7 ms | 3.0 ms / 4.3 ms | 3.4 ms / 5.3 ms | 3.1 ms / 10.1 ms |
| Dashboard | 91.8 ms / 111 ms | 723 ms / 759 ms | 412 ms / 479 ms | 737 ms / 745 ms |

### Latency at 10,000 rows

These are the corresponding p50 and p99 values for the smaller dataset.

| Case | PostgreSQL | MySQL | MariaDB | SQLite |
|---|--:|--:|--:|--:|
| Subscribers: list | 2.3 ms / 2.5 ms | 16.8 ms / 19.5 ms | 12.1 ms / 13.5 ms | 3.7 ms / 4.6 ms |
| Subscribers: search | 2.7 ms / 3.5 ms | 13.1 ms / 15.5 ms | 9.8 ms / 10.3 ms | 4.1 ms / 4.6 ms |
| Subscribers: sort by name | 2.2 ms / 2.4 ms | 16.8 ms / 18.3 ms | 12.2 ms / 12.4 ms | 3.3 ms / 3.5 ms |
| Subscribers: filter | 1.8 ms / 2.1 ms | 4.1 ms / 5.7 ms | 5.3 ms / 6.0 ms | 2.2 ms / 2.4 ms |
| Subscribers: deep page | 3.1 ms / 3.4 ms | 15.3 ms / 17.2 ms | 4.1 ms / 4.4 ms | 2.4 ms / 2.6 ms |
| Subscribers: store | 1.7 ms / 1.8 ms | 3.0 ms / 3.9 ms | 2.3 ms / 2.7 ms | 1.3 ms / 8.9 ms |
| Subscribers: bulk delete | 46.0 ms / 128 ms | 116 ms / 213 ms | 50.2 ms / 66.9 ms | 27.5 ms / 35.9 ms |
| Posts: list | 3.8 ms / 6.7 ms | 5.3 ms / 6.9 ms | 7.8 ms / 8.9 ms | 4.5 ms / 7.2 ms |
| Posts: list of 50 | 4.8 ms / 5.7 ms | 6.5 ms / 8.6 ms | 9.3 ms / 10.5 ms | 6.1 ms / 7.1 ms |
| Posts: list again | 2.7 ms / 3.1 ms | 4.3 ms / 5.7 ms | 6.7 ms / 8.0 ms | 3.4 ms / 4.3 ms |
| Posts: summaries | 1.8 ms / 4.4 ms | 9.0 ms / 9.6 ms | 4.2 ms / 4.8 ms | 3.8 ms / 4.0 ms |
| Posts: search | 5.8 ms / 8.5 ms | 9.5 ms / 11.8 ms | 11.4 ms / 16.1 ms | 7.1 ms / 9.3 ms |
| Posts: search an author | 11.4 ms / 13.9 ms | 11.6 ms / 24.4 ms | 13.0 ms / 15.2 ms | 9.8 ms / 11.1 ms |
| Posts: search for pho | 2.9 ms / 4.0 ms | 4.2 ms / 7.2 ms | 5.2 ms / 5.9 ms | 4.0 ms / 4.4 ms |
| Posts: last page | 3.8 ms / 4.5 ms | 5.6 ms / 8.2 ms | 8.6 ms / 8.9 ms | 5.0 ms / 5.7 ms |
| Posts: sort by title | 3.7 ms / 4.5 ms | 5.2 ms / 6.6 ms | 7.5 ms / 8.6 ms | 8.8 ms / 10.8 ms |
| Posts: sort by author | 8.9 ms / 11.2 ms | 30.9 ms / 35.6 ms | 30.4 ms / 31.4 ms | 9.4 ms / 9.6 ms |
| Posts: filter | 3.6 ms / 4.4 ms | 5.5 ms / 7.2 ms | 8.6 ms / 9.4 ms | 4.5 ms / 4.9 ms |
| Posts: bell reload | 0.5 ms / 0.6 ms | 0.7 ms / 1.0 ms | 0.8 ms / 1.5 ms | 0.5 ms / 0.5 ms |
| Posts: edit | 2.5 ms / 3.2 ms | 3.8 ms / 5.7 ms | 3.9 ms / 5.0 ms | 2.9 ms / 3.5 ms |
| Posts: export | 141 ms / 169 ms | 222 ms / 273 ms | 231 ms / 240 ms | 249 ms / 295 ms |
| Comments: list | 2.7 ms / 4.2 ms | 4.1 ms / 5.7 ms | 4.0 ms / 5.4 ms | 3.0 ms / 3.7 ms |
| Dashboard | 2.4 ms / 3.8 ms | 8.1 ms / 9.4 ms | 5.4 ms / 6.9 ms | 6.4 ms / 6.8 ms |

### Work per request

These measurements use PostgreSQL at a million rows except for the streamed export.

| Case | Queries | gzip | Peak heap |
|---|--:|--:|--:|
| Subscribers: list | 4 | 2.1 kB | 630 KiB |
| Subscribers: search | 4 | 2.6 kB | 635 KiB |
| Subscribers: sort by name | 4 | 2.7 kB | 637 KiB |
| Subscribers: filter | 4 | 2.2 kB | 635 KiB |
| Subscribers: deep page | 3 | 2.8 kB | 638 KiB |
| Subscribers: store, a redirect | 6 | 20 B | 331 KiB |
| Subscribers: bulk delete, a redirect | 203 | 20 B | 414 KiB |
| Posts: list | 15 | 10.3 kB | 904 KiB |
| Posts: list of 50 | 14 | 12.8 kB | 1,390 KiB |
| Posts: list again | 15 | 3.7 kB | 615 KiB |
| Posts: summaries | 2 | 0.2 kB | 527 KiB |
| Posts: search | 15 | 10.3 kB | 908 KiB |
| Posts: search an author | 16 | 10.5 kB | 908 KiB |
| Posts: search for pho | 13 | 9.4 kB | 908 KiB |
| Posts: last page | 14 | 10.5 kB | 909 KiB |
| Posts: sort by title | 14 | 10.3 kB | 908 KiB |
| Posts: sort by author | 14 | 10.5 kB | 908 KiB |
| Posts: filter | 14 | 10.4 kB | 917 KiB |
| Posts: bell reload | 2 | 0.2 kB | 289 KiB |
| Posts: edit | 7 | 9.4 kB | 768 KiB |
| Posts: export, 10,000 rows streamed | 86 | 222.5 kB | 5,153 KiB |
| Posts: queued export, with the list it returns to | 8,223 | 13.8 kB | 9,069 KiB |
| Comments: list | 9 | 5.8 kB | 567 KiB |
| Dashboard | 7 | 3.7 kB | 350 KiB |

### Initial JavaScript per page

The bundle of `3296bcfe4`. Each row counts the files that one page and its layout import, with the entry's. Pages share most of them, so adding the rows would count those more than once. Both backends send the Brotli copies that the build writes.

| Page | Files | Size | Brotli |
|---|--:|--:|--:|
| `Resources/Index` | 10 | 1,091.5 kB | 304.4 kB |
| `Resources/Create` | 10 | 1,036.8 kB | 289.0 kB |
| `Resources/Edit` | 10 | 1,037.8 kB | 288.9 kB |
| `Resources/View` | 10 | 1,038.0 kB | 289.0 kB |
| `Dashboard` | 9 | 929.8 kB | 258.2 kB |
| `Pages/Show` | 13 | 1,079.4 kB | 302.7 kB |
| `Auth/Login` | 8 | 786.6 kB | 221.9 kB |

### What the numbers show

- **Partial reloads.** At a million posts the bell's p99 stayed under 2 ms on every engine. The whole list took 21.4 ms at the median on PostgreSQL and 256 ms on MariaDB.
- **Exact counts.** Counting every post is most of that list. On PostgreSQL the count took 21.8 ms in the request whose plans the report keeps, and the page's posts 1.2 ms. A count limit, or a pagination without a total, spares it.
- **Deep offsets.** Page 10,000 of the subscribers took 234 ms on PostgreSQL and 2.14 s on MySQL, against 3.2 ms and 35.1 ms for the first page. The database reads and drops half a million rows before it. Cursor pagination starts where the last page ended.
- **Sorts without an index.** No index holds an order by another table's column. The sort by author read and sorted a million joined rows: 270 ms on PostgreSQL, 3.69 s on MySQL and 2.96 s on MariaDB. SQLite also sorted the titles in a temporary B-tree, at 337 ms.
- **Contains searches.** The trigram indexes kept the subscriber search at 34.1 ms on PostgreSQL. MySQL and MariaDB have none for it, and took 741 ms and 749 ms.
- **Ranked searches.** The search for an author found 143,000 posts and the one for a word of the text 50,000. Each match is sorted, and they took 1.11 s and 233 ms on PostgreSQL.
- **Pages of one record.** Opening a post to edit took 2.5 ms on PostgreSQL, at 10,000 posts and at a million alike.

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

Against a baseline, the run fails when a case's queries or policy calls grow, its payload by more than 5% or its peak heap by more than 25%. The report lists slower medians without failing, because latency depends on the machine.

The query listener sees placeholders without their bound values. PostgreSQL supplies generic plans and SQLite runs `EXPLAIN QUERY PLAN` with null placeholders. For MySQL and MariaDB, the benchmark turns on the server's slow query log during one request of each case and reads the statements with their values from it. It runs them again under `EXPLAIN ANALYZE` on MySQL and `ANALYZE FORMAT=JSON` on MariaDB. Those runs share a limit of 20 minutes, past which the report shows the server's estimate. Open the folded block for a case to see its three slowest plans.

Missing expected plan nodes fail the run. Checks include the full-text index, an author search without a `BitmapOr`, SQLite's `posts_fts` scan, and an index that serves the whole order of the posts list, its filter and its last page without a sort. At 100,000 subscribers and above the count must use the trigram indexes.

Compare runs with equivalent data, build settings and database state. Measure network and browser time separately.

## Why it works this way

Inertia partial reloads and deferred props let the server skip unrelated work. The table declaration controls whether a user needs a total or a ranked search. Those choices affect which records appear and how users move through them.

Ranking every direct text match preserves relevance across the result set. An arbitrary cap could hide the best match. Scoring posts found only by author would parse text unrelated to the match. Halogen keeps those posts in list order after the ranked results.

Filament's default word search uses `LIKE` and the table's sort. A `searchUsing()` callback can supply other results. For a useful comparison, measure the same task with the same permitted records and include what the browser receives.

Halogen reads a related label through the declared relationship, while policies and hooks receive whole models for the main list. A small page can still be slow if each policy makes a costly query. Measure those checks before changing pagination.

## See also

- How-to: [Keep large tables fast](../tables/large-tables.md)
- How-to: [Paginate and count](../tables/pagination.md)
- How-to: [Search a table](../tables/search.md)
- How-to: [Diagnose and tune performance](../deployment/performance.md)
