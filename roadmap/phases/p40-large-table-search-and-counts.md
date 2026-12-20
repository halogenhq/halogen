# P40: Large-table search and counts

- **Status:** in progress
- **Effort:** 6 d (+3 d for the v1 audit additions, +2 d for FTS5 on SQLite, the maintainer's decision of 2026-12-04)
- **Source:** `roadmap/research/rust-first-differentiators-2026-12-02.md`

- **Milestone:** M6
- **Depends on:** P24, P25, P22 (query hook); T40.4 on P49 T49.3 (`search_by`). T40.2 also feeds P12.
- **Priority:** must-v1 (moved into v1 by the maintainer's decision of 2026-12-04)
- **Goal:** search and pagination stay fast at tens of millions of rows. Today's search ORs `LIKE '%x%'` across columns, which can't use an index (`rust/halogen-macros/src/resource.rs:314-327`), and every page runs `COUNT(*)`.

| Task | Scope | Owns | Status |
|---|---|---|---|
| T40.1 | **Full-text search.** `Table::search_mode(SearchMode::FullText)` through `db::search(columns, terms)`. Results are ordered by relevance when the user hasn't chosen a sort. `db::search` runs on Postgres, MySQL and MariaDB (`LR/docs/queries.md:475`); on SQLite the mode searches an FTS5 index with the `unicode61` tokenizer and `remove_diacritics` (D41, U30), so it is available on every engine, case- and accent-insensitive as D41 requires. | `rust/halogen-macros/src/resource.rs` (`filtered`), `rust/halogen/src/table/search.rs` (new) | done: InnoDB's index holds committed rows alone, so the posts' full-text tests skip MySQL and MariaDB until U49 |
| T40.2 | **Search-engine mode.** See the notes below. | `rust/halogen/src/table/search.rs`, `rust/halogen-macros/src/resource.rs`, `packages/react/src/components/data-table.tsx` | done, without a place in the demo: The Forge keeps no search engine, so the mode is in the coverage map's "Not placed" list and the acceptance's feature test of an author's scope is unwritten |
| T40.3 | **Count modes (D42).** See the notes below. | `rust/halogen-macros/src/resource.rs` (`paginate`), `rust/halogen/src/table/count.rs` (new), `packages/react/src/components/data-table-pagination.tsx` | done |
| T40.4 | **Search shape and deep pages (PF-11, PF-15).** Relationship search columns as `related_key IN (subquery)`; a term that decodes as the key as its own exact branch; `SearchMode::Trigram` on Postgres with no `::text` cast on text columns, and the `gin_trgm_ops` migration documented; P49's `Table::search_by(name)` as the primitive the modes build on; the last pages of a key-sorted table answered by reversing the order. Demo: the Posts search over title, author, slug and ID; the Subscribers last page at 1M. | `rust/halogen-macros/src/resource.rs` (`filtered`, `paginate`), `rust/halogen/src/table/search.rs` | done: the Subscribers count up to 10,000 (T40.3), which has no last page, so the reversed last pages run on the Posts, and the Subscribers' last page shows once a search or a filter brings them under the limit |
| T40.5 | **A full-text column hidden from some users.** MySQL and MariaDB need a FULLTEXT index on exactly the MATCH column list. A table that searches with `SearchMode::FullText` and hides one of its full-text columns from a user (`visible_when`, `visible_for`) MATCHes a smaller set for that user, which no index covers, so the list answers 500 on those engines. The global search reads the index only over its exact column set (P12, `GlobalSearch::full_text_columns`); the list needs the same rule, falling back as the global search does, or a boot check. Demo: none of The Forge's full-text columns is hidden today; a test fixture of a hostile configuration covers it. | `rust/halogen-macros/src/resource.rs`, `rust/halogen/src/table/` | done: the resource reads its index's columns at boot, as a user who sees every column searches them, and a user denied one searches the rest as `Contains`, in the default sort, with `searchMode` reporting it; the global search reads the index under the same rule |
| T40.6 | **A search's keys read once on PostgreSQL.** A full-text search that also finds records outside its index keeps the keys of a union of its branches. Matched as `key in (<the union>)`, PostgreSQL may join the union to the list as a nested loop and run it again for each row, which statistics that count no row lead it to: in CI an export of 10,000 posts ran out its 5 minutes. On PostgreSQL both editions read the union's keys first, in one query, and the list, its count, its export and the global search match them as one bound array, `key = any(cast(? as bigint[]))` with the key column's type. No plan runs the union twice, and a broad search measured the same as the union's hash join. MySQL and MariaDB materialize a derived union once, and SQLite runs an uncorrelated `in` once, so they keep the union. Demo: the Posts search and its export, with PostgreSQL's hash and merge joins off in a test. | `rust/halogen/src/resource/engine/full_text.rs`, `go/internal/bind/list.go` | done |
| T40.7 | **A search through a relation other than a belongs-to, read once on SQLite.** A related search through a has-many, a morph-many or a join table matches as a correlated `exists`, which SQLite checks for each record of the list: The Forge's posts search the subjects of their newsletter issues (#782), and at a million posts the search for "pho", which finds one post, takes 249 ms in Rust and 330 ms in Go against 2.8 and 3.1 ms before, and Rust's bench refuses its plan's `SCAN posts` (P74's after-E5 outcome). An uncorrelated `key in (select <the related foreign key> from <related> where ...)` runs once. Go builds the clause itself (`relating` in `go/internal/bind/list.go`). Rust's `Relation` gives only `exists_where`, so it needs the relation's keys from laravel-rust (an upstream ask) or a fact of the macros. Demo: the posts search on SQLite, with the bench's plan check. | `rust/halogen/src/resource/engine/model.rs` (`related_matches`), `go/internal/bind/list.go` | open |
| T40.8 | **A broad full-text search's page on PostgreSQL.** T40.6 binds a search's keys as one array, and at a million posts PostgreSQL finds each of the 50,000 keys of a word of the text by the primary key, for the page as for the count: the search takes 509 ms in Rust and 543 ms in Go, against 329 and 271 ms before T40.6, and the search for an author 1.20 s and 1.36 s against 655 and 440 ms. Find the shape that keeps T40.6's guarantee, no union run again for each row, and the hash join of a broad search, from the plans of the bench at a million rows. Demo: the posts search. | `rust/halogen/src/resource/engine/full_text.rs`, `go/internal/bind/list.go` | open |

**T40.2 notes**
- **API:** `SearchMode::Engine`, available when `M: laravel::search::Searchable`.
- **Query:** `Post::search(q).keys()` is capped at N and intersected with the policy-scoped `filtered()` query.
- **Approximate results:** totals are labelled approximate, and past the cap the UI says "Refine your search".
- **Packaging:** behind a Halogen cargo feature, with code generated in the host. Filament has no Scout integration (`F6/packages/tables/docs/01-overview.md:726-742`).

**T40.3 notes**
- **Exact by default (D42):** a table counts exactly unless it opts in, per table, to `simple_paginate()`, `cursor_paginate()` (both shipped in P25) or `Table::count_limit(n)`.
- **`count_limit(n)`:** the count is `SELECT count(*) FROM (SELECT 1 … LIMIT n+1)` over the filtered query, so it reads at most n+1 keys on every engine. Past n the pager shows "n+" (for example "10,000+") and no last page, and the page itself is built with `Paginator::new` (`REG/laravel-rust-database-0.1.4/src/pagination/mod.rs:232`). The subquery uses laravel-rust's public builder, or an upstream ask under D38; P45's matrix runs it on every engine.
- **No estimates:** engine statistics are engine-specific and inexact, so no mode shows them (D42).
- **Docs:** when to choose each mode: exact counts for tables users page through to the end, simple pagination for feeds, cursor pagination for deep paging in key order, and a count limit for large tables that users search and filter.

**Acceptance**
- **FullText:** a demo `EXPLAIN` on Postgres shows the index on the posts' title, excerpt and content is used.
- **Engine mode** (with the database engine) never returns a post outside an author's `query` scope (feature test).
- **Count limit:** with `count_limit(10_000)`, the count query on the 1M-row subscribers bench table reads at most 10,001 keys (P38 bench harness), and the page shows "10,000+"; the same table without it counts exactly.

**v1 audit notes**
- **T40.3 (PF-10):** also skip the count on partial reloads that change only the page, carrying the total in the query state, and run the count concurrently with the page query.
- **T40.1 (DB-06):** SQLite's large-table search is FTS5 (D41), Halogen's own under D38 (U30). SQLite is a production target, so it never falls back to unbounded `LIKE '%x%'` scans.

**Acceptance of the v1 audit additions**
- A Posts search for an author's name at 1M uses an index on Postgres (`EXPLAIN` in the bench).
- On SQLite, a FullText search for "pho" finds posts titled "Phở" at 1M rows through the FTS5 index (`EXPLAIN QUERY PLAN` in the bench).
