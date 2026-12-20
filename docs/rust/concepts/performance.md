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

Start with the visit that feels slow, and measure its queries, its response and the browser's work apart. In The Forge, at a million posts, the notification bell's reload runs four queries and the posts list runs 18. Three of the bell's open each of The Forge's requests: its title by the address, and the roles of the user, which the Permissions plugin reads once a request. The difference is the props that each visit asks the server for.

The [benchmark](#the-benchmark) measures the server at 10,000 and 1,000,000 rows. Pick the case closest to your slow visit, and measure it with the user's scope, filters, sort and visible columns in place.

## Work per visit

Every request to a panel's pages runs its middleware and asks the policy. Halogen computes the costly page props in closures, so a partial reload runs only those of the props it names. The bell's reload asks for the unread count alone, and its gzipped response is 0.2 kB. The whole posts list sends 11.6 kB: the records, the query and each row's abilities. A visit back to the list sends 4.0 kB, since the browser kept the schema and the navigation from the first.

Some props follow the page. The tabs' badge counts arrive after it, all from one query that selects keys and loads no model. The [summaries](../tables/summaries.md) of every matching record come in a request of their own, so the rows wait for neither. A widget's data arrives right after the page, a chart's once it scrolls into view, and an `eager()` widget's with the page. A `lazy()` column computes its values for the rows of the page once the table shows.

A [lazy list](../tables/large-tables.md#show-the-list-before-its-records) draws its page first, then fetches its records in a partial reload. Measure that reload for the list's queries. In The Forge's subscribers list, it reads a page of 50 records and their count in two queries, beside the five that open a moderator's request, and sends 2.1 kB.

The browser keeps the schema and the navigation across visits. The server still answers the navigation's checks on each visit, so that a role that changed shows at once, and sends the navigation again only when what it holds differs. The navigation lists the user's pinned [screens](../integrations/screens.md) too, one query of their table. A relationship filter's options depend on the user, so they travel in a prop of their own beside them.

A list loads whole models, since policies, hooks and computed columns take the record. What reaches the browser is a separate [projection](schema-and-renderers.md#schema-and-request-values) of the shown columns. A page of ten of The Forge's posts reads 11.2 kB of rows from PostgreSQL, of which the columns that the list shows hold 2.0 kB. Move a large document or a binary value that no list needs onto a related model.

A [relationship column](../tables/relationship-columns.md) of a belongs-to relation, over a column whose type has an order, reads that column alone for the page's rows, in one query. Another relation, or another column type, loads the page's related records in one query. A count, a presence check, a sum or an average of a relation also takes one query for the page.

Each row asks its policy, and the `authorize` of each of its actions, once. The posts list of 10 asked 136 checks, and the list of 50 asked 458. Look for a closure of yours that queries once per row. A bulk action grows with its selection, since each record has its own policy check, write and events. Deleting 50 subscribers ran 206 queries on PostgreSQL.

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

At a million rows, The Forge's capped subscriber count took 2.4 ms on PostgreSQL and 3.0 ms on SQLite. The exact posts count reads every post of the publication, and took 23.2 ms and 31.8 ms. A turn to another page carries the total in its URL, so the list doesn't count again.

When a numbered page lies in the second half of a list sorted by columns, Halogen reads it from the end, in the reverse order. On PostgreSQL the posts list's last page uses a backward index scan rather than walking the 99,999 pages before it.

A table offers pages of 10, 25, 50 and 100 records. `max_selectable_records`, 1,000 unless set, bounds both the largest page and a bulk action's selection. A larger page is more records that the server loads and asks the policy about.

## Search modes and their plans

A contains search can scan the table. A [trigram search](../tables/search.md#trigram) uses a `gin_trgm_ops` index of each searchable column on PostgreSQL, and contains matching on the other engines. An [engine search](../tables/search.md#engine) takes at most 1,000 keys from the search engine and applies the resource's scope to them.

Halogen cuts a search to 1,000 characters, and searches one of more than 50 words as a whole. Neither limit bounds the rows that the database examines, so check the plan with the user's sort and filters in place.

The subscribers' count joins their three trigram indexes with a `BitmapOr`, and a `BitmapAnd` narrows the matches to the publication and the default filter. The page needs its first 50 matches alone. In the request whose plans the report keeps, the page's query took 7.1 ms and the count 77.8 ms. MySQL and MariaDB walk the primary key until they hold the page, and read 1,748 rows for it.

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

On PostgreSQL, a query of its own reads the keys that each set finds first, and the list, its count and its export match what it found. When every key comes from one set, they match that set's condition, as a search of one condition does. When the full-text index finds posts beside at most 1,000 others, they match the index's condition or those posts' keys, `posts.id = any(?)`, which PostgreSQL reads from the full-text index and the primary key in one bitmap that the few keys hardly grow. Otherwise they match every key as one bound array. Joined to the list as a subquery, the union could run again for each post when the table's statistics count no row, so none of the list's statements holds it.

A bound array costs a broad search. A prepared statement settles on a plan for any values, which counts ten keys in an array, so PostgreSQL finds each key by the primary key for the page and joins each to the scores. At a million posts, the search for an author's name, whose words the index finds in a few posts beside the author's 143,000, took 570 ms, against 299 ms for a word of the text that the index alone finds.

Ranking parses the text of each match on PostgreSQL. A [stored search vector](../tables/search.md#fulltext) keeps the parsed words in a column that your migration adds, as The Forge's posts have.

On SQLite, an FTS5 subquery gives each match's `rank` once, and the search joins it by key. MySQL and MariaDB score with `MATCH … AGAINST` on the full-text index. They explain a statement only with its values in place, so copy it from the slow query log to read its plan.

A search through a relation other than a belongs-to, such as the posts' search of the subjects of the newsletter issues that led with them, first looks for one matching related record, and leaves the relation out when there is none. At a million posts, the search for a dish that one post names took 6.4 ms on SQLite and 6.9 ms on PostgreSQL. A relation that a record matches is a correlated `exists`, since a relation names no column of the related table that holds the post's key. PostgreSQL, MySQL and MariaDB plan it as a semi-join of the related table, and SQLite checks it for each post of the publication, in a plan that scans the posts.

## Exports

An [export](../resources/exports.md) streams up to `ExportAction::max_rows`, 50,000 rows unless set. It reads the keys of its records in one query, in the list's order, then the records 500 at a time, and writes the file as it reads them, never holding the whole file in memory. Streaming 10,000 posts took 90 queries and 138 ms on PostgreSQL.

A larger export, a format that can't stream, such as XLSX, and an action marked `queued` run as a queue batch. A planning job freezes the matching keys in ranges of 10,000. Each range's job writes its part a page at a time, and the batch's callback streams the parts into the file. A database notification links the user to it. At a million posts, the queued case ran 8,430 queries and peaked at 6,087 KiB of heap on PostgreSQL, running the plan, the 100 range jobs and the callback one after another, as one worker would. The benchmark fails the case above 16 MiB of heap.

## Browser loading and budgets

The renderer splits pages and optional controls into chunks that load with dynamic imports, so editors, charts and modals load when they're used. Every file's URL names its content, so the browser keeps unchanged files across visits and deploys.

The renderer's [size budget](https://github.com/halogenhq/halogen/blob/main/packages/react/.size-limit.js) bounds the entry, the login page, the dashboard, a list, the Create, Edit and View pages, the assistant, a chart and the server-rendering bundle. Each page's budget counts the entry's and the page's chunks with every chunk that they import statically, in Brotli. The [per-page figures](#initial-javascript-per-page) show one build.

The Forge's [trace budgets](https://github.com/halogenhq/halogen/blob/main/conformance/browser/trace-budgets.ts) bound the round trips, requests and bytes that a browser needs to show and use its dashboard, posts list and post form, on a first visit and a repeat visit with a warm cache. The trace opens the same pages [rendered on the server](../deployment/server-rendering.md#decide-whether-you-need-it) too, whose content paints with the document. Measure your own components apart.

| Page | First visit | Repeat visit |
|---|---|---|
| Dashboard | 3 round trips until usable, 84 requests, 835 kB | 1 round trip, 15 requests, 20 kB |
| Posts list | 3 round trips until usable, 67 requests, 845 kB | 1 round trip, 12 requests, 24 kB |
| Post edit | 4 round trips until usable, 79 requests, 970 kB | 1 round trip, 12 requests, 45 kB |

Each count is the most that the page may take, with the requests' headers in its bytes. A first visit also fetches the code of the pages that its navigation leads to, after its own.

## The benchmark

The Forge's [panel benchmark](https://github.com/halogenhq/halogen/tree/main/rust/examples/demo/benches/panel) sends each request through the release build's routing, middleware, policies, Halogen and database, without a socket. It grows the subscribers, posts and comments to each requested number of rows, and measures the visits and writes that the magazine's staff make most.

Each case reports its median and 99th-percentile latency, CPU time, queries, policy calls, payload, peak heap and allocations, with the plans of its queries. It takes at least 5 samples and at most 30, and stops past the fifth once it has sampled for ten seconds. On MySQL and MariaDB it also reports the rows that its queries read.

### Machine and engines

| Setting | CI run |
|---|---|
| Report | [50555695750](https://github.com/halogenhq/halogen/actions/runs/50555695750) |
| Commit | `ddfa805a6` |
| The posts' searches | Run [50566769395](https://github.com/halogenhq/halogen/actions/runs/50566769395) at `4006dc536`, on the same runners and engines |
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
| Subscribers: list | 4.9 ms / 5.4 ms | 39.4 ms / 43.4 ms | 28.8 ms / 30.1 ms | 6.2 ms / 6.6 ms |
| Subscribers: search | 68.0 ms / 75.2 ms | 793 ms / 828 ms | 578 ms / 596 ms | 85.8 ms / 94.5 ms |
| Subscribers: sort by name | 5.0 ms / 5.3 ms | 37.9 ms / 40.2 ms | 31.0 ms / 32.9 ms | 6.4 ms / 7.0 ms |
| Subscribers: filter | 11.7 ms / 15.0 ms | 21.2 ms / 23.7 ms | 19.7 ms / 20.3 ms | 10.6 ms / 11.5 ms |
| Subscribers: deep page | 254 ms / 279 ms | 2.10 s / 2.23 s | 225 ms / 237 ms | 93.9 ms / 100 ms |
| Subscribers: store | 2.4 ms / 2.8 ms | 3.9 ms / 5.9 ms | 2.4 ms / 3.5 ms | 1.9 ms / 2.3 ms |
| Subscribers: bulk delete | 55.8 ms / 110 ms | 86.4 ms / 104 ms | 33.0 ms / 61.0 ms | 32.4 ms / 36.4 ms |
| Posts: list | 28.1 ms / 30.6 ms | 68.5 ms / 73.5 ms | 183 ms / 190 ms | 36.3 ms / 40.5 ms |
| Posts: list of 50 | 31.0 ms / 38.1 ms | 70.6 ms / 73.5 ms | 184 ms / 197 ms | 38.6 ms / 44.9 ms |
| Posts: list again | 26.7 ms / 28.4 ms | 67.0 ms / 68.8 ms | 181 ms / 186 ms | 34.6 ms / 44.7 ms |
| Posts: summaries | 119 ms / 149 ms | 935 ms / 942 ms | 194 ms / 201 ms | 261 ms / 267 ms |
| Posts: search | 299 ms / 385 ms | 676 ms / 715 ms | 444 ms / 456 ms | 134 ms / 138 ms |
| Posts: search an author | 570 ms / 1.13 s | 700 ms / 719 ms | 707 ms / 720 ms | 221 ms / 232 ms |
| Posts: search for pho | 6.9 ms / 8.2 ms | 11.6 ms / 14.2 ms | 7.0 ms / 8.1 ms | 6.4 ms / 7.2 ms |
| Posts: last page | 28.1 ms / 29.5 ms | 68.6 ms / 71.0 ms | 183 ms / 187 ms | 36.0 ms / 38.4 ms |
| Posts: sort by title | 27.6 ms / 33.8 ms | 68.3 ms / 71.6 ms | 181 ms / 187 ms | 327 ms / 334 ms |
| Posts: sort by author | 106 ms / 111 ms | 248 ms / 268 ms | 1.66 s / 1.67 s | 120 ms / 132 ms |
| Posts: filter | 49.0 ms / 54.1 ms | 56.7 ms / 59.1 ms | 211 ms / 216 ms | 31.4 ms / 37.4 ms |
| Posts: bell reload | 0.9 ms / 1.1 ms | 1.1 ms / 1.9 ms | 1.1 ms / 2.0 ms | 0.9 ms / 1.1 ms |
| Posts: edit | 5.1 ms / 5.9 ms | 4.5 ms / 5.7 ms | 4.7 ms / 6.0 ms | 4.5 ms / 5.2 ms |
| Posts: queued export | 24.2 s / 24.6 s | 22.7 s / 23.0 s | 23.7 s / 25.5 s | 23.0 s / 23.4 s |
| Comments: list | 4.4 ms / 7.0 ms | 4.7 ms / 7.7 ms | 4.7 ms / 6.2 ms | 3.7 ms / 4.4 ms |
| Dashboard | 132 ms / 148 ms | 805 ms / 812 ms | 409 ms / 422 ms | 707 ms / 726 ms |

### Latency at 10,000 rows

The same cases, p50 then p99, at 10,000 rows of each table.

| Case | PostgreSQL | MySQL | MariaDB | SQLite |
|---|--:|--:|--:|--:|
| Subscribers: list | 3.7 ms / 4.7 ms | 16.6 ms / 18.5 ms | 11.5 ms / 12.4 ms | 4.3 ms / 6.2 ms |
| Subscribers: search | 4.5 ms / 5.5 ms | 15.0 ms / 15.9 ms | 9.7 ms / 10.6 ms | 5.0 ms / 5.4 ms |
| Subscribers: sort by name | 3.9 ms / 4.4 ms | 16.8 ms / 22.6 ms | 11.5 ms / 12.1 ms | 4.5 ms / 5.5 ms |
| Subscribers: filter | 3.2 ms / 3.4 ms | 6.4 ms / 7.4 ms | 5.7 ms / 7.2 ms | 3.4 ms / 3.9 ms |
| Subscribers: deep page | 4.5 ms / 5.6 ms | 14.7 ms / 16.1 ms | 5.9 ms / 6.3 ms | 3.6 ms / 4.0 ms |
| Subscribers: store | 2.3 ms / 3.3 ms | 3.2 ms / 4.1 ms | 2.5 ms / 3.5 ms | 1.8 ms / 9.8 ms |
| Subscribers: bulk delete | 54.4 ms / 58.8 ms | 87.1 ms / 107 ms | 35.4 ms / 63.5 ms | 28.9 ms / 34.3 ms |
| Posts: list | 7.4 ms / 11.0 ms | 6.7 ms / 8.8 ms | 7.6 ms / 10.6 ms | 5.6 ms / 6.2 ms |
| Posts: list of 50 | 9.3 ms / 11.6 ms | 8.7 ms / 11.3 ms | 9.5 ms / 11.2 ms | 7.9 ms / 9.1 ms |
| Posts: list again | 4.9 ms / 6.8 ms | 5.8 ms / 8.4 ms | 6.3 ms / 7.7 ms | 4.2 ms / 5.9 ms |
| Posts: summaries | 5.1 ms / 7.0 ms | 9.9 ms / 10.8 ms | 3.6 ms / 4.7 ms | 3.7 ms / 4.4 ms |
| Posts: search | 10.0 ms / 13.8 ms | 16.9 ms / 21.8 ms | 10.8 ms / 18.9 ms | 8.7 ms / 11.2 ms |
| Posts: search an author | 15.2 ms / 17.8 ms | 20.0 ms / 24.0 ms | 12.8 ms / 16.5 ms | 12.1 ms / 12.7 ms |
| Posts: search for pho | 6.6 ms / 7.5 ms | 9.5 ms / 11.5 ms | 6.4 ms / 8.3 ms | 6.8 ms / 8.1 ms |
| Posts: last page | 5.7 ms / 7.5 ms | 6.8 ms / 8.6 ms | 7.8 ms / 9.7 ms | 5.6 ms / 6.6 ms |
| Posts: sort by title | 5.3 ms / 6.1 ms | 6.3 ms / 8.7 ms | 7.1 ms / 8.6 ms | 9.2 ms / 10.5 ms |
| Posts: sort by author | 7.1 ms / 8.3 ms | 9.0 ms / 10.8 ms | 20.4 ms / 21.6 ms | 6.7 ms / 7.5 ms |
| Posts: filter | 5.9 ms / 8.1 ms | 6.4 ms / 8.1 ms | 7.6 ms / 8.7 ms | 5.1 ms / 5.8 ms |
| Posts: bell reload | 0.8 ms / 1.3 ms | 1.4 ms / 2.4 ms | 1.0 ms / 2.1 ms | 0.7 ms / 0.8 ms |
| Posts: edit | 3.9 ms / 5.0 ms | 4.6 ms / 5.9 ms | 4.7 ms / 5.8 ms | 3.9 ms / 4.6 ms |
| Posts: export | 138 ms / 165 ms | 183 ms / 192 ms | 174 ms / 184 ms | 188 ms / 230 ms |
| Comments: list | 4.5 ms / 7.1 ms | 4.6 ms / 6.1 ms | 5.7 ms / 7.5 ms | 4.2 ms / 4.5 ms |
| Dashboard | 4.0 ms / 5.8 ms | 7.2 ms / 8.8 ms | 7.2 ms / 8.4 ms | 7.9 ms / 9.1 ms |

### Work per request

On PostgreSQL at a million rows, but the streamed export's at 10,000. A policy call is a check that the panel's grant hook answers ahead of the policy: once a request for an ability that takes no record, and once a row for one that does. The peak heap is the most that the median request held above what was live before it.

| Case | Queries | Policy calls | gzip | Peak heap |
|---|--:|--:|--:|--:|
| Subscribers: list | 7 | 255 | 2.1 kB | 679 KiB |
| Subscribers: search | 7 | 255 | 2.6 kB | 682 KiB |
| Subscribers: sort by name | 7 | 255 | 2.7 kB | 685 KiB |
| Subscribers: filter | 7 | 255 | 2.2 kB | 683 KiB |
| Subscribers: deep page | 6 | 255 | 2.8 kB | 686 KiB |
| Subscribers: store, a redirect | 9 | 7 | 20 B | 420 KiB |
| Subscribers: bulk delete, a redirect | 206 | 103 | 20 B | 478 KiB |
| Posts: list | 18 | 136 | 11.6 kB | 881 KiB |
| Posts: list of 50 | 17 | 458 | 14.0 kB | 1,460 KiB |
| Posts: list again | 18 | 136 | 4.0 kB | 603 KiB |
| Posts: summaries | 4 | 7 | 0.2 kB | 447 KiB |
| Posts: search | 20 | 129 | 11.6 kB | 892 KiB |
| Posts: search an author | 23 | 135 | 11.8 kB | 4,491 KiB |
| Posts: search for pho | 18 | 61 | 10.7 kB | 892 KiB |
| Posts: last page | 17 | 134 | 11.8 kB | 885 KiB |
| Posts: sort by title | 17 | 128 | 11.5 kB | 884 KiB |
| Posts: sort by author | 18 | 129 | 11.8 kB | 884 KiB |
| Posts: filter | 17 | 127 | 11.6 kB | 901 KiB |
| Posts: bell reload | 4 | 4 | 0.2 kB | 264 KiB |
| Posts: edit | 10 | 55 | 10.7 kB | 719 KiB |
| Posts: export, 10,000 rows streamed | 90 | 19 | 95.5 kB | 4,284 KiB |
| Posts: queued export, with the list it returns to | 8,430 | 753 | 15.2 kB | 6,087 KiB |
| Comments: list | 13 | 87 | 6.5 kB | 559 KiB |
| Dashboard | 10 | 45 | 4.8 kB | 351 KiB |

### Initial JavaScript per page

The bundle of `ddfa805a6`. Each row counts the files that one page and its layout import, with the entry's. Pages share most of them, so the rows don't add up. Both backends send the Brotli copy that the build writes beside each file of 1 KiB or more, and a smaller file as it is. The Brotli column counts what they send.

| Page | Files | Size | Brotli |
|---|--:|--:|--:|
| `Resources/Index` | 12 | 1,087.7 kB | 307.1 kB |
| `Resources/Create` | 11 | 1,019.8 kB | 288.9 kB |
| `Resources/Edit` | 11 | 1,021.0 kB | 288.8 kB |
| `Resources/View` | 11 | 1,028.6 kB | 290.1 kB |
| `Dashboard` | 9 | 887.9 kB | 249.1 kB |
| `Pages/Show` | 11 | 1,024.5 kB | 290.0 kB |
| `Auth/Login` | 7 | 758.9 kB | 216.1 kB |

### What the numbers show

- **Partial reloads.** At a million posts, the bell's p99 stayed at 2 ms or under on every engine. The whole list's median was 28.1 ms on PostgreSQL and 183 ms on MariaDB, which scans the whole table for the count once its connection runs the count's prepared statement again ([MySQL and MariaDB](../reference/databases.md#mysql-and-mariadb)).
- **Exact counts.** The count is most of that list. On PostgreSQL it took 23.2 ms in the request whose plans the report keeps, and the page's posts 1.7 ms. A count limit, or a pagination without a total, spares it.
- **Deep offsets.** Page 10,000 of the subscribers took 254 ms on PostgreSQL and 2.10 s on MySQL, against 4.9 ms and 39.4 ms for the first page. The database reads and drops 499,950 rows before it. Cursor pagination starts where the last page ended.
- **Sorts by another table.** No index holds an order by another table's column, so the sort by author sorts a million posts. It sorts their keys alone, which an index of the posts by publication, author and key covers, then reads the page's posts: 106 ms on PostgreSQL, 248 ms on MySQL, 1.66 s on MariaDB and 120 ms on SQLite. MariaDB read 3,000,010 rows for the keys, where MySQL read 2,000,010. SQLite sorted the titles in a temporary B-tree, at 327 ms.
- **Contains searches.** The trigram indexes kept the subscriber search at 68.0 ms on PostgreSQL. MySQL and MariaDB have no such index, and took 793 ms and 578 ms.
- **Ranked searches.** The search for a word of the text found 50,000 posts, and the search for an author's name 143,000. Every match is scored and sorted. The word's search reads its posts from the full-text index, in 299 ms on PostgreSQL and 134 ms on SQLite. On PostgreSQL the author's search matches its 143,000 keys as one array, which the page finds one by one, in 570 ms.
- **Searches through a relation.** No newsletter issue holds the benchmark's words, so each search reads the issues once and leaves them out. The search for a dish that one post names took 6.4 ms on SQLite, where a search through the issues that a word matches scans the posts.
- **Pages of one record.** Opening a post to edit took 5.1 ms on PostgreSQL at a million posts, and 3.9 ms at 10,000.

### Running the benchmark

:::warning
The benchmark empties the database in `DATABASE_URL` with `migrate:fresh --seed`, and refuses one whose name doesn't contain `bench`. Use a disposable database.
:::

Run it from the Cargo workspace:

```shell
DATABASE_URL=postgres://127.0.0.1/halogen_bench BENCH_ROWS=10000,1000000 \
    cargo bench -p halogen-demo --bench panel
```

Build it with `--no-default-features --features mysql` for MySQL or MariaDB, and with `--no-default-features --features sqlite` for SQLite. On MySQL and MariaDB the database user needs the right to run `SET GLOBAL`. The [benchmark's variables](https://github.com/halogenhq/halogen/blob/main/rust/examples/demo/benches/panel/main.rs) set the samples, the cases to run, the reuse of an earlier seed, the report's path and the baseline. The report goes to `target/bench/<engine>.json`, and the tables to standard output. `bench.yml` runs the Rust and Go benchmarks on PostgreSQL each Monday and on demand, against the last passing report.

Against a baseline, a run fails when a case's queries or policy calls grow, its payload by more than 5%, or its peak heap by more than 25% and 256 KiB. It lists the medians more than 30% and 5 ms slower without failing, since latency follows the machine. A run on demand without the comparison makes the next baseline, after a change whose cost is intended.

A query listener sees placeholders without their values. On PostgreSQL each plan is the statement's generic plan, and on SQLite `EXPLAIN QUERY PLAN` with each placeholder bound to `NULL`. On MySQL and MariaDB, the benchmark turns on the server's slow query log, sends a request of the case to prepare its statements, and reads the next request's statements from the log with their values. That request runs each statement again, as every sample does, and its times are the report's. The benchmark then runs each statement as a query under `EXPLAIN ANALYZE` on MySQL and `ANALYZE FORMAT=JSON` on MariaDB, which plan it as a first run. These runs share 20 minutes, past which a plan is the server's estimate. Each case's folded block shows the plans of its three slowest queries.

A plan without a node that the case counts on fails the run: the full-text index of the posts' searches, an author search without a `BitmapOr`, SQLite's scan of `posts_fts` without a scan of the posts, the index that serves the posts list's whole order, its filter's and its last page's without a sort, and the index of the posts by author that covers the sort by author's keys. From 100,000 subscribers up, their search's count must use the trigram indexes.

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
