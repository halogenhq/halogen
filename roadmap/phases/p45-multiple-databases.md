# P45: Multiple databases

- **Status:** in progress
- **Effort:** about 9 d (estimate) (+1 d for MariaDB, +1 d for accent-insensitive search, the maintainer's decisions of 2026-12-04)
- **Source:** `roadmap/research/v1-audit-2026-12-04.md` (section 6.2, DB-01–DB-05, DB-07)

- **Milestone:** M5
- **Depends on:** P43 (the demo and its seed), P36 (CI), P22 (the write guard)
- **Priority:** must-v1
- **Goal:** Postgres, MySQL, MariaDB and SQLite are first-class production targets (D16). Today CI runs two aggregate tests outside Postgres, the demo compiles only `database-postgres`, and the three engines disagree on search case, locking and sort order. Halogen writes no raw SQL, so the work is semantics and proof, not ports.

| Task | Scope | Owns | Status |
|---|---|---|---|
| T45.1 | **The demo on every engine (DB-02, DB-07).** Cargo features for the drivers, `.env` presets and one documented command per engine, MariaDB included; the E2E config takes the database; a committed test environment (or relative assertions) so tests no longer depend on the developer's `APP_URL`. Demo: the README's coverage map gains a "Runs on" line. | `examples/demo/Cargo.toml`, `examples/demo/.env.example`, `examples/demo/e2e/playwright.config.ts`, `examples/demo/README.md`, `examples/demo/tests/support/**` | done |
| T45.2 | **The CI matrix (DB-01).** See the notes below. | `.github/workflows/tests.yml`, `examples/demo/tests/**` (driver-neutral fixtures and counters) | done |
| T45.3 | **One search semantics (DB-03, D41).** Case- and accent-insensitive Unicode search on every engine by default, with `without_search_folding()` on a column for exact matching, compiled per driver: `unaccent` with `ilike` on Postgres (the extension created by a migration the docs show), an accent- and case-insensitive collation on MySQL and MariaDB, and a Unicode folding of case and accents on SQLite (U23, under D38). Vietnamese fixtures in the matrix. Demo: the Posts and Subscribers searches for Vietnamese titles and names, typed with or without accents; the Redirects plugin's old links, searched exactly. | `crates/halogen-macros/src/resource.rs` (search conditions), `crates/halogen/src/table/search.rs` | blocked: done on Postgres, MySQL and MariaDB; SQLite waits for U23 (D38), and its two Vietnamese search tests are ignored there |
| T45.4 | **A portable write guard (DB-04).** SQLite drops `FOR UPDATE`, which the version check and action re-checks rely on. Guard the write itself: `update .. where key = ? and lock_version = ?` and check the rows affected, falling back to the conflict path; or begin write transactions `IMMEDIATE` on SQLite through an upstream transaction option. A concurrent-save test runs on every engine. Demo: the post form's conflict dialog on SQLite. | `crates/halogen-macros/src/resource.rs` (`find_locked`, the update), `examples/demo/tests/posts/conflicts.rs` | done |
| T45.5 | **Ordering (DB-05, D41).** NULLs last in both directions by default, emulated on MySQL and MariaDB with `col IS NULL`, and a typed `Column::sort_nulls(Nulls::First)` per column; a per-column or per-panel sort collation; upstream ask U22 for a public NULLS ordering. Demo: Posts by Published at (drafts have none) and by Title. | `crates/halogen-macros/src/resource.rs` (`sorted`), `crates/halogen/src/table/column.rs` | done |
| T45.6 | **Sort-only columns (D41).** The macro learns the nullability of the columns that only `sortable_by` and `default_sort` name, not only of `table()`'s first arguments and relation keys, so that the NULL order and SQLite's `NOCASE` apply to them and the boot refuses a nullable cursor sort. Demo: the Subscribers list, cursor-paginated and sorting Name by the nullable `last_name` (every 17th seeded reader has none), so paging past a NULL can skip or repeat rows; The maintainer delegated the choice: the boot refuses a cursor-paginated table whose sort includes a nullable column, with a named error, and the Subscribers list keeps cursor paging and sorts Name by non-null columns. The same example sits in `crates/halogen/docs/columns.md#pagination`. | `crates/halogen-macros/src/resource.rs` (`is_nullable`), `examples/demo/src/admin/resources/subscribers.rs`, `crates/halogen/docs/columns.md` | done |

**T45.2 notes**
- **Matrix:** the whole `cargo test -p halogen-demo` and an E2E smoke on Postgres (the supported floor and latest), MySQL's two LTS releases, MariaDB and SQLite. MariaDB is supported since the maintainer's decision of 2026-12-04 (D16). Versions, MariaDB's long-term releases included, are checked against the vendors' support policies when the task starts.
- **Driver-neutral fixtures:** a test that needs a failing write uses a policy or hook that refuses, not a plpgsql trigger (`tests/posts/form.rs:809`).
- **Query counters** match each driver's SQL (`tests/pages/dashboard.rs:55-63,158`, `tests/posts/crud.rs:612-642`, `tests/staff/list.rs:128`).
- **SQLite in parallel:** each test gets its own database file or in-memory database at boot; if the lock comes from the framework's `refresh_database`, an upstream ask first.
- **Feature tests that need one engine** say so explicitly and are few.
- **Versions (checked 2026-12-04):** PostgreSQL 15 to 19 (14 reached its end of life in November 2026), MySQL's LTS releases 8.4 and 9.7 (8.0's extended support ended in April 2026), MariaDB's LTS releases 10.11 to 12.3 (10.6's ended in July 2026), and SQLite.
- **Waiting on SQLite:** `conflict-merge` loses the merged save's "Saved." toast now and then when sessions are in the database (two failures in three runs on 2026-12-04, after T45.4): it passes with `SESSION_DRIVER=file` and on the other engines, and the server answers every save, so the cause is the session's overlapping requests writing it back over each other (U19), which SQLite's single writer reorders, not the write guard. The CI's SQLite leg leaves it out of its smoke until U19 lands; `posts-table` runs there since T45.5's collation, and the feature suite passes in full.

**Acceptance**
- CI runs the full demo suite and the E2E smoke on Postgres, MySQL, MariaDB and SQLite, and a failure on any engine fails the build.
- "phở" finds "PHỞ", and "pho" finds "Phở", on every engine; a `without_search_folding()` column matches only the exact text (feature test).
- Two concurrent saves of one post on SQLite end in one save and one conflict dialog, never a 500 (feature test).
- Posts sorted by Published at put drafts last, ascending and descending, on every engine.
