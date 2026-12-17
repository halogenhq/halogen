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

Start with the visit that feels slow, and measure its queries, its response and the browser's work apart. In The Forge, at a million posts, the notification bell's reload runs two queries and the posts list runs 15. The difference is the props that each visit asks the server for.

The [benchmark](#the-benchmark) measures the server at 10,000 and 1,000,000 rows. Pick the case closest to your slow visit, and measure it with the user's scope, filters, sort and visible columns in place.

## Work per visit

Every request to a panel's pages runs its middleware and asks the policy. Halogen computes the costly page props in closures, so a partial reload runs only those of the props it names. The bell's reload asks for the unread count alone, and its gzipped response is 0.2 kB. The whole posts list sends 10.5 kB: the records, the query and each row's abilities. A visit back to the list sends 3.7 kB, since the browser kept the schema and the navigation from the first.

Some props follow the page. The tabs' badge counts arrive after it, all from one query that selects keys and loads no model. The [summaries](../tables/summaries.md) of every matching record come in a request of their own, so the rows wait for neither. A widget's data arrives right after the page, a chart's once it scrolls into view, and an `eager()` widget's with the page. A `lazy()` column computes its values for the rows of the page once the table shows.

A [lazy list](../tables/large-tables.md#show-the-list-before-its-records) draws its page first, then fetches its records in a partial reload. Measure that reload for the list's queries. In The Forge's subscribers list, it reads a page of 50 records in four queries and sends 2.1 kB.

The browser keeps the schema and the navigation across visits. A relationship filter's options depend on the user, so they travel in a prop of their own beside them.

A list loads whole models, since policies, hooks and computed columns take the record. What reaches the browser is a separate [projection](schema-and-renderers.md#schema-and-request-values) of the shown columns. Move a large document or a binary value that no list needs onto a related model.

A [relationship column](../tables/relationship-columns.md) of a belongs-to relation, over a column whose type has an order, reads that column alone for the page's rows, in one query. Another relation, or another column type, loads the page's related records in one query. A count, a presence check, a sum or an average of a relation also takes one query for the page.

Look for a closure of yours that queries once per row. A bulk action grows with its selection, since each record has its own policy check, write and events. Deleting 50 subscribers ran 203 queries on PostgreSQL.

## Counts and pagination

Choose the pagination by what the user needs to know before moving on.

| The user needs | The table's choice |
|---|---|
| Numbered pages and an exact total | The default pagination |
| Previous and next, without a total | `simple_paginate` |
| No deep offsets | `cursor_paginate` |
| Exact counts up to a limit, on the list and its tabs | `count_limit` |

This `CustomerResource` searches and sorts its customers by name, and counts 10,000 of them at most.

::include[../../../rust/examples/shop/docs/concepts/src/performance.rs#concepts/performance/1]{meta='title="src/admin/resources/customers.rs"'}

Up to 10,000 matches, the count is exact. Past that, the count reads 10,001 keys and stops, the pager shows **10000+** with previous and next pages, and no last page. The count still has to find those keys, which takes long when few rows pass the filters.

At a million rows, The Forge's capped subscriber count took 3.5 ms on PostgreSQL and 1.5 ms on SQLite. The exact posts count reads every post of the publication, and took 30.6 ms and 18.7 ms. A turn to another page carries the total in its URL, so the list doesn't count again.

When a numbered page lies in the second half of a list sorted by columns, Halogen reads it from the end, in the reverse order. On PostgreSQL the posts list's last page uses a backward index scan rather than walking the 99,999 pages before it.

A table offers pages of 10, 25, 50 and 100 records. `max_selectable_records`, 1,000 unless set, bounds both the largest page and a bulk action's selection. A larger page is more records that the server loads and asks the policy about.

## Search modes and their plans

A contains search can scan the table. A [trigram search](../tables/search.md#trigram) uses a `gin_trgm_ops` index of each searchable column on PostgreSQL, and contains matching on the other engines. An [engine search](../tables/search.md#engine) takes at most 1,000 keys from the search engine and applies the resource's scope to them.

Halogen cuts a search to 1,000 characters, and searches one of more than 50 words as a whole. Neither limit bounds the rows that the database examines, so check the plan with the user's sort and filters in place.

The subscribers' count joins their three trigram indexes with a `BitmapOr`, and a `BitmapAnd` narrows the matches to the publication and the default filter. The page needs its first 50 matches alone. In the request whose plans the report keeps, the page's query took 8.9 ms and the count 54.0 ms. MySQL and MariaDB walk the primary key until they hold the page, and read 1,748 rows for it.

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

An [export](../resources/exports.md) streams up to `ExportAction::max_rows`, 50,000 rows unless set. It reads the keys of its records in one query, in the list's order, then the records 500 at a time, and writes the file as it reads them, never holding the whole file in memory. Streaming 10,000 posts took 86 queries and 216 ms on PostgreSQL.

A larger export, a format that can't stream, such as XLSX, and an action marked `queued` run as a queue batch. A planning job freezes the matching keys in ranges of 10,000. Each range's job writes its part a page at a time, and the batch's callback streams the parts into the file. A database notification links the user to it. At a million posts, the queued case ran 8,223 queries and peaked at 9,106 KiB of heap on PostgreSQL, running the plan, the 100 range jobs and the callback one after another, as one worker would. The benchmark fails the case above 16 MiB of heap.

## Browser loading and budgets

The renderer splits pages and optional controls into chunks that load with dynamic imports, so editors, charts and modals load when they're used. Every file's URL names its content, so the browser keeps unchanged files across visits and deploys.

The renderer's [size budget](https://github.com/halogenhq/halogen/blob/main/packages/react/.size-limit.js) bounds the entry, the login page, the dashboard, a list, the Create, Edit and View pages and the server-rendering bundle. Each page's budget counts the entry's and the page's chunks with every chunk that they import statically, in Brotli. The [per-page figures](#initial-javascript-per-page) show one build.

The Forge's [trace budgets](https://github.com/halogenhq/halogen/blob/main/conformance/browser/trace-budgets.ts) bound the round trips, requests and bytes that a browser needs to show and use its dashboard, posts list and post form, on a first visit and a repeat visit with a warm cache. The trace opens the same pages [rendered on the server](../deployment/server-rendering.md#decide-whether-you-need-it) too, whose content paints with the document. Measure your own components apart.

## The benchmark

The Forge's [panel benchmark](https://github.com/halogenhq/halogen/tree/main/rust/examples/demo/benches/panel) sends each request through the release build's routing, middleware, policies, Halogen and database, without a socket. It grows the subscribers, posts and comments to each requested number of rows, and measures the visits and writes that the magazine's staff make most.

Each case reports its median and 99th-percentile latency, CPU time, queries, policy calls, payload, peak heap and allocations, with the plans of its queries. It takes at least 5 samples and at most 30, and stops past the fifth once it has sampled for ten seconds. On MySQL and MariaDB it also reports the rows that its queries read.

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

Hosted runners share their hardware, and each engine ran on a runner of its own. Compare sizes and cases within one engine before you compare engines. InnoDB's buffer pool was set to 8 GB, half of the runner's memory, against its default of 128 MB.

### Latency at 1,000,000 rows

Each cell gives the p50, then the p99.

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

The same cases, p50 then p99, at 10,000 rows of each table.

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

On PostgreSQL at a million rows, but the streamed export's at 10,000. The peak heap is the most that the median request held above what was live before it.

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

- **Partial reloads.** At a million posts, the bell's p99 stayed under 2 ms on every engine. The whole list's median was 32.4 ms on PostgreSQL and 244 ms on MariaDB, which scans the whole table for the count once its connection runs the count's prepared statement again ([MySQL and MariaDB](../reference/databases.md#mysql-and-mariadb)).
- **Exact counts.** The count is most of that list. On PostgreSQL it took 30.6 ms in the request whose plans the report keeps, and the page's posts 2.0 ms. A count limit, or a pagination without a total, spares it.
- **Deep offsets.** Page 10,000 of the subscribers took 302 ms on PostgreSQL and 2.44 s on MySQL, against 5.1 ms and 40.9 ms for the first page. The database reads and drops 499,950 rows before it. Cursor pagination starts where the last page ended.
- **Sorts by another table.** No index holds an order by another table's column, so the sort by author sorts a million posts. It sorts their keys alone, which an index of the posts by publication, author and key covers, then reads the page's posts: 149 ms on PostgreSQL, 254 ms on MySQL, 1.51 s on MariaDB and 63.3 ms on SQLite. MariaDB runs the keys' prepared statement again without that index, and reads each post's row. SQLite sorted the titles in a temporary B-tree, at 215 ms.
- **Contains searches.** The trigram indexes kept the subscriber search at 45.7 ms on PostgreSQL. MySQL and MariaDB have no such index, and took 822 ms and 658 ms.
- **Ranked searches.** The search for an author's name found 143,000 posts, and the search for a word of the text 50,000. Every match is scored and sorted: 655 ms and 329 ms on PostgreSQL.
- **Pages of one record.** Opening a post to edit took 4.4 ms on PostgreSQL at a million posts, and 4.3 ms at 10,000.

### Running the benchmark

:::warning
The benchmark empties the database in `DATABASE_URL` with `migrate:fresh --seed`, and refuses one whose name doesn't contain `bench`. Use a disposable database.
:::

Run it from the Cargo workspace:

```shell
DATABASE_URL=postgres://127.0.0.1/halogen_bench BENCH_ROWS=10000,1000000 \
    cargo bench -p halogen-demo --bench panel
```

Build it with `--no-default-features --features mysql` for MySQL or MariaDB, and with `--no-default-features --features sqlite` for SQLite. On MySQL and MariaDB the database user needs the right to run `SET GLOBAL`. The [benchmark's variables](https://github.com/halogenhq/halogen/blob/main/rust/examples/demo/benches/panel/main.rs) set the samples, the cases to run, the reuse of an earlier seed, the report's path and the baseline. The report goes to `target/bench/<engine>.json`, and the tables to standard output. `bench.yml` runs both editions' benchmarks on PostgreSQL each Monday and on demand, against the last passing report.

Against a baseline, a run fails when a case's queries or policy calls grow, its payload by more than 5%, or its peak heap by more than 25% and 256 KiB. It lists the medians more than 30% and 5 ms slower without failing, since latency follows the machine.

A query listener sees placeholders without their values. On PostgreSQL each plan is the statement's generic plan, and on SQLite `EXPLAIN QUERY PLAN` with each placeholder bound to `NULL`. On MySQL and MariaDB, the benchmark turns on the server's slow query log, sends a request of the case to prepare its statements, and reads the next request's statements from the log with their values. That request runs each statement again, as every sample does, and its times are the report's. The benchmark then runs each statement as a query under `EXPLAIN ANALYZE` on MySQL and `ANALYZE FORMAT=JSON` on MariaDB, which plan it as a first run. These runs share 20 minutes, past which a plan is the server's estimate. Each case's folded block shows the plans of its three slowest queries.

A plan without a node that the case counts on fails the run: the full-text index of the posts' searches, an author search without a `BitmapOr`, SQLite's scan of `posts_fts`, the index that serves the posts list's whole order, its filter's and its last page's without a sort, and the index of the posts by author that covers the sort by author's keys. From 100,000 subscribers up, their search's count must use the trigram indexes.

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
