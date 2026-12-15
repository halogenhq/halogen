# Halogen: where the server and the build are slow, and the design that fixes it

Read at `fe96eb6b8`, nothing in the repository changed. No build, test or server was run. Every number is one of:

- **[bench]** recorded in `docs/rust/concepts/performance.md` or a phase spec (M4 Pro, 1M rows, p50, unless said otherwise).
- **[CI]** measured on GitHub's four-core runner on 2026-12-16 (Go build times and the symbol table of `go/examples/shop/admin`).
- **[count]** counted from source with an AST or text script for this report.
- **[plan]** an in-memory SQLite 3.54.0 `EXPLAIN QUERY PLAN` over 2,000 rows, run for this report.
- **[hypothesis]** not measured. Each names the measurement that decides it.

Paths are relative to the repository. `GO` is Go 1.27.3's `src/cmd`, `LGO` is `go.laravel.com@v0.3.0`, `LR` is the `laravel-rust-*-0.3.0` crates. Sizes are S (a few files), M (one area), L (many areas, several pull requests).

## Ranking

| # | Root cause | Edition | Evidence | Size |
|---|---|---|---|---|
| B1 | The Go engine is written as methods of generic types, so every importing package compiles it again | Go build | measured | L |
| R1 | A search ORs a full-text match with other columns and relations, which no engine serves from the full-text index alone | both | measured, 12.3 s | M |
| R2 | Nulls-last is an expression sort key on every engine, so the default order of a nullable column is never read from an index | both | measured on MariaDB, plan on SQLite | M |
| R3 | Exact counts by default; Go also recounts each page and lacks the far-page read | both, worse in Go | source and bench | S in Go, decision for the default |
| B2 | `#[halogen::resource]` emits its engine into the host crate, up to about 6,600 lines per resource | Rust build | counted; runner died at 209 expansions | L |
| R4 | One session's requests run one at a time, so deferred widgets and polls queue | both | source, no measurement | M, needs upstream |
| R5 | The schema's cache key is a hash of the schema, so it is built and serialized on every visit to be thrown away | both | source | M |
| R6 | A row is the whole model as JSON, then cut down, and done again for versions, groups and keys | both | source | M |
| R7 | One aggregate query per group, and unbounded summaries | both | bench, 3.6 s for one summary | M |
| R8 | A bulk run takes about four queries and a transaction per record | both | bench, 203 queries for 50 | M, behaviour decision |
| R9 | Every list reads every column | both | source | M in Go, upstream in Rust |
| R10 | A sort by a related column can't use an index; Go runs two subqueries per matching row | both, worse in Go | source | S in Go |
| R11 | Global search has `LIMIT` with no `ORDER BY`, and hydrates whole models | both budgeted, Go source read | source | S |
| R12 | Shared props are rebuilt for each request; Go authorizes panel access twice | both | source | S |
| ? | MySQL 8.4 takes 166 s for the posts filter and 93.6 s for the dashboard | Rust bench | measured, not explained | measure first |

B1 and R1 to R3 have numbers behind them and come first. R5, R6, R9 and R12 are CPU work that the source shows plainly, but nobody has profiled it. At 10,000 rows a posts list takes 8.2 ms with 15 queries [bench], so their gain is bounded by a few milliseconds a request. They are worth doing as one redesign of the read path (section 2.5), not as urgent fixes.

---

# Part 1: requests

## 1.1 What each request does today

Both editions run the same stack: session lock, session, authentication, Inertia, shared props, then the page. "Constant" below means constant per process or per user, and repeated anyway.

| Request | Queries [bench, Rust] | Per-row work | Repeated although constant |
|---|---|---|---|
| List | subscribers 4, posts 15 | 3 policy checks, action states, full-model JSON, version, title, URL | schema built, encoded and hashed; per-user table resolved 2 or more times |
| Search | posts 15 to 16 | same | same; related keys plucked (at most 1,000) or `exists` |
| Filter | 14 | same | same |
| View | not recorded | one record | schema, infolist access |
| Edit | 12 | one record, plus its options | schema, form defaults |
| Save | 6 | re-read `FOR UPDATE`, re-authorize, full edit attributes for the version | form rules resolved per request |
| Bulk, 50 records | 203 | lock, authorize twice, version, write, event | `declaredFor` run only to read `MaxSelectableRecords` (`go/action_runs.go:1069`) |
| Dashboard | 7 for the page | one aggregate per stat or bucket set | each deferred widget is its own request (R4) |
| Global search | one per resource and its policies | view, then update | per-user table resolved per resource |
| Bell partial reload | 2 | none | panel and user props, schema build, default view |

Responses, gzipped [bench]: posts list 21.1 kB, edit 20.2 kB, subscribers 2.2 kB, bell 0.2 kB. Size isn't a problem.

## R1. A search ORs full text with other columns and relations

**Root cause.** `full_text_searched` (`rust/halogen-macros/src/resource/query.rs`) and `fullTextSearch` (`go/internal/bind/list.go:387-415`) build one `WHERE` group: full text matches, or any other searchable column matches, or the related key is among the matches. One predicate then needs two different indexes.

**Evidence.**
- Posts search for an author's name: 12.3 s on PostgreSQL, 2.2 s on MariaDB, 267 ms on SQLite [bench].
- The plan (`roadmap/phases/p38-realtime-and-performance.md:63`): the bitmap of 142,567 posts outgrows 4 MB of `work_mem`, 33,075 of 66,564 heap blocks go lossy, and each row of a lossy block reparses four columns with `to_tsvector`. The count alone takes 21.6 s without parallel workers, and 137 ms when the bitmap fits.
- Split into a union of keys, the same count takes 3.0 s, and with a stored `tsvector` the author search takes 0.13 s against 15.4 to 16.4 s (same file, T38.8's outcome).

**How it scales.** With the number of rows the widest branch matches, and off a cliff once the bitmap leaves `work_mem`. `work_mem` is per operation, and "the total memory used could be many times the value of work_mem" (PostgreSQL, runtime-config-resource), so raising it is a server decision and not the fix.

**What the databases document.**
- PostgreSQL, indexes-bitmap-scans: combining indexes loses their order, "and so a separate sort step will be needed".
- PostgreSQL, textsearch-tables: with a stored column "searches will be faster, since it will not be necessary to redo the to_tsvector calls to verify index matches".
- PostgreSQL, textsearch-controls: "Ranking can be expensive since it requires consulting the tsvector of each matching document".
- MySQL 8.4, index-merge-optimization: "Index Merge is not applicable to full-text indexes." So the OR can't combine them there at all.
- SQLite, optoverview: an OR is optimized only when every subterm is separately indexable.

**Design.** A search is a set of keys, not a predicate.

```sql
where posts.id in (
    select id from posts where fts @@ :query            -- reads the GIN or FULLTEXT index
    union
    select id from posts where user_id in (:author_keys) -- reads the foreign key's index
)
```

- One branch per index: the full-text columns, each indexable own column, each relation. Scope, tab and filters stay outside and apply once.
- The text is a stored generated `tsvector` with its GIN index on PostgreSQL. MySQL and MariaDB keep `FULLTEXT`, and SQLite its FTS table.
- Relevance ranks the rows of the full-text branch only. A row found through a relation has no rank and sorts after by the list's own order. Today the author search ranks every one of the 142,567 posts.
- Only `SearchMode::FullText` changes. `Contains` stays a leading-wildcard scan, see R1b.

**Incremental or redesign.** Same thing here. The union is T38.12's first half and needs no upstream change; `db::union` exists in Rust (`LR database/src/db/builder.rs:93`) and `Query.Union` in Go (`LGO/db/query.go:1485`). The stored vector waits for U65 in Rust, and Go needs the same ask: its search also wraps each column in `to_tsvector` (`LGO/db/search.go:132`), though its schema builder has `StoredAs`. Do the union now and the vector when both land.

**Breaks.** A host with full text runs one migration for the stored column. Order within a search changes for rows that only a relation matched.

**Size.** M. **Proof.** The bench's "posts: search an author" and "posts: search" on all four engines, with plans. The gate is that the author search falls below 1 s on PostgreSQL with the default `work_mem`, and "posts: pho" doesn't regress (10.8 ms).

### R1b. `Contains` search scans by design

`like '%word%'` with `unaccent`, `cast` or `collate` around the column can't use a B-tree. PostgreSQL's `pg_trgm` can index it, but "a pattern with no extractable trigrams will degenerate to a full-index scan". No equivalent exists on the other three engines. Halogen already has the right modes (`Trigram`, `FullText`, `Engine`), and `doctor` already warns (`go/doctor/doctor_test.go:72`). Filament does the same scan and has no other mode (`filament-5.x/packages/tables/src/Concerns/CanSearchRecords.php`, and `orWhereHas` per relation). No redesign. Documentation should name one default for a large table: full text.

## R2. Nulls-last as an expression

**Root cause.** A nullable column's order is emitted as `(col is null)` and then `col` on every engine: `rust/halogen-macros/src/resource/list.rs:726-733`, and Go's `ordering` (`go/internal/bind/listing.go:188`) with the dialect's `case when col is null then 1 else 0 end`. An index on `col` doesn't hold that expression, so the engine sorts every matching row to return 25.

**Evidence.**
- MariaDB: the posts list's default order is a filesort of 1,000,000 rows, 1.4 s, and 6.3 s over the 499,542 that the Published filter keeps (T47.5). The list takes 2.6 s and the filter 7.4 s, against 138 and 404 ms on PostgreSQL [bench].
- SQLite: `order by stage, (published_at is null), published_at desc` gives `USE TEMP B-TREE FOR LAST 2 TERMS OF ORDER BY`. `order by stage, published_at desc` reads the index alone and returns the same rows [plan].
- MySQL 8.4, order-by-optimization, lists an `ORDER BY` "with an expression that includes terms other than the index column name" among the cases that an index can't resolve.
- None of The Forge's indexes holds the default order either: `(publication_id, stage)` and `(publication_id, published_at)` exist, `(publication_id, stage, published_at, id)` doesn't (`rust/examples/demo/database/migrations/0001_01_01_000006_create_posts_table.rs:46-64`).

**How it scales.** Linear in matching rows, with a disk sort once they leave the sort buffer.

**Design.** Emit the order that each engine can read from an index, and use the expression only where the engine has no native form:

| Wanted | PostgreSQL | SQLite | MySQL, MariaDB |
|---|---|---|---|
| `desc`, nulls last (the usual default) | `col desc nulls last` | `col desc` | `col desc` |
| `asc`, nulls last | `col asc` | `col asc nulls last` | `(col is null), col`, with a functional index on MySQL |
| `asc`, nulls first | `col asc nulls first` | `col asc` | `col asc` |
| `desc`, nulls first | `col desc` | `col desc nulls first` | `(col is null) desc, col desc` |

- Sources: PostgreSQL indexes-ordering ("nulls last" for an ascending index; an index can be declared `DESC NULLS LAST` and read either way); MySQL working-with-null (nulls first in `ASC`, last in `DESC`); MariaDB documents NULL as the lowest value.
- On PostgreSQL `desc nulls last` needs an index declared that way. A plain index doesn't serve it, and it doesn't serve today's expression either.
- The key column follows as the last sort term with the same direction, and is the last column of the index.
- `halogen:doctor` already reads the table's indexes (`rust/halogen-macros/src/resource/doctor.rs:73-85`). Extend its existing sort check to the whole default order: scope, equality filters, sort terms with direction, key.

**Incremental or redesign.** Dropping the redundant key where native order already agrees is small and covers the measured cases on three engines. The table above is the whole design and I recommend it outright. Rust can't write `nulls last` until U22/LG8 lands: the compiler appends `asc` or `desc` after the expression (`LR database/src/db/builder/compile.rs:293-299`), so raw SQL can't carry it. Go can now, through `OrderByRaw` (`LGO/db/query.go:1368`).

**Breaks.** Nothing visible if the table above is kept. Ascending nulls-last on MariaDB stays unindexed: it has no expression indexes, and `ORDER BY` recognizes a virtual column only from 12.1. D74 keeps nulls last there.

**Size.** M, with the demo's indexes. **Proof.** The plans of "posts: list" and "posts: filter" on each engine show no sort, and MariaDB's list falls from 2.6 s toward its count. The count is the rest of it (R3), so measure the page read apart from the count.

## R3. Counts and far pages

**Root cause.** A numbered list counts all matching rows. That can't be made cheap: `count(*)` "will require effort proportional to the size of the table" (PostgreSQL, functions-aggregate). And `OFFSET` rows "still have to be computed inside the server" (queries-limit).

**Rust is already right.** `numbered_page` (`rust/halogen/src/resource/list.rs:38-95`) runs the count and the first page together, reuses the `total` that the browser sends back, caps with `count_limit`, and reads the second half of the list from its end.

**Go misses all but the cap.** `go/resource.go:1461-1484`:
- `schema.TableQuery` has no `Total` (`go/schema/query.go:84-107`), though the contract defines it (`contract/v1/query.schema.json:428`) and core sends it (`packages/core/src/table-pagination.ts:18`). Go counts again on each page. This is a gap in the contract's behaviour as well as a cost.
- The count and the page run one after the other, and a page near the end reads every row before it.
- `tabCounts` (`go/resource.go:1500-1528`) counts tabs one at a time, rebuilding the scope for each. Rust also counts them in turn (`rust/halogen/src/http/handlers/resources.rs`, `tab_counts`).

**Design.**
- Port `numbered_page` to Go as non-generic code over `*db.Query` (it is the first piece of B1's engine), and add an HTTP case to `conformance/http` for `total`, so that no backend can skip it again.
- Tab badges: one query with one conditional aggregate per tab, `count(*) filter (where ...)` on PostgreSQL and SQLite, `sum(case when ... end)` elsewhere, when no `count_limit` is set. With a cap, separate capped counts stay cheaper, since a capped count stops early. **[hypothesis]** that one scan beats N index counts; measure on the comments list (170 ms, 4.6 s, 918 ms [bench]).
- The default: see D74.

Filament counts on every request and pages by `OFFSET` (`CanPaginateRecords.php`, the same file in 5.x and 6.x), with `Simple` and `Cursor` modes but no cap and no reuse. Halogen's Rust design is ahead of it.

**Breaks.** Nothing in Go. **Size.** S. **Proof.** Add "deep page" and "last page" to `go/examples/demo/bench/bench_test.go`, which has neither, and count queries: page 2 must run one query fewer than page 1.

## R4. One session's requests run one at a time

**Root cause.** Both frameworks write the whole session back at the end of every request (U61, `LR http/src/session/middleware.rs:59-115`), so two overlapping requests lose each other's writes. Halogen prevents that with a lock around every request of the session: `go/stack.go:339-365`, and `rust/halogen/src/http/middleware/block_session.rs:19`, which retries every 50 ms. A request waits up to 10 s and then gets a 423.

**Effect.** Each widget that isn't eager is its own deferred group (`go/dashboard_widgets.go:169`), so its own request. Their parallelism ends at the lock: the dashboard takes the sum of its widgets rather than the slowest, and a poll or the bell waits behind them. **[hypothesis]** for the size of the effect. The lock itself is certain from the source.

**Design.** Only a request that writes the session needs exclusion.
1. Upstream U61: skip the write when the session didn't change. This removes the lost update for the reads that are most of a panel's traffic.
2. Then lock only requests that can write: non-GET requests and full page visits, which age the flash data. Deferred props, partial reloads, polls and global search run without a lock. That is P46 T46.8's plan.

**Incremental or redesign.** Merging all widgets into one deferred group would avoid the queue today, but then the slowest widget holds back every other, so I don't recommend it. Keep the lock until U61 lands, since it is correct.

**Breaks.** Nothing visible; a read that flashes data must be classed as a writer. **Size.** M after U61. **Proof.** A browser timing of The Forge's dashboard with the Redis or database session driver: time to the last widget against the sum and the maximum of the widgets' own times, with and without `WithoutSessionLock`.

## R5. The schema is built and hashed to learn that it wasn't needed

**Root cause.** The schema is an Inertia once prop, which is right: the browser keeps it. But its key is a hash of its content. To compute the key the server builds, clones and serializes the whole schema, and then usually drops it because the browser already has that key.
- Rust: `once_schema` (`rust/halogen/src/http/handlers/resources.rs:1102-1124`), awaited before the lazy props are known, so a bell reload pays it too.
- Go: `onceSchema` (`go/pages.go:941-949`) with deterministic JSON. `index` builds the schema twice, at lines 55 and 877, and `viewState` builds it once more per saved view (`go/saved_views.go:90-94`).
- T47.1 is marked done and says the schema "is serialized and hashed once per resource, ability set and locale". The code doesn't do that.
- `for_user` runs every column's `visible_for` and clones the table. One list calls it from `index_schema`, `paginate`, `count` and others (`resource_impl.rs:735,772,798,878,889`, `list.rs:113`). In Go `r.list.For` has 14 call sites, two or three on one list request.

**Design.** Split what is fixed at boot from what a request decides, and hash the decision rather than the result.

- **At boot**, per resource: the declared schema and a revision, the hash of its canonical JSON.
- **Per request**, once: a `Viewer`, holding what this user may see here: the visible columns, fields, actions and filters as a set over the declared names, the abilities that shape the schema, the locale, the live flag, and the output of the few request-dependent adjustments. It lives in the request's memo, which both editions have (`laravel::once_for` in `rust/halogen/src/http/memo.rs`; request context in Go).
- **The key** is `hash(revision, viewer)`. The schema itself is built inside the lazy prop, so it is built only when the browser doesn't hold the key.
- Every other reader (paging, counts, exports, actions, saved views) takes the `Viewer` and stops resolving the table again.

This needs no process cache and so has no invalidation. Inertia's once props already carry the skip (`LGO/inertia/resolve.go:295`). An adjustment that reads the database still runs per request, because its output is part of the key.

**Incremental or redesign.** The incremental fix memoizes `declaredFor` and `for_user` per request. It removes the repeats but still serializes the schema on each visit. The `Viewer` is the better target, and the memo is its first step, so nothing is wasted.

**Breaks.** Nothing public. A wrong `Viewer` would serve a stale schema, so the rule to test is: two requests with different schemas never share a key. A property test over The Forge's personas and locales can check that in both languages.

**Size.** M. **Proof.** Allocations and CPU of "posts: bell reload" and of a second visit to "posts: list", before and after. **[hypothesis]** that this is a visible share of the 8.2 ms.

## R6. A row is the whole model as JSON, cut down

**Root cause.** The row type on the wire is a map of columns, and both editions reach it by encoding the whole model and dropping keys.
- Go: `bind.PageRecords` marshals the whole paginator and decodes it again (`go/internal/bind/listing.go:296-313`). `toWire` then retokenizes each value with a new decoder, encoder and buffer (`go/wire.go:42-72`), and `Row` copies the kept columns. `wireRecord` (encode, decode, retokenize) has 16 call sites. A list with groups and versions runs it up to three times per row (`go/list_groups.go:33`, `go/action_runs.go:52`).
- Rust: `to_json(model)` per row (`rust/halogen-macros/src/resource/list.rs:41`), again for groups (`list.rs:288`), keys (`bulk.rs:139`, `mode.rs:666`) and the version.
- The version encodes the edit record even when a version column or `updated_at` gives the token: `current_version` (`rust/halogen-macros/src/resource/version.rs:119-124`) evaluates `edit_record` first, and Go's `recordVersion` (`go/action_runs.go:52`) does the same before `versionOf` (`go/writes.go:1167-1186`) returns the column.
- Policies: view, update and delete run per row for the abilities, then again for each built-in action's state (`go/action_runs.go:175-205`).

**How it scales.** Rows per page times columns of the model, not columns shown. A `body` column of 20 kB is encoded 25 times and dropped 25 times.

**Design.** The list compiles its projection at boot: for each shown column, how to read it from the model and how to encode it.
- Go: accessors over `db.Fields(reflect.Type)`, each writing to a `jsontext.Encoder`, with the integer kinds that can pass `MaxSafeInteger` known from the type instead of found by tokenizing. A value with its own marshaler falls back to `json.MarshalEncode` and the safe-integer pass.
- Rust: the macro already emits `INDEX_KEYS`. A serde `Serializer` that skips unlisted fields writes only those, with no intermediate `Value`. Serde calls `serialize_field(name, value)` per field, so the filter is a small standard adapter.
- The version comes from its column when there is one, and the record is encoded only for the hash fallback.
- A record's abilities are resolved once per (record, ability) in a per-row struct that both the abilities and the action states read.

**Incremental or redesign.** The lazy version and the per-row abilities are small fixes to make at once. The compiled projection belongs to B1 and B2, whose engines need it in this shape anyway.

**Breaks.** A policy with side effects would run fewer times. The wire stays byte for byte the same, which the contract and HTTP cases check.

**Size.** M. **Proof.** Allocations per row of the bench's posts list; count policy calls in a feature test. **[hypothesis]** on the milliseconds.

## R7. Summaries: one query per group, and no bound

**Root cause.** `summarizeGroups` (`go/summaries.go:73-104`) runs one aggregate query for each group on the page, in turn. Rust runs the same queries four at a time (`rust/halogen-macros/src/resource/list.rs:342-354`). The summary of all matches scans them all: `sum(fee)` takes 3.6 s from a cold buffer pool on MariaDB (T47.5).

**Design.**
- One query: `select group_col, sum(..), avg(..) from matching where group_col in (the page's groups) group by group_col`, with nulls as one more branch. A query per group is never needed.
- Page summaries come from the rows already read.
- The all-matches summary becomes its own deferred prop, so the records don't wait for it. Past the `count_limit` it is skipped or asked for (D74).

**Breaks.** Summaries may arrive after the rows. **Size.** M. **Proof.** Query count of a grouped list with 10 groups goes from 10 to 1.

## R8. Bulk runs

**Root cause.** Each record is found and locked, authorized, written, and committed on its own (`rust/halogen-macros/src/resource/bulk.rs:33-62,161`; `go/action_runs.go:1111-1180`). 50 deletes take 203 queries: 157 ms on PostgreSQL, 64.5 on MariaDB, 25.3 on SQLite [bench]. `matching_keys` also loads whole models to return their keys.

**Not all of it is waste.** One transaction per record is what lets one failure leave the other 49 done, and model hooks need a write per record. Filament does the same by default (`DeleteBulkAction.php`, `$records->each`) and documents `fetchSelectedRecords(false)` as the opt-out, which deletes with one query and skips model events.

**Design.**
- Lock the selection in chunks with one `select ... where id in (...) order by id for update`, as Go's collection runs already read theirs (`go/selection.go:99`). Then authorize, check versions, and write each record in a savepoint inside the chunk's transaction. A failed record still rolls back alone. That removes a select and a commit per record and keeps hooks, events and outcomes.
- `matching_keys` selects the key column only.
- A delete whose model has no delete hooks and whose resource has no hook of its own could be one `delete ... where id in (...)`, with the events dispatched after. Only as an explicit opt-in (D74).

**Breaks.** Locks are held for a chunk rather than a record, so chunks stay small (100), and the key order avoids deadlocks between two runs. After-commit work runs once per chunk.

**Size.** M. **Proof.** "bulk delete of 50", with statements, commits and time. A savepoint is a statement too, so the statement count falls less than the commits do, from 50 to 1. **[hypothesis]** that the commits are most of the time.

## R9. Every list reads every column

**Root cause.** Model queries select all columns (`LGO/docs/models.md:409`; U43 for laravel-rust). The Forge's posts carry their body through every list, sort and bulk key read.

**What is possible.** In Go a subset already hydrates through public API: `builder.Select(cols...)` gives a `*db.Query`, and reading `M` from it leaves the other fields zero, since a missing column is only an error when the query asked for every column (`LGO/db/scan.go:138-147,399+`). Rust waits for U43.

**The catch.** A policy, hook, computed column or `visible` closure that reads an unselected field would see a zero value and could answer wrongly. For a policy that is a security fault, not a performance detail.

**Design.** Don't make it implicit. A resource declares it (`list_columns` or similar), Halogen adds the key, the shown columns and those the sort, title, version and relations need, and the docs state that policies see only these. Keep hydrating whole models by default.

**Recommendation.** Do it after R2. Sorting wide rows is the part that hurts, and R2 removes the sort. **Size.** M. **Proof.** "posts: list" with a realistic body (the seed's body size matters, state it).

## R10. Sorts by a related column

Go orders by correlated subqueries (`orderByRelated`, two per row with the null key), evaluated for every matching row before the sort. Rust left-joins the related table once, which is better, and Filament uses one correlated subquery (`support/src/Services/RelationshipOrderer.php`).

No index spans two tables: MySQL's order-by-optimization excludes `ORDER BY` columns that aren't all from the first nonconstant table. With a left join the planner must also start from the posts.

**Design.** Go joins as Rust does. For a non-nullable foreign key, use an inner join in both, so the planner may start from the related table's index on the sorted column and stop after a page. **[hypothesis]** that PostgreSQL picks that plan; check with `EXPLAIN`. An inner join drops a row whose key points nowhere, so it needs a real foreign key constraint. Beyond that, a sort over millions of rows needs the value on the row, and the docs should say so.

**Size.** S. **Proof.** A "sort by author" case, which neither bench has.

## R11. Global search

`searchGlobally` (`go/globalsearch.go:256`) runs `q.Limit(limit).Get` with no order unless the mode is full text, so which ten results appear is up to the plan. It loads whole models for a title and a URL, and authorizes view and then update for each.

**Design.** Order by relevance in full text, otherwise by the key descending. Run the same key-set search as R1. The budget (2 s) and the four slots are right in both editions and stay.

**Breaks.** The order of results becomes fixed. **Size.** S. **Proof.** An HTTP case with 11 matches. Watch the plan for a rare term: ordering by key can walk the primary key to the end, so measure before and after on "pho".

## R12. Shared props

Each request builds the whole panel prop and encodes the user: `share` in `go/share.go:30` and `into_props` in `rust/halogen/src/http/middleware/handle_inertia_requests.rs`. Go encodes the user twice and authorizes access in `share` and again in `admit` (`go/stack.go:246`); Rust reuses the first answer through `panel_access`.

**Design.** Go memoizes the access decision per request, as Rust does. The panel's fixed part (brand, colours, features, paths without a tenant) is encoded at boot and spliced in as raw JSON. Navigation and catalogs are already lazy once props, which is right. Low priority. **Size.** S. **Proof.** Allocations of the bell reload.

## 1.2 The MySQL outliers need a plan before a fix

MySQL 8.4 at 1M rows on CI: posts filter 166 s, dashboard 93.6 s, posts list 4.2 s [bench]. The same filter takes 7.4 s on MariaDB on another machine. The bench explains its queries on PostgreSQL and SQLite only (`rust/examples/demo/benches/panel/plans.rs`), so there is no evidence of the cause.

- **[hypothesis]** Filter: a filesort over about 500,000 rows in `<sort_key, rowid>` mode, then a random read per row of a table larger than the buffer pool. MySQL documents that mode; nothing here shows it was used. R2 removes the sort whatever the mode.
- **[hypothesis]** Dashboard: trend buckets group by `hour(created_at)` and similar (`rust/halogen/src/widgets/aggregate.rs:447-461`), which scan the range and build a temporary table.

First step: add `EXPLAIN ANALYZE` for MySQL and `ANALYZE` for MariaDB to the bench's plans, and record `innodb_buffer_pool_size`.

## 1.3 The read path as it would be built today

R3, R5, R6, R9 and B1 meet in one shape, the same in both languages:

```
boot     Plan       immutable per resource: declared schema + revision, columns (accessor, encoder,
                    SQL expression), order terms per dialect, search branches, action table
request  Viewer     once: visible set, abilities, locale, tenant. Everything below takes it
query    Matching   scope + tab + filters + search keys, on the framework's plain query type
         Page       order from the Plan, count policy, window (first, from the end, keyset)
rows     Row        model -> policy answers once -> encoder writes only the shown columns
```

- It differs from fixing each item alone in one way: the per-user table, the projection and the order stop being recomputed by whoever needs them.
- I recommend reaching it through B1's and B2's steps rather than as a separate rewrite. Those steps move the same code.
- Nothing in the contract, the HTTP routes, policies, tenancy or validation changes.

---

# Part 2: build time

## B1. Go: the engine is made of methods of generic types

### Why each package compiles it again

1. **Bodies travel as source-like IR.** The export data holds "IR for bodies of generic functions that may be instantiated in another package" (`GO/compile/README.md:148-154`).
2. **An instantiation is compiled wherever it is used.** "Normally, we only compile local functions [...] But for generic functions, we might have an instantiation that no other package has seen before. So we need to be conservative and compile it again." (`GO/compile/internal/noder/reader.go:1212-1221`).
3. **Naming the type is enough.** Reading an instantiated type reads every one of its methods, queues each body, and asks for a wrapper (`reader.go:849-876`). `halogen.Panel[User]` in a signature brings all 505 methods, called or not.
4. **Nothing remembers that a dependency already did it.** `importedDef` excludes anything with type parameters, and a TODO says so (`reader.go:4023-4042`).
5. **Struct models don't share code.** A shape is the type's underlying type, and only pointers under a basic interface collapse into one (`Shapify`, `reader.go:959-1025`). Each model struct is its own shape, so six resources are six copies of 383 methods.
6. **The linker cleans up too late.** Duplicates are dropped at link time. The Go design document says so: identical instances "will automatically be de-duplicated by the linker" (generics-implementation-dictionaries-go1.18). The compile time is already spent.

**Evidence.** 20,392 functions and 7.9 MB in one package, of which `Resource` 2.7 MB in 4,995 functions, `Panel` 0.64 MB in 1,350 and `resourcePages` 0.27 MB [CI]. `admin` declares 6 resources: 6 x 383 is 2,298 methods, so about 2.2 functions per method (shaped body, dictionary entry, wrappers) [count].

### What doesn't need a type parameter

| Type | Methods | Public surface | Engine (unexported) |
|---|---|---|---|
| `Panel[U]` | 505 | 153, about 1,110 lines | 352, 6,347 lines |
| `Resource[M, U]` | 383 | 96, about 555 lines | 287, 5,805 lines |
| `resourcePages[U]` | 171 | 0 | 171, 4,294 lines |

[count]. Of `Resource`'s engine methods, 183 of 284 name neither `M` nor `U` in their body, 80 name `*M` or `[]M`, 27 call a generic model function, 21 name `model.Builder[M]`, and one names `U`. Of `resourcePages`' 171, 16 name `U`. So about 16,400 lines are generic because of their receiver, not their work.

The seam already exists: `anyResource` (`go/resource_contract.go:72`) is non-generic, about 130 methods, and carries records as `any` holding `*M`.

### The split

```go
// Compiled once, in package halogen.
type resource struct {            // the engine: list, writes, actions, transfers
    model  modelOps
    policy policy                 // func(ctx, user, record any) error per ability
    hooks  hooks                  // func(ctx, record any) error
    list   bind.Table
}

// What only the framework's generic functions can do. One small constructor per model.
type modelOps struct {
    typ    reflect.Type
    query  func() any                                             // *model.Builder[M], for typed scopes
    plain  func(scoped any, columns ...string) *db.Query          // Builder.Select
    read   func(ctx context.Context, q *db.Query) ([]any, error)  // rows as *M
    load   func(ctx context.Context, records []any, relations ...string) error
    create, save, delete func(ctx context.Context, record any) error
}

func opsOf[M any]() modelOps

// The typed surface: what a host sees, unchanged.
type Resource[M any, U auth.Authenticatable] struct{ engine *resource }

func (r *Resource[M, U]) BeforeCreate(hook func(context.Context, *M) error) *Resource[M, U] {
    r.engine.hooks.beforeCreate = func(ctx context.Context, record any) error { return hook(ctx, record.(*M)) }
    return r
}

type PanelResource[U auth.Authenticatable] interface {
    Labels() Labels
    resourceFor(U) *resource // unexported, names U: a resource of another user type doesn't compile
}
```

- **Stays generic:** the two builders' setters, `opsOf`, the `With` constructors over typed callbacks, and `model.Builder[M]` in the signatures of scopes and filters.
- **Assertions** sit in the setter that takes the typed callback, and nowhere else. The engine only passes records that its own `modelOps` made, so they can't fail unless Halogen has a bug. `auth.User[U]` is called by one closure that `NewPanel` stores.
- **Queries** run on `*db.Query`: `GetInto`, `Union`, `JoinSub`, `OrderByRaw`, `Count`. Writes and relation loads exist only as generic functions, which is why `modelOps` is needed.
- **Engine search** (`laravelsearch.Query[M]`, `go/internal/bind/list.go:544`) moves into the setter that selects that mode. Today it gives every model 0.26 MB of `search.Builder[M]` whether or not it uses an engine.
- **`form`, `table`, `action`:** their `F` and `C` parameters are pointers under `any`, so they share one shape. `form.(*field)` at 0.22 MB is the cost of 78 methods per field type. Shrink the bodies by the same rule (the setter stores, a non-generic function works), last and only if the measurement still shows them.

### Dead code: what the linker will still keep

- A reachable type keeps a method that is called directly, that matches a method of a reachable interface type, or any exported one if reflection can call it: "If we find a REFLECTMETHOD, we give up on static analysis, and mark all exported methods of all reachable types as reachable" (`GO/link/internal/ld/deadcode.go:435`, and the check at line 462).
- That flag is always on here. Laravel for Go calls `MethodByName` with names it computes (`LGO/model/relation.go:605`, `model/reflected.go:59`), and so does Halogen (`go/related_aggregates.go:17,135`). Removing Halogen's own calls gains nothing.
- So every exported method of `Panel[User]` and `Resource[M, User]` stays in the binary. This is a reason to keep them one line long, and it puts a floor under the gain.
- Unexported engine methods are kept today because `anyResource` is an interface with their names. As methods of a concrete `*resource`, called directly, unused ones can go.

### What to expect

- Generic code in the root package: from about 23,000 lines to about 3,000. **[hypothesis]**
- The three engine types hold 3.61 of 7.9 MB [CI]. That is the most this split can remove from that package, less the setters that stay. `model.Builder` (0.7 MB) is the framework's and stays. About 3.1 MB isn't attributed in that table and must be broken down first.
- I don't predict seconds. Compile time follows the IR compiled more than the bytes emitted, and step 1 is small enough to settle the ratio.

### Alternatives considered

| Option | Verdict |
|---|---|
| Code generation per resource | No. Same cost in the same package, plus a tool to run |
| A non-generic `*Panel` with Go 1.27's generic methods | Compiles least. But a resource of the wrong user type fails at boot rather than at compile time. D74 |
| `[M any]` over pointers so that shapes collapse | The type parameter would be `*Post`, and every declaration and framework call needs `Post`. No |
| Hide the panel: `func Panel() laravel.Package` | Worth adopting in the docs whatever else happens, see step 0 |

### Steps, each compiles, tests and ships alone

0. **Docs and samples: return `laravel.Package` where the caller only registers it.** The samples return `*halogen.Panel[models.User]` (for example `go/examples/demo/admin/panel.go:47`), so every caller names the type and compiles the panel. An interface result should stop that at the package boundary. **[hypothesis]**: check with one caller before changing the docs. No API changes. Tests that call the panel's own methods keep the typed value.
1. **`resourcePages` becomes non-generic.** Only 16 methods need `U`, through `panel`. Move the panel's request-time methods they call onto a non-generic `panel` struct inside `Panel[U]`. This is the pilot: measure here and decide on the rest.
2. **The rest of `Panel`'s engine:** shell, navigation, tenancy, accounts, pages. `U` crosses as `any` in stored closures.
3. **`modelOps` and the read path:** list, counts, sorts, search, summaries on `*db.Query`. R1, R2, R3, R6 and R10 are written here once, in their final form.
4. **The write path:** store, update, delete, versions, links, undo.
5. **Transfers, relations, stores, global search, activity.** `anyResource` and `resourceFor[U]` go.
6. **Builder packages** (`form`, `table`, `action`, `widgets`), if the numbers still ask for it.

### Risks

- A panic from `record.(*M)` instead of a compile error inside Halogen. Keep the assertion in the setters only, and lint for `.(*M)` elsewhere.
- Nil interfaces: a nil `*M` in an `any` isn't nil. The engine must treat "no record" as its own case (`pg.writes` already compares `record == nil`, `go/pages.go`).
- `db.Query` skips what `model.Builder` adds: global scopes, eager loads, inlined aggregates, pivot rows. Start from the typed scope and convert through `Builder.Select`, never from `db.Table`.
- Steps 2 to 5 touch most of the package. They need a branch with no parallel work on the same files.

**Public API:** declarations are unchanged, one typed chain per resource. Breaks only for code that implemented or embedded Halogen's interfaces, which `panelResource()` already prevents.

**Proof.** On the same runner, before and after each step, for `go/examples/shop/admin` and for a one-resource package:
- `go build -debug-actiongraph=graph.json` for each package's own compile time;
- `go build -gcflags=-bench=out.txt` for time per compiler phase;
- `go tool nm -size -sort size` on the package's archive, grouped by receiver.

**A count to check.** 382 is the number of directories with Go files in Go Shop, and 232 of them import the root package [count]. The rest may name a panel through another package's result, which is what step 0 tests, so count the packages that compile `halogen.(*Panel[...])` from their symbol tables.

## B2. Rust: the macro emits the engine into the host

### What a resource costs

- `#[halogen::resource]` can emit about **6,600 lines and 400 functions** per resource, counted inside `quote!` without relation managers and stores, with all options on [count, upper bound]. The largest: `list.rs` 639, `resource_impl.rs` 619, `mode.rs` 535, `relations.rs` 410, `tenancy.rs` 320, `global_search.rs` 315, `export.rs` 280.
- They are concrete functions of the host crate, so the host pays for all of it: parsing, name resolution, type and borrow checking, MIR, and LLVM, per resource. Nothing is shared between two resources of one crate.
- **Measured consequence:** one crate with Shop's 209 expansions and another with 103 got a hosted runner shut down (`roadmap/phases/p73-code-quality.md:112`). The answer was about 20 expansions per crate, which limits the symptom. The Forge's 12 resources and 6 relation managers build in one crate.
- Halogen's handlers are already built right: thin `<U, I>` handlers over inner functions on `AnyPanel<U>`.

### Two different costs

| | Type and borrow checking | LLVM |
|---|---|---|
| Macro output (today) | per resource, in the host | per resource, in the host |
| Generic over `R: ModelResource` (T73.1) | once, in `halogen` | per resource, in the host |
| Non-generic over erased records | once, in `halogen` | once, in `halogen` |

Sources: rustc-dev-guide, monomorphization ("it comes at the cost of compile time"; specialized functions from crate A are generated in crate B's units, non-generic ones aren't); Rust API Guidelines, flexibility ("Specializing generic functions means that the function body is duplicated").

T73.1 alone fixes the first column. Its done-when ("`list.rs`, `finders.rs`, `query.rs`, `conditions.rs`, `soft_deleting.rs` hold no generic code", line 106) would pass with every body still instantiated per resource. The target needs the third row too.

### Design

1. **The declaration.** The macro emits `impl ModelResource for PostResource` with its types and consts, the typed hooks the host wrote, and column tables. A few hundred lines, all specific to this resource.
2. **The typed shim.** `halogen` implements one object-safe `ResourceEngine` for every `R: ModelResource`: downcast the record, call the typed hook, box the future. Short bodies, since these are instantiated per resource.
3. **The engine.** Plain functions over `&dyn ResourceEngine`, `ErasedRecord` and the untyped `Builder<()>`: paging, ordering, search, summaries, bulk, write orchestration, events, versions. Compiled once, in `halogen`.

What limits step 3: laravel-rust's `get`, `save` and relation loads are generic over `M`, so model I/O stays in the shim, as `modelOps` does in Go. `ErasedRecord` already exists (`rust/halogen/src/resource/capabilities.rs`) and its downcast returns a named error. An `async fn` generic over `R` yields a future type per `R`, so the cut must come before the long async bodies, not after.

### T73.1's open work against this

| Open item (`p73-code-quality.md:95-106`) | Covers | Missing |
|---|---|---|
| Blanket capability layer over `R: ModelResource`; `CAPABILITIES`, `RESOURCE_METHODS`, `capability_impls`, `Mode` go | Macro output to trait impls | Bodies stay per resource unless split into shim and engine |
| `Records` trait, one write path for models and stores | Duplicate write path | Make it object-safe from the start |
| `ResourceParts`; `Binding` in place of `Scope`, `Nested`, `Bound<'a>` | Nesting and relation managers | Pass `Binding` by reference and keep it non-generic |
| `list.rs` and `soft_deleting.rs` still generate sorting, summaries, events | Frontend cost of those | Should land in the engine, with R2 and R7 in their final form |
| T73.4: records interface, feature structs | Relation managers' 831 emitted lines | Same cut |

**Incremental or redesign.** T73.1 as specified is the right direction and shouldn't be thrown away. I recommend adding one rule to it, rather than a second pass later: *a function generic over `R` is at most a shim; its body calls a non-generic function.* Doing the generic layer first and the erasure later would move the same thousands of lines twice.

**Steps.** (a) Measure. (b) `current_version`, `to_json` and group code (R6) move to the engine; small, and proves the pattern. (c) Ordering and summaries, with R2 and R7. (d) Filters and search, with R1. (e) The write path with `Records`. (f) `Mode`, bulk and actions. (g) Relation managers. (h) Delete the emitters, then merge Shop's docs crates back as the acceptance test.

**Risks.** Error messages: a typo in a hook must still point at the host's code, so the trybuild cases stay. Boxed futures add an allocation per call, which is nothing beside a query but belongs outside the per-row loops. `Send` bounds of generic async hooks are where this has the best chance of stalling.

**Needs a lane that may compile.** Thousands of lines of generic Rust written without a compiler isn't a plan.

**Size.** L. **Proof.** `cargo llvm-lines -p halogen-demo` grouped by function name, `cargo build --timings`, and `cargo expand` line counts for a minimal and a full resource. Gate: the cost of adding one more resource to a crate, not only the total.

---

# Already right, keep

- Records, navigation, catalogs and the user menu as lazy or once props; records read once per request and shared.
- Rust's `numbered_page`: concurrent count, reused total, cap, read from the end. Cursor pagination, and keyset exports.
- Relation search that plucks at most 1,000 keys and falls back to `exists`.
- Rust's join for a related sort. SQLite's FTS scores read once.
- The stale-while-revalidate widget cache (`cache.Flexible`), and global search's budget and slots.
- `doctor`'s index and search checks.
- The session lock, until U61: it is slow and correct.
- `model.Builder[T]` over a plain `db.Query`, and `AnyPanel<U>` handlers in Rust: the pattern that B1 and B2 extend.
- The per-record outcome of a bulk run.
- The contract and the renderer split. Nothing here asks to change them.

No rewrite of the HTTP layer, the panel's middleware, the contract or the Rust panel is supported by the evidence.

# Decisions

The choices that this analysis left open are settled in D74.

# Measure first

| Question | Measurement |
|---|---|
| Does B1 pay in seconds? | Step 1 alone, with the three commands above |
| What are the 3.1 MB that the symbol table's groups don't attribute? | `nm -size` grouped by package and receiver |
| Does an interface result stop recompilation? | One caller, before and after (step 0) |
| Where does Rust's time go, checking or LLVM? | `cargo build --timings` and `cargo llvm-lines` on The Forge |
| Why 166 s and 93.6 s on MySQL? | `EXPLAIN ANALYZE` in the bench |
| Do R5, R6 and R12 matter? | A CPU and allocation profile of posts list and bell at 10,000 rows |
| How much does the session lock cost? | The dashboard in a browser, with and without it |
| Does Go match Rust? | Go's bench lacks plans, deep page, last page, edit, save and dashboard |
