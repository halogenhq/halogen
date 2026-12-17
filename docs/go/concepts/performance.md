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

Start with the visit that feels slow, and measure its queries, its response and the browser's work apart. In The Forge, at a million posts, the notification bell's reload runs three queries and the posts list runs 14. The difference is the props that each visit asks the server for.

The [benchmark](#the-benchmark) measures the server at 10,000 and 1,000,000 rows. Pick the case closest to your slow visit, and measure it with the user's scope, filters, sort and visible columns in place.

## Work per visit

Every request to a panel's pages runs its middleware and asks the policy. Halogen computes the costly page props in functions, so a partial reload runs only those of the props it names. The bell's reload asks for the unread count alone, and its gzipped response is 0.2 kB. The whole posts list sends 11.2 kB: the records, the query and each row's abilities. A visit back to the list sends 3.7 kB, since the browser kept the schema and the navigation from the first.

Some props follow the page. The tabs' badge counts arrive after it, all from one query that selects keys and loads no model. The [summaries](../tables/summaries.md) of every matching record come in a request of their own, so the rows wait for neither. A widget's data arrives right after the page, a chart's once it scrolls into view, and an `Eager()` widget's with the page. A `Lazy()` column computes its values for the rows of the page once the table shows.

A [lazy list](../tables/large-tables.md#show-the-list-before-its-records) draws its page first, then fetches its records in a partial reload. Measure that reload for the list's queries. In The Forge's subscribers list, it reads a page of 50 records in four queries and sends 2.1 kB.

The browser keeps the schema and the navigation across visits. A relationship filter's options depend on the user, so they travel in a prop of their own beside them.

A list loads whole models, since policies, hooks and computed columns take the record. What reaches the browser is a separate [projection](schema-and-renderers.md#schema-and-request-values) of the shown columns. Move a large document or a binary value that no list needs onto a related model.

A [relationship column](../tables/relationship-columns.md) loads the related records of the page's rows in one query for each relation, as the posts list loads its authors. A count, a presence check, a sum or an average of a relation takes one query for the page, with a subquery for each value.

Look for a function of yours that queries once per row. A bulk action grows with its selection, since each record has its own policy check, write and events. Deleting 50 subscribers ran 202 queries on PostgreSQL.

## Counts and pagination

Choose the pagination by what the user needs to know before moving on.

| The user needs | The table's choice |
|---|---|
| Numbered pages and an exact total | The default pagination |
| Previous and next, without a total | `SimplePaginate` |
| No deep offsets | `CursorPaginate` |
| Exact counts up to a limit, on the list and its tabs | `CountLimit` |

Pass this function to the customers resource's `Table`. It searches and sorts the customers by name, and counts 10,000 of them at most.

::include[../../../go/examples/shop/docs/concepts/performance/admin/customers.go#concepts/performance/1]{meta='title="admin/customers.go"'}

Up to 10,000 matches, the count is exact. Past that, the count reads 10,001 keys and stops, the pager shows **10000+** with previous and next pages, and no last page. The count still has to find those keys, which takes long when few rows pass the filters.

At a million rows, The Forge's capped subscriber count took 8.8 ms on PostgreSQL and 3.7 ms on SQLite. The exact posts count reads every post of the publication, and took 27.4 ms and 43.6 ms. A turn to another page carries the total in its URL, so the list doesn't count again.

When a numbered page lies in the second half of a list sorted by columns, Halogen reads it from the end, in the reverse order. On PostgreSQL the posts list's last page uses a backward index scan rather than walking the 99,999 pages before it.

A table offers pages of 10, 25, 50 and 100 records. `MaxSelectableRecords`, 1,000 unless set, bounds both the largest page and a bulk action's selection. A larger page is more records that the server loads and asks the policy about.

## Search modes and their plans

A contains search can scan the table. A [trigram search](../tables/search.md#trigram) uses a `gin_trgm_ops` index of each searchable column on PostgreSQL, and contains matching on the other engines. An [engine search](../tables/search.md#engine) takes at most 1,000 keys from the search engine and applies the resource's scope to them.

Halogen cuts a search to 1,000 characters, and searches one of more than 50 words as a whole. Neither limit bounds the rows that the database examines, so check the plan with the user's sort and filters in place.

The subscribers' count joins their three trigram indexes with a `BitmapOr`, and a `BitmapAnd` narrows the matches to the publication and the default filter. The page needs its first 50 matches alone. In the request whose plans the report keeps, the page's query took 9.7 ms and the count 46.9 ms.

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

Without a sort of the user's, a [full-text search](../tables/search.md#fulltext) lists the best matches first. The server reads it as a union of key sets: one from the full-text index, and one for each column or relationship searched beside it. It scores only what the index finds. A post found by its author's name alone follows the ranked posts in the list's order, and the count scores nothing.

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

Each set starts from its own index, and neither's plan depends on the other's. Reading both indexes into one bitmap costs PostgreSQL far more once a search matches many rows. A bitmap that outgrows `work_mem` forgets which rows of a block matched, so PostgreSQL rechecks every row of the block and parses its text again. Check the [server's settings](../deployment/performance.md) against your workload before you change them.

Ranking parses the text of each match on PostgreSQL. A [stored search vector](../tables/search.md#fulltext) keeps the parsed words in a column that your migration adds, as The Forge's posts have.

On SQLite, an FTS5 subquery gives each match's `rank` once, and the search joins it by key. MySQL and MariaDB score with `MATCH … AGAINST` on the full-text index. They explain a statement only with its values in place, so copy it from the slow query log to read its plan.

## Exports

An [export](../resources/exports.md) streams up to its `Exporter`'s `MaxRows`, 50,000 rows unless set. It reads the keys of its records in one query, in the list's order, then the records 500 at a time, and writes the file as it reads them, never holding the whole file in memory. Streaming 10,000 posts took 87 queries and 207 ms on PostgreSQL.

A larger export, a format that can't stream, such as XLSX, and an exporter marked `Queued` run as a queue batch. A planning job freezes the matching keys in ranges of 10,000. Each range's job writes its part a page at a time, and a last job streams the parts into the file, so no job holds a part or the file in memory. A database notification links the user to it. At a million posts, the queued case ran 8,325 queries on PostgreSQL. The benchmark runs the plan, the 100 range jobs and the last job one after another, where your [workers](../deployment/workers.md) run as many at once as you start.

## Browser loading and budgets

The renderer splits pages and optional controls into chunks that load with dynamic imports, so editors, charts and modals load when they're used. Every file's URL names its content, so the browser keeps unchanged files across visits and deploys.

The renderer's [size budget](https://github.com/halogenhq/halogen/blob/main/packages/react/.size-limit.js) bounds the entry, the login page, the dashboard, a list, the Create, Edit and View pages and the server-rendering bundle. Each page's budget counts the entry's and the page's chunks with every chunk that they import statically, in Brotli. The [per-page figures](#initial-javascript-per-page) show one build.

The Forge's [trace budgets](https://github.com/halogenhq/halogen/blob/main/conformance/browser/trace-budgets.ts) bound the round trips, requests and bytes that a browser needs to show and use its dashboard, posts list and post form, on a first visit and a repeat visit with a warm cache. The trace opens the same pages [rendered on the server](../deployment/server-rendering.md#decide-whether-you-need-it) too, whose content paints with the document. Measure your own components apart.

## The benchmark

The Go Forge's [panel benchmark](https://github.com/halogenhq/halogen/blob/main/go/examples/demo/bench/bench_test.go) sends each request through routing, middleware, policies, Halogen and the database, without a socket. It grows the subscribers, posts and comments to each requested number of rows, with the rows and the cases of the Rust edition's benchmark, under the same names.

Each case reports its median and 99th-percentile latency, CPU time, queries, policy calls, payload and allocations, with the plans of its queries. It samples for the `-benchtime` that the command gives, ten seconds below.

### Machine and engines

| Setting | CI run |
|---|---|
| Report | [49971212574](https://github.com/halogenhq/halogen/actions/runs/49971212574), and [49978235293](https://github.com/halogenhq/halogen/actions/runs/49978235293) for SQLite |
| Commit | `bbb7734c5`, and `837006aba` for SQLite |
| Machine | A GitHub-hosted `ubuntu-latest` runner for each engine, with 4 CPUs and 16 GB |
| PostgreSQL | 19.0 with 4 GB `effective_cache_size`, 128 MB `shared_buffers`, 4 MB `work_mem` |
| SQLite | 3.54.1 |

Hosted runners share their hardware, and each engine ran on a runner of its own. Compare sizes and cases within one engine before you compare engines. The Go benchmark explains its plans on PostgreSQL and SQLite alone, and these runs cover no MySQL or MariaDB.

### Latency at 1,000,000 rows

Each cell gives the p50, then the p99.

| Case | PostgreSQL | SQLite |
|---|--:|--:|
| Subscribers: list | 4.3 ms / 7.7 ms | 3.2 ms / 5.1 ms |
| Subscribers: search | 41.5 ms / 49.9 ms | 86.4 ms / 102 ms |
| Subscribers: sort by name | 4.2 ms / 7.3 ms | 3.2 ms / 5.3 ms |
| Subscribers: filter | 10.5 ms / 14.6 ms | 19.3 ms / 23.6 ms |
| Subscribers: deep page | 303 ms / 322 ms | 83.7 ms / 93.1 ms |
| Subscribers: store | 1.8 ms / 18.7 ms | 1.2 ms / 2.7 ms |
| Subscribers: bulk delete | 64.0 ms / 284 ms | 31.5 ms / 38.4 ms |
| Posts: list | 30.1 ms / 37.4 ms | 44.7 ms / 50.7 ms |
| Posts: list of 50 | 32.6 ms / 39.9 ms | 47.2 ms / 64.4 ms |
| Posts: list again | 29.2 ms / 35.3 ms | 44.1 ms / 49.2 ms |
| Posts: summaries | 143 ms / 170 ms | 242 ms / 287 ms |
| Posts: search | 271 ms / 406 ms | 243 ms / 265 ms |
| Posts: search an author | 440 ms / 480 ms | 306 ms / 355 ms |
| Posts: search for pho | 10.5 ms / 14.8 ms | 3.1 ms / 5.1 ms |
| Posts: last page | 31.3 ms / 38.2 ms | 46.8 ms / 50.3 ms |
| Posts: sort by title | 31.1 ms / 38.6 ms | 325 ms / 360 ms |
| Posts: sort by author | 126 ms / 147 ms | 123 ms / 145 ms |
| Posts: filter | 47.1 ms / 55.9 ms | 28.1 ms / 32.0 ms |
| Posts: bell reload | 0.8 ms / 2.1 ms | 0.3 ms / 0.7 ms |
| Posts: edit | 3.5 ms / 7.1 ms | 2.0 ms / 4.0 ms |
| Posts: queued export | 32.8 s / 32.8 s | 24.3 s / 24.3 s |
| Comments: list | 3.6 ms / 7.3 ms | 2.1 ms / 3.9 ms |
| Dashboard | 129 ms / 144 ms | 571 ms / 614 ms |

The queued export ran once, so its p50 and p99 are the same.

### Latency at 10,000 rows

The same cases, p50 then p99, at 10,000 rows of each table.

| Case | PostgreSQL | SQLite |
|---|--:|--:|
| Subscribers: list | 3.3 ms / 6.3 ms | 2.4 ms / 4.4 ms |
| Subscribers: search | 4.1 ms / 6.9 ms | 3.5 ms / 5.3 ms |
| Subscribers: sort by name | 3.4 ms / 6.4 ms | 2.4 ms / 4.5 ms |
| Subscribers: filter | 2.5 ms / 5.3 ms | 1.8 ms / 3.6 ms |
| Subscribers: deep page | 4.1 ms / 6.7 ms | 1.9 ms / 3.7 ms |
| Subscribers: store | 1.8 ms / 9.7 ms | 1.2 ms / 2.5 ms |
| Subscribers: bulk delete | 69.7 ms / 305 ms | 33.7 ms / 73.6 ms |
| Posts: list | 6.3 ms / 10.1 ms | 3.4 ms / 5.8 ms |
| Posts: list of 50 | 8.0 ms / 12.2 ms | 4.5 ms / 7.2 ms |
| Posts: list again | 5.0 ms / 8.8 ms | 2.8 ms / 4.9 ms |
| Posts: summaries | 2.4 ms / 4.9 ms | 2.6 ms / 4.6 ms |
| Posts: search | 9.3 ms / 13.3 ms | 4.9 ms / 7.4 ms |
| Posts: search an author | 12.2 ms / 16.7 ms | 7.3 ms / 10.0 ms |
| Posts: search for pho | 5.6 ms / 9.1 ms | 2.9 ms / 5.0 ms |
| Posts: last page | 6.4 ms / 10.4 ms | 3.5 ms / 5.6 ms |
| Posts: sort by title | 6.1 ms / 10.0 ms | 6.7 ms / 9.6 ms |
| Posts: sort by author | 8.0 ms / 11.8 ms | 4.5 ms / 6.9 ms |
| Posts: filter | 6.0 ms / 9.8 ms | 3.2 ms / 5.5 ms |
| Posts: bell reload | 0.8 ms / 2.2 ms | 0.3 ms / 0.7 ms |
| Posts: edit | 3.5 ms / 6.8 ms | 2.1 ms / 4.1 ms |
| Posts: export | 207 ms / 313 ms | 189 ms / 201 ms |
| Comments: list | 3.5 ms / 7.1 ms | 2.2 ms / 4.7 ms |
| Dashboard | 4.1 ms / 7.5 ms | 3.0 ms / 6.0 ms |

### Work per request

On PostgreSQL at a million rows, but the streamed export's at 10,000. Allocated is what the median request asked the heap for in all, not what it held at once.

| Case | Queries | gzip | Allocated |
|---|--:|--:|--:|
| Subscribers: list | 4 | 2.1 kB | 860 KiB |
| Subscribers: search | 4 | 2.6 kB | 894 KiB |
| Subscribers: sort by name | 4 | 2.1 kB | 863 KiB |
| Subscribers: filter | 4 | 2.2 kB | 869 KiB |
| Subscribers: deep page | 3 | 2.9 kB | 868 KiB |
| Subscribers: store, a redirect | 5 | 20 B | 191 KiB |
| Subscribers: bulk delete, a redirect | 202 | 20 B | 1,672 KiB |
| Posts: list | 14 | 11.2 kB | 1,684 KiB |
| Posts: list of 50 | 13 | 14.1 kB | 2,747 KiB |
| Posts: list again | 14 | 3.7 kB | 1,023 KiB |
| Posts: summaries | 3 | 0.2 kB | 150 KiB |
| Posts: search | 16 | 11.2 kB | 1,687 KiB |
| Posts: search an author | 18 | 11.5 kB | 1,708 KiB |
| Posts: search for pho | 13 | 10.1 kB | 1,417 KiB |
| Posts: last page | 13 | 11.5 kB | 1,691 KiB |
| Posts: sort by title | 13 | 11.2 kB | 1,677 KiB |
| Posts: sort by author | 14 | 11.4 kB | 1,622 KiB |
| Posts: filter | 13 | 11.3 kB | 1,635 KiB |
| Posts: bell reload | 3 | 0.2 kB | 143 KiB |
| Posts: edit | 8 | 10.2 kB | 1,068 KiB |
| Posts: export, 10,000 rows streamed | 87 | 230.9 kB | 50,812 KiB |
| Posts: queued export, with the list it returns to | 8,325 | 14.7 kB | 4.9 GiB |
| Comments: list | 9 | 5.9 kB | 969 KiB |
| Dashboard | 8 | 3.9 kB | 448 KiB |

### Initial JavaScript per page

The bundle of `3296bcfe4`. Each row counts the files that one page and its layout import, with the entry's. Pages share most of them, so the rows don't add up. Both backends send the Brotli copy that the build writes beside each file of 1 KiB or more, and a smaller file as it is. The Brotli column counts what they send.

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

- **Partial reloads.** At a million posts, the bell's p99 was 2.1 ms on PostgreSQL and 0.7 ms on SQLite. The whole list's median was 30.1 ms and 44.7 ms.
- **Exact counts.** The count is most of that list. It took 27.4 ms on PostgreSQL and 43.6 ms on SQLite in the requests whose plans the reports keep. A count limit, or a pagination without a total, spares it.
- **Deep offsets.** Page 10,000 of the subscribers took 303 ms on PostgreSQL and 83.7 ms on SQLite, against 4.3 ms and 3.2 ms for the first page. The database reads and drops 499,950 rows before it. Cursor pagination starts where the last page ended.
- **Sorts by another table.** No index holds an order by another table's column, so the sort by author sorts a million posts. It sorts their keys alone, which an index of the posts by publication, author and key covers, then reads the page's posts: 126 ms on PostgreSQL and 123 ms on SQLite. SQLite sorted the titles in a temporary B-tree, at 325 ms.
- **Ranked searches.** The search for an author's name found 143,000 posts, those of the author beside those whose text holds the name, and the search for a word of the text 50,000. Every match is scored and sorted: 440 ms and 271 ms on PostgreSQL.
- **Pages of one record.** Opening a post to edit took 3.5 ms on PostgreSQL, at 10,000 posts and at a million alike.
- **Exports.** The queued export of a million posts took 32.8 s on PostgreSQL and 24.3 s on SQLite, on one worker. It allocated 4.9 GiB in all, the sum of what its jobs asked for, not what the worker held at once.

### Running the benchmark

:::warning
The benchmark empties the database in `DATABASE_URL` with `migrate:fresh --seed`, and refuses one whose name doesn't contain `bench`. Use a disposable database.
:::

Run it from the Go Forge, `go/examples/demo`:

```shell
DATABASE_URL=postgres://127.0.0.1/halogen_bench BENCH_ROWS=10000,1000000 \
    go test -tags bench ./bench -run '^$' -bench . -benchtime 10s -timeout 0
```

An SQLite URL, such as `sqlite:///tmp/halogen_bench.sqlite`, measures that engine. `BENCH_REUSE=1` keeps the database that an earlier run left, `BENCH_OUT` names the JSON report to write, and `BENCH_BASELINE` an earlier report to compare with. The tables go to standard output. `bench.yml` runs both editions' benchmarks on PostgreSQL each Monday and on demand, against the last passing report.

Against a baseline, a run fails when a case's queries or policy calls grow, or its payload by more than 5%. It lists the medians more than 30% and 5 ms slower without failing, since latency follows the machine.

A query listener sees placeholders without their values. On PostgreSQL each plan is the statement's generic plan, and on SQLite `EXPLAIN QUERY PLAN` with each placeholder bound to `NULL`. Each case's folded block shows the plans of its three slowest queries.

Compare runs over the same data, build settings and database state, and measure the network and the browser apart.

## Why it works this way

Inertia's partial reloads and deferred props let the server skip the work that a visit doesn't need. The table's declaration says whether the user needs a total, and whether a search ranks its matches. Those choices change which records the user sees and how they move through them, so Halogen leaves them to the declaration rather than switching on its own past a row count.

Ranking every match of the text keeps the best one first, where a cap on the matches could hide it. Scoring a post found by its author alone would parse text that didn't match, so those posts follow the ranked ones in the list's order.

Filament's default search runs `LIKE` over each searchable column and keeps the table's sort, and a `searchUsing()` callback replaces it. To compare the two, measure the same task over the same permitted records, with what the browser receives.

A related label reads through the declared relationship, while policies and hooks receive whole models. A small page is still slow when each policy check runs a costly query, so measure the checks before you change the pagination.

## See also

- How-to: [Keep large tables fast](../tables/large-tables.md)
- How-to: [Paginate and count](../tables/pagination.md)
- How-to: [Search a table](../tables/search.md)
- How-to: [Diagnose and tune performance](../deployment/performance.md)
