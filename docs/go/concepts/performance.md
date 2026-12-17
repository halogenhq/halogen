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

Start with the visit that feels slow. Measure the query, response size and browser work separately. In The Forge, reloading the notification bell on a page of a million posts takes three queries. Opening the list takes 14. The difference comes from the props each visit asks the server to compute.

The [benchmark](#the-benchmark) measures the server at 10,000 and 1,000,000 records. Use its cases to choose a comparable visit in your panel. Keep the user's scope, filters, sort order and visible columns in the measurement.

## Work per visit

Every protected request runs middleware and checks access. Halogen builds page props with functions, so a partial reload can skip unrelated work. The bell asks for the unread count. Its compressed response is 0.2 kB. The posts list sends 11.2 kB, including records, query state and row abilities. A browser that kept the schema and the navigation from an earlier page gets 3.7 kB instead.

Tab counts arrive later. One query counts every tab with a badge, without loading models. The [summaries](../tables/summaries.md) of every matching record arrive in another request, so the rows wait for neither. Eager widgets arrive with the page. A chart can wait until it enters the viewport. A lazy computed column can fetch values for the rows in view.

A [lazy list](../tables/large-tables.md#show-the-list-before-its-records) draws the page before fetching its records. Check the partial reload when measuring the list query. In the subscriber case a page of 50 records takes four queries and 2.1 kB compressed.

Inertia can reuse the schema and navigation. Relationship filter options depend on the request's permissions, so they stay separate. Halogen fetches selected labels together with one `IN` query.

A list loads whole models for policies, hooks and computed columns. The fields that reach the browser are a separate [projection](schema-and-renderers.md#schema-and-request-values). If the list never uses a large document or binary value, consider keeping it on a related model.

A [relationship column](../tables/relationship-columns.md) on a belongs-to relation can read the displayed column through the relation's owner key and filter. Counts, presence checks, sums and averages use subqueries or a query for the page when the list already joins another table. A different relation kind or a value that can't be ordered can require a batch of related records.

Look for application functions that issue one query per row. Bulk operations also grow with the selection because each record has its own authorization, write and events. Deleting 50 subscribers took 202 queries.

## Counts and pagination

Choose pagination by what the user needs to know before moving on.

| User needs | Table choice |
|---|---|
| Numbered pages and an exact total | Default pagination |
| Previous and next without a total | `SimplePaginate` |
| Navigation without deep offsets | `CursorPaginate` |
| Exact counts up to a threshold on the list and its tabs | `CountLimit` |

Pass this function to the customers resource's `Table` method. It makes the name searchable and sortable and sets the count limit on the table itself.

::include[../../../go/examples/shop/docs/concepts/performance/admin/customers.go#concepts/performance/1]{meta='title="admin/customers.go"'}

At most 10,000 matches give an exact count. One more match lets the panel display **10000+**. The database can stop counting there. Finding those matches can still be expensive if few rows pass the filters.

The Forge's capped subscriber count took 5.3 ms on PostgreSQL and 5.2 ms on SQLite at a million rows. The exact posts count reads all matching posts, and took 33.2 ms and 44.9 ms. Page turns can reuse a count while the query stays the same.

When a numbered page falls in the second half of a list ordered by columns, Halogen can read from the end in reverse order. The last page of posts uses a backward index scan on PostgreSQL. That avoids walking the preceding 99,999 pages.

The default page choices are 10, 25, 50 and 100. `MaxSelectableRecords` defaults to 1,000 and bounds both larger page choices and bulk selections. Raising a page size increases the number of records the server loads and authorizes.

## Search modes and their plans

A contains search can scan the table. PostgreSQL [trigram search](../tables/search.md#trigram) can use a `gin_trgm_ops` index for each searchable column. Other engines use contains matching for that mode. [Engine search](../tables/search.md#engine) obtains a bounded set of keys and applies the resource scope.

Search accepts up to 1,000 characters. Beyond 50 terms Halogen searches the input as a whole. Neither limit bounds the number of rows the database must examine. Check the plan with the user's sort and filters in place.

The subscriber count combines three trigram indexes with `BitmapOr`. The `BitmapAnd` narrows the matches to the publication and filter. The page needs 50 matches alone. Its query took 10.5 ms in the same request, against 50.8 ms for the count.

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

An export can stream up to `MaxRows` of its `Exporter`, 50,000 rows by default. It reads the keys of its records in one query, in the list's order, then the records 500 at a time. The server writes the file as it reads, without holding all its rows in memory. The functions of a column that the user leaves out never run. Streaming 10,000 posts took 87 queries and 281 ms on PostgreSQL.

Larger exports, formats such as XLSX and exporters marked `Queued` use a batch of jobs. A planning job freezes the matching keys in ranges of 10,000. Each range job writes its part a page at a time, and the last job streams the parts into the file, so no job holds a part or the file in memory. A database notification links to the assembled file. At a million posts, the queued case took 8,325 queries. The benchmark runs its 100 range jobs one after the other, where your [workers](../deployment/workers.md) run as many at once as they are.

## Browser loading and budgets

The renderer splits pages and optional controls with dynamic imports. Editors, charts and modal content can load on demand. Versioned asset URLs let the browser cache unchanged files across visits.

The renderer keeps a [size budget](https://github.com/halogenhq/halogen/blob/main/packages/react/.size-limit.js) for the login, the dashboard, a list and the Create, Edit and View pages. Each counts the JavaScript that the page loads before it shows, with its layout and every file they import. The [per-page figures](#initial-javascript-per-page) show one build.

The Forge has a second set of [budgets](https://github.com/halogenhq/halogen/blob/main/conformance/browser/trace-budgets.ts), for the round trips, requests and bytes that a browser needs to open its dashboard, posts list and post form. They cover a first visit and a repeat visit with a warm cache. The trace opens the same pages [rendered on the server](../deployment/server-rendering.md#decide-whether-you-need-it) too, whose content shows with the document. Measure your own extensions separately.

## The benchmark

The Go Forge's [panel benchmark](https://github.com/halogenhq/halogen/blob/main/go/examples/demo/bench/bench_test.go) sends requests through routing, middleware, policies, Halogen and the database without opening a network socket. It grows the subscribers, posts and comments tables to each requested size, with the rows and the cases of the Rust edition's benchmark.

Each case reports median and 99th-percentile latency, CPU time, queries, policy calls, payload and allocations, with the plans of its queries. It samples for about ten seconds.

### Machine and engines

| Setting | CI run |
|---|---|
| Report | [49967451465](https://github.com/halogenhq/halogen/actions/runs/49967451465) |
| Commit | `b151185f6` |
| Machine | A GitHub-hosted `ubuntu-latest` runner for each engine, with 4 CPUs and 16 GB |
| PostgreSQL | 19.0 with 4 GB `effective_cache_size`, 128 MB `shared_buffers`, 4 MB `work_mem` |
| SQLite | 3.54.1 |

Hosted runners share their hardware, and each engine ran on a runner of its own. Compare sizes and cases within an engine before you compare engines. The Go benchmark covers no MySQL or MariaDB. The Rust edition's page has both, for the same lists and indexes.

### Latency at 1,000,000 rows

Each cell gives p50 followed by p99.

| Case | PostgreSQL | SQLite |
|---|--:|--:|
| Subscribers: list | 5.4 ms / 9.3 ms | 3.8 ms / 6.3 ms |
| Subscribers: search | 50.8 ms / 62.1 ms | 98.3 ms / 101 ms |
| Subscribers: sort by name | 5.3 ms / 9.0 ms | 3.8 ms / 6.1 ms |
| Subscribers: filter | 12.4 ms / 16.7 ms | 14.3 ms / 16.9 ms |
| Subscribers: deep page | 345 ms / 369 ms | 91.4 ms / 93.7 ms |
| Subscribers: store | 2.3 ms / 6.5 ms | 1.2 ms / 2.3 ms |
| Subscribers: bulk delete | 73.6 ms / 88.0 ms | 23.3 ms / 28.4 ms |
| Posts: list | 37.6 ms / 48.1 ms | 48.5 ms / 52.6 ms |
| Posts: list of 50 | 40.2 ms / 54.1 ms | 49.6 ms / 53.8 ms |
| Posts: list again | 36.6 ms / 50.9 ms | 46.3 ms / 49.7 ms |
| Posts: summaries | 162 ms / 187 ms | 254 ms / 258 ms |
| Posts: search | 366 ms / 554 ms | 258 ms / 271 ms |
| Posts: search an author | 1.46 s / 1.51 s | 371 ms / 385 ms |
| Posts: search for pho | 13.6 ms / 18.7 ms | 4.4 ms / 7.1 ms |
| Posts: last page | 38.7 ms / 52.6 ms | 44.5 ms / 49.3 ms |
| Posts: sort by title | 37.6 ms / 44.3 ms | 332 ms / 342 ms |
| Posts: sort by author | 276 ms / 304 ms | 409 ms / 418 ms |
| Posts: filter | 61.4 ms / 78.3 ms | 29.3 ms / 32.6 ms |
| Posts: bell reload | 1.1 ms / 2.8 ms | 0.4 ms / 0.9 ms |
| Posts: edit | 4.9 ms / 9.8 ms | 2.6 ms / 5.1 ms |
| Posts: queued export | 35.6 s / 35.6 s | 26.9 s / 26.9 s |
| Comments: list | 4.8 ms / 9.2 ms | 2.6 ms / 4.7 ms |
| Dashboard | 148 ms / 169 ms | 615 ms / 647 ms |

The queued export ran one time, so its p50 and p99 are the same.

### Latency at 10,000 rows

These are the corresponding p50 and p99 values for the smaller dataset.

| Case | PostgreSQL | SQLite |
|---|--:|--:|
| Subscribers: list | 4.4 ms / 7.8 ms | 3.1 ms / 5.5 ms |
| Subscribers: search | 5.6 ms / 9.2 ms | 4.4 ms / 6.3 ms |
| Subscribers: sort by name | 4.3 ms / 7.7 ms | 3.0 ms / 4.9 ms |
| Subscribers: filter | 3.2 ms / 6.7 ms | 2.3 ms / 4.2 ms |
| Subscribers: deep page | 4.0 ms / 7.4 ms | 2.4 ms / 4.5 ms |
| Subscribers: store | 2.4 ms / 5.8 ms | 1.1 ms / 2.3 ms |
| Subscribers: bulk delete | 74.7 ms / 86.5 ms | 22.8 ms / 27.4 ms |
| Posts: list | 8.1 ms / 13.0 ms | 4.7 ms / 7.5 ms |
| Posts: list of 50 | 10.1 ms / 14.9 ms | 6.0 ms / 9.0 ms |
| Posts: list again | 6.6 ms / 10.9 ms | 3.5 ms / 5.9 ms |
| Posts: summaries | 2.6 ms / 5.0 ms | 2.7 ms / 3.9 ms |
| Posts: search | 11.6 ms / 16.3 ms | 6.5 ms / 9.5 ms |
| Posts: search an author | 16.2 ms / 21.7 ms | 8.8 ms / 11.5 ms |
| Posts: search for pho | 7.2 ms / 11.7 ms | 4.0 ms / 6.8 ms |
| Posts: last page | 8.1 ms / 12.9 ms | 4.7 ms / 7.5 ms |
| Posts: sort by title | 7.8 ms / 12.4 ms | 7.6 ms / 10.7 ms |
| Posts: sort by author | 11.2 ms / 16.3 ms | 8.4 ms / 11.4 ms |
| Posts: filter | 7.8 ms / 13.2 ms | 4.5 ms / 7.4 ms |
| Posts: bell reload | 1.1 ms / 2.6 ms | 0.4 ms / 0.9 ms |
| Posts: edit | 4.8 ms / 9.0 ms | 2.6 ms / 5.1 ms |
| Posts: export | 281 ms / 305 ms | 226 ms / 230 ms |
| Comments: list | 4.7 ms / 9.1 ms | 2.6 ms / 4.7 ms |
| Dashboard | 5.6 ms / 10.0 ms | 3.4 ms / 5.3 ms |

### Work per request

These measurements use PostgreSQL at a million rows except for the streamed export. Allocations are what the whole request asked the heap for, rather than its peak.

| Case | Queries | gzip | Allocated |
|---|--:|--:|--:|
| Subscribers: list | 4 | 2.1 kB | 860 KiB |
| Subscribers: search | 4 | 2.6 kB | 894 KiB |
| Subscribers: sort by name | 4 | 2.1 kB | 863 KiB |
| Subscribers: filter | 4 | 2.2 kB | 869 KiB |
| Subscribers: deep page | 3 | 2.9 kB | 868 KiB |
| Subscribers: store, a redirect | 5 | 20 B | 191 KiB |
| Subscribers: bulk delete, a redirect | 202 | 20 B | 1,655 KiB |
| Posts: list | 14 | 11.2 kB | 1,620 KiB |
| Posts: list of 50 | 13 | 14.1 kB | 2,732 KiB |
| Posts: list again | 14 | 3.7 kB | 1,022 KiB |
| Posts: summaries | 3 | 0.3 kB | 150 KiB |
| Posts: search | 16 | 11.2 kB | 1,681 KiB |
| Posts: search an author | 18 | 11.5 kB | 1,707 KiB |
| Posts: search for pho | 13 | 10.1 kB | 1,335 KiB |
| Posts: last page | 13 | 11.5 kB | 1,615 KiB |
| Posts: sort by title | 13 | 11.2 kB | 1,623 KiB |
| Posts: sort by author | 14 | 11.4 kB | 1,617 KiB |
| Posts: filter | 13 | 11.3 kB | 1,625 KiB |
| Posts: bell reload | 3 | 0.2 kB | 143 KiB |
| Posts: edit | 8 | 10.2 kB | 1,064 KiB |
| Posts: export, 10,000 rows streamed | 87 | 230.8 kB | 50,834 KiB |
| Posts: queued export, with the list it returns to | 8,325 | 14.7 kB | 4.9 GiB |
| Comments: list | 9 | 5.9 kB | 969 KiB |
| Dashboard | 8 | 3.9 kB | 447 KiB |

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

- **Partial reloads.** At a million posts the bell's p99 was 2.8 ms on PostgreSQL and 0.9 ms on SQLite. The whole list took 37.6 ms and 48.5 ms at the median.
- **Exact counts.** Counting every post is most of that list. It took 33.2 ms on PostgreSQL and 44.9 ms on SQLite in the requests whose plans the reports keep. A count limit, or a pagination without a total, spares it.
- **Deep offsets.** Page 10,000 of the subscribers took 345 ms on PostgreSQL and 91.4 ms on SQLite, against 5.4 ms and 3.8 ms for the first page. The database reads and drops half a million rows before it. Cursor pagination starts where the last page ended.
- **Sorts without an index.** No index holds an order by another table's column. The sort by author read and sorted a million joined rows, at 276 ms on PostgreSQL and 409 ms on SQLite. SQLite also sorted the titles in a temporary B-tree, at 332 ms.
- **Ranked searches.** A search for an author finds that author's posts beside those whose text has the name, and each match is sorted. It took 1.46 s on PostgreSQL, where a word of the text took 366 ms.
- **Pages of one record.** Opening a post to edit took 4.8 ms on PostgreSQL at 10,000 posts and 4.9 ms at a million.
- **Exports.** The export of a million posts took 35.6 s on PostgreSQL and 26.9 s on SQLite with one worker. It allocated 4.9 GiB in all, which is the sum of what the run asked for, rather than what the worker held at once.

### Running the benchmark

:::warning
The benchmark empties the database in `DATABASE_URL`. Use a disposable database whose name contains `bench`.
:::

Run from the Go Forge, `go/examples/demo`.

```shell
DATABASE_URL=postgres://127.0.0.1/halogen_bench BENCH_ROWS=10000,1000000 \
    go test -tags bench ./bench -run '^$' -bench . -benchtime 10s -timeout 0
```

An SQLite URL, such as `sqlite:///tmp/halogen_bench.sqlite`, measures that engine. `BENCH_REUSE=1` keeps the database that an earlier run left, `BENCH_OUT` names a JSON report to write and `BENCH_BASELINE` an earlier one to compare with. Standard output includes Markdown tables.

Against a baseline, the run fails when a case's queries or policy calls grow, or its payload by more than 5%. The report lists slower medians without failing, because latency depends on the machine.

The query listener sees placeholders without their bound values. PostgreSQL supplies generic plans and SQLite runs `EXPLAIN QUERY PLAN` with null placeholders. Open the folded block for a case to see its three slowest plans.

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
