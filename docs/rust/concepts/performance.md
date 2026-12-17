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

Every protected request runs middleware and checks access. Halogen builds page props with closures, so a partial reload can skip unrelated work. The bell asks for the unread count. Its compressed response is 0.2 kB. The posts list sends 10.5 kB, including records, query state and row abilities. A browser that kept the schema and the navigation from an earlier page gets 3.7 kB instead.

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

The Forge's capped subscriber count took 3.5 ms on PostgreSQL and 1.5 ms on SQLite at a million rows. The exact posts count reads all matching posts, and took 30.6 ms and 18.7 ms. Page turns can reuse a count while the query stays the same.

When a numbered page falls in the second half of a list ordered by columns, Halogen can read from the end in reverse order. The last page of posts uses a backward index scan on PostgreSQL. That avoids walking the preceding 99,999 pages.

The default page choices are 10, 25, 50 and 100. `max_selectable_records` defaults to 1,000 and bounds both larger page choices and bulk selections. Raising a page size increases the number of records the server loads and authorizes.

## Search modes and their plans

A contains search can scan the table. PostgreSQL [trigram search](../tables/search.md#trigram) can use a `gin_trgm_ops` index for each searchable column. Other engines use contains matching for that mode. [Engine search](../tables/search.md#engine) obtains a bounded set of keys and applies the resource scope.

Search accepts up to 1,000 characters. Beyond 50 terms Halogen searches the input as a whole. Neither limit bounds the number of rows the database must examine. Check the plan with the user's sort and filters in place.

The subscriber count combines three trigram indexes with `BitmapOr`. The `BitmapAnd` narrows the matches to the publication and filter. The page needs 50 matches alone. Its query took 8.9 ms in the same request, against 54.0 ms for the count. MySQL and MariaDB walk the primary key until they find the 50, and read 1,748 rows for them.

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

An [export](../resources/exports.md) can stream up to `ExportAction::max_rows`, 50,000 rows by default. It reads the keys of its records in one query, in the list's order, then the records 500 at a time. The server writes the file as it reads, without holding all its rows in memory. Streaming 10,000 posts took 86 queries and 216 ms on PostgreSQL.

Larger exports, formats such as XLSX and actions marked `queued` use a batch of jobs. A planning job freezes the matching keys in ranges of 10,000. Each range job writes its part a page at a time. A database notification links to the assembled file. At a million posts, the queued case took 8,223 queries and peaked at 9,106 KiB on PostgreSQL. The benchmark fails the case above 16 MiB of heap.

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
| Report | [49971212574](https://github.com/halogenhq/halogen/actions/runs/49971212574) |
| Commit | `bbb7734c5` |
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
| Subscribers: list | 5.1 ms / 5.7 ms | 40.9 ms / 46.9 ms | 35.1 ms / 37.4 ms | 2.5 ms / 2.8 ms |
| Subscribers: search | 45.7 ms / 48.4 ms | 822 ms / 868 ms | 658 ms / 713 ms | 50.6 ms / 56.6 ms |
| Subscribers: sort by name | 5.0 ms / 7.6 ms | 39.3 ms / 43.6 ms | 35.1 ms / 37.8 ms | 2.5 ms / 2.7 ms |
| Subscribers: filter | 11.9 ms / 13.1 ms | 19.9 ms / 22.6 ms | 20.4 ms / 26.4 ms | 4.9 ms / 5.2 ms |
| Subscribers: deep page | 302 ms / 324 ms | 2.44 s / 2.50 s | 173 ms / 184 ms | 57.7 ms / 58.2 ms |
| Subscribers: store | 3.0 ms / 3.8 ms | 3.7 ms / 4.8 ms | 1.6 ms / 1.9 ms | 0.9 ms / 1.0 ms |
| Subscribers: bulk delete | 80.2 ms / 92.1 ms | 166 ms / 280 ms | 43.4 ms / 56.8 ms | 19.2 ms / 21.4 ms |
| Posts: list | 32.4 ms / 34.8 ms | 70.6 ms / 82.9 ms | 244 ms / 287 ms | 19.8 ms / 20.4 ms |
| Posts: list of 50 | 33.6 ms / 36.6 ms | 69.5 ms / 76.0 ms | 245 ms / 259 ms | 21.0 ms / 21.9 ms |
| Posts: list again | 29.9 ms / 31.5 ms | 67.8 ms / 73.4 ms | 245 ms / 290 ms | 19.1 ms / 21.7 ms |
| Posts: summaries | 197 ms / 227 ms | 976 ms / 986 ms | 259 ms / 308 ms | 181 ms / 184 ms |
| Posts: search | 329 ms / 478 ms | 547 ms / 620 ms | 430 ms / 491 ms | 105 ms / 114 ms |
| Posts: search an author | 655 ms / 678 ms | 580 ms / 600 ms | 729 ms / 786 ms | 175 ms / 195 ms |
| Posts: search for pho | 10.9 ms / 12.8 ms | 4.9 ms / 5.4 ms | 3.9 ms / 5.7 ms | 2.8 ms / 3.5 ms |
| Posts: last page | 34.2 ms / 37.2 ms | 72.9 ms / 74.9 ms | 245 ms / 286 ms | 19.9 ms / 20.5 ms |
| Posts: sort by title | 33.6 ms / 34.5 ms | 72.6 ms / 77.8 ms | 244 ms / 293 ms | 215 ms / 223 ms |
| Posts: sort by author | 149 ms / 163 ms | 254 ms / 283 ms | 1.51 s / 1.56 s | 63.3 ms / 72.0 ms |
| Posts: filter | 63.3 ms / 71.0 ms | 58.2 ms / 59.7 ms | 270 ms / 310 ms | 17.2 ms / 18.4 ms |
| Posts: bell reload | 0.9 ms / 1.1 ms | 0.9 ms / 1.1 ms | 0.5 ms / 0.8 ms | 0.4 ms / 0.5 ms |
| Posts: edit | 4.4 ms / 5.4 ms | 3.6 ms / 4.9 ms | 2.7 ms / 3.8 ms | 2.0 ms / 2.3 ms |
| Posts: queued export | 35.2 s / 35.6 s | 29.1 s / 29.7 s | 25.1 s / 27.3 s | 17.6 s / 17.6 s |
| Comments: list | 4.3 ms / 6.0 ms | 3.9 ms / 6.1 ms | 2.7 ms / 3.8 ms | 1.9 ms / 2.5 ms |
| Dashboard | 153 ms / 162 ms | 885 ms / 904 ms | 320 ms / 367 ms | 479 ms / 530 ms |

### Latency at 10,000 rows

These are the corresponding p50 and p99 values for the smaller dataset.

| Case | PostgreSQL | MySQL | MariaDB | SQLite |
|---|--:|--:|--:|--:|
| Subscribers: list | 3.6 ms / 4.2 ms | 14.9 ms / 15.5 ms | 9.8 ms / 10.8 ms | 2.0 ms / 2.1 ms |
| Subscribers: search | 4.1 ms / 5.5 ms | 12.4 ms / 13.4 ms | 7.8 ms / 8.1 ms | 2.4 ms / 3.1 ms |
| Subscribers: sort by name | 3.7 ms / 4.2 ms | 14.7 ms / 15.2 ms | 9.9 ms / 10.1 ms | 2.0 ms / 2.1 ms |
| Subscribers: filter | 2.9 ms / 3.4 ms | 5.2 ms / 5.7 ms | 3.9 ms / 4.2 ms | 1.5 ms / 1.6 ms |
| Subscribers: deep page | 3.6 ms / 3.9 ms | 13.0 ms / 13.6 ms | 3.3 ms / 3.4 ms | 1.7 ms / 1.7 ms |
| Subscribers: store | 2.8 ms / 3.4 ms | 3.5 ms / 4.4 ms | 1.6 ms / 1.8 ms | 1.0 ms / 18.4 ms |
| Subscribers: bulk delete | 84.9 ms / 286 ms | 162 ms / 386 ms | 42.8 ms / 265 ms | 18.9 ms / 19.4 ms |
| Posts: list | 6.6 ms / 10.4 ms | 5.6 ms / 7.3 ms | 4.9 ms / 6.2 ms | 3.0 ms / 3.6 ms |
| Posts: list of 50 | 7.9 ms / 10.3 ms | 6.6 ms / 8.7 ms | 6.0 ms / 7.4 ms | 3.8 ms / 4.5 ms |
| Posts: list again | 4.8 ms / 7.1 ms | 4.6 ms / 6.4 ms | 4.0 ms / 5.4 ms | 2.2 ms / 2.3 ms |
| Posts: summaries | 3.2 ms / 5.0 ms | 8.9 ms / 9.6 ms | 2.1 ms / 2.8 ms | 2.3 ms / 2.6 ms |
| Posts: search | 10.0 ms / 14.4 ms | 9.5 ms / 13.8 ms | 6.8 ms / 10.3 ms | 4.2 ms / 6.4 ms |
| Posts: search an author | 14.7 ms / 17.3 ms | 11.0 ms / 14.1 ms | 7.6 ms / 10.3 ms | 5.4 ms / 6.0 ms |
| Posts: search for pho | 5.4 ms / 6.9 ms | 4.5 ms / 7.8 ms | 3.1 ms / 6.6 ms | 2.6 ms / 2.8 ms |
| Posts: last page | 6.3 ms / 7.2 ms | 6.0 ms / 7.8 ms | 4.7 ms / 5.7 ms | 2.8 ms / 3.3 ms |
| Posts: sort by title | 5.9 ms / 6.8 ms | 5.2 ms / 7.1 ms | 4.5 ms / 6.2 ms | 4.9 ms / 6.1 ms |
| Posts: sort by author | 8.3 ms / 9.9 ms | 8.0 ms / 10.3 ms | 17.0 ms / 18.8 ms | 3.4 ms / 3.7 ms |
| Posts: filter | 6.2 ms / 8.1 ms | 5.1 ms / 7.2 ms | 4.6 ms / 6.4 ms | 2.8 ms / 3.2 ms |
| Posts: bell reload | 0.9 ms / 1.0 ms | 0.8 ms / 1.1 ms | 0.5 ms / 0.6 ms | 0.4 ms / 0.5 ms |
| Posts: edit | 4.3 ms / 5.4 ms | 3.3 ms / 4.7 ms | 2.4 ms / 3.2 ms | 2.1 ms / 2.2 ms |
| Posts: export | 216 ms / 227 ms | 219 ms / 242 ms | 192 ms / 281 ms | 139 ms / 159 ms |
| Comments: list | 4.3 ms / 7.2 ms | 3.8 ms / 4.9 ms | 2.6 ms / 3.3 ms | 2.0 ms / 2.5 ms |
| Dashboard | 5.8 ms / 7.0 ms | 6.7 ms / 7.7 ms | 3.6 ms / 4.2 ms | 3.3 ms / 3.8 ms |

### Work per request

These measurements use PostgreSQL at a million rows except for the streamed export.

| Case | Queries | gzip | Peak heap |
|---|--:|--:|--:|
| Subscribers: list | 4 | 2.1 kB | 639 KiB |
| Subscribers: search | 4 | 2.6 kB | 643 KiB |
| Subscribers: sort by name | 4 | 2.7 kB | 646 KiB |
| Subscribers: filter | 4 | 2.2 kB | 643 KiB |
| Subscribers: deep page | 3 | 2.8 kB | 647 KiB |
| Subscribers: store, a redirect | 6 | 20 B | 339 KiB |
| Subscribers: bulk delete, a redirect | 203 | 20 B | 422 KiB |
| Posts: list | 15 | 10.5 kB | 935 KiB |
| Posts: list of 50 | 14 | 13.0 kB | 1,422 KiB |
| Posts: list again | 15 | 3.7 kB | 640 KiB |
| Posts: summaries | 2 | 0.2 kB | 545 KiB |
| Posts: search | 16 | 10.5 kB | 939 KiB |
| Posts: search an author | 17 | 10.7 kB | 939 KiB |
| Posts: search for pho | 14 | 9.6 kB | 939 KiB |
| Posts: last page | 14 | 10.7 kB | 940 KiB |
| Posts: sort by title | 14 | 10.4 kB | 939 KiB |
| Posts: sort by author | 15 | 10.7 kB | 939 KiB |
| Posts: filter | 14 | 10.6 kB | 948 KiB |
| Posts: bell reload | 2 | 0.2 kB | 295 KiB |
| Posts: edit | 7 | 9.5 kB | 789 KiB |
| Posts: export, 10,000 rows streamed | 86 | 222.4 kB | 5,220 KiB |
| Posts: queued export, with the list it returns to | 8,223 | 14.0 kB | 9,106 KiB |
| Comments: list | 9 | 5.8 kB | 588 KiB |
| Dashboard | 7 | 3.8 kB | 358 KiB |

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

- **Partial reloads.** At a million posts the bell's p99 stayed under 2 ms on every engine. The whole list took 32.4 ms at the median on PostgreSQL and 244 ms on MariaDB, which counts the posts with a scan of the whole table once its connection runs the count's prepared statement again ([MySQL and MariaDB](../reference/databases.md#mysql-and-mariadb)).
- **Exact counts.** Counting every post is most of that list. On PostgreSQL the count took 30.6 ms in the request whose plans the report keeps, and the page's posts 2.0 ms. A count limit, or a pagination without a total, spares it.
- **Deep offsets.** Page 10,000 of the subscribers took 302 ms on PostgreSQL and 2.44 s on MySQL, against 5.1 ms and 40.9 ms for the first page. The database reads and drops half a million rows before it. Cursor pagination starts where the last page ended.
- **Sorts by another table.** No index holds an order by another table's column, so the sort by author sorts a million posts. It sorts their keys alone, which an index of the posts by publication, author and key covers, then reads the page's posts: 149 ms on PostgreSQL, 254 ms on MySQL, 1.51 s on MariaDB and 63.3 ms on SQLite. MariaDB runs the keys' prepared statement again without that index, and reads each post's row. SQLite also sorted the titles in a temporary B-tree, at 215 ms.
- **Contains searches.** The trigram indexes kept the subscriber search at 45.7 ms on PostgreSQL. MySQL and MariaDB have none for it, and took 822 ms and 658 ms.
- **Ranked searches.** The search for an author found 143,000 posts and the one for a word of the text 50,000. Each match is sorted, and they took 655 ms and 329 ms on PostgreSQL.
- **Pages of one record.** Opening a post to edit took 4.4 ms on PostgreSQL at a million posts and 4.3 ms at 10,000.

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

The query listener sees placeholders without their bound values. PostgreSQL supplies generic plans and SQLite runs `EXPLAIN QUERY PLAN` with null placeholders. For MySQL and MariaDB, the benchmark turns on the server's slow query log, sends one request of each case on the connections that the log opens, and reads the statements of the next request with their values from it. That request runs each statement again, as every sample does, and its times are those of the statements in the report. The benchmark then runs each one as a query under `EXPLAIN ANALYZE` on MySQL and `ANALYZE FORMAT=JSON` on MariaDB, which plan it as a first run. Those runs share a limit of 20 minutes, past which the report shows the server's estimate. Open the folded block for a case to see its three slowest plans.

Missing expected plan nodes fail the run. Checks include the full-text index, an author search without a `BitmapOr`, SQLite's `posts_fts` scan, an index that serves the whole order of the posts list, its filter and its last page without a sort, and the index of the posts by author that covers the keys of the sort by author. At 100,000 subscribers and above the count must use the trigram indexes.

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
