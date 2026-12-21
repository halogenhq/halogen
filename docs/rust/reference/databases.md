---
title: Database compatibility and behavior
description: Compare the supported database engines and versions, and how each one searches, sorts and handles competing saves.
type: reference
related:
  - getting-started/compatibility
  - tables/search
  - tables/search
  - resources/lifecycle-hooks
  - test-and-deploy/performance
prerequisites:
  - concepts/schema-and-renderers
---

Shop runs the same orders resource on four database engines. Your application enables [Laravel Rust's driver feature](https://laravel.com/rust/docs/0.x/database#drivers), `DATABASE_URL` names the engine, and Halogen reads the connection's driver when it builds a query. Search, sorting and write locks differ between engines, as this page lists.

## Supported engines

Halogen names no driver. Shop builds with PostgreSQL's by default, and its `mysql` and `sqlite` features take the others. One driver serves MySQL and MariaDB, and the `mariadb://` scheme gives MariaDB's dialect.

| Engine | Versions in CI | Laravel Rust feature | Example `DATABASE_URL` |
|---|---|---|---|
| PostgreSQL | 15 and 19 | `database-postgres` | `postgres://shop@localhost/shop` |
| MySQL | 8.4 and 9.7 | `database-mysql` | `mysql://shop@localhost/shop` |
| MariaDB | 10.11 and 12.3 | `database-mysql` | `mariadb://shop@localhost/shop` |
| SQLite | The SQLite that the driver bundles | `database-sqlite` | `sqlite://storage/app/database.sqlite?mode=rwc&journal_mode=wal` |

A pull request runs the crates, Shop and The Forge on PostgreSQL 19. The nightly round runs The Forge, Shop and the Redirects plugin on every row of the table.

## What each engine needs

### PostgreSQL

A search that folds accents needs the `unaccent` extension. Shop's migration creates it on PostgreSQL alone, so it runs on all four engines:

::include[../../../rust/examples/shop/docs/reference/src/databases.rs#reference/databases/1]{meta='title="database/migrations/000002_create_unaccent_extension.rs"'}

A trigram search needs `pg_trgm` and `immutable_unaccent(text)`, `unaccent` wrapped in a function marked immutable, which an index may call. Index `immutable_unaccent(column)` with GIN and `gin_trgm_ops`.

A full-text search reads its text search configuration from `Table::search_language`, `english` unless set, so match the index's configuration to it. Ranking a record parses its text again, unless the table reads the parsed words with `search_vector`: a stored generated `tsvector` column named `search_vector` over the searched columns, with a GIN index, which the model leaves out. The Forge's [search migration](https://github.com/halogenhq/halogen/blob/main/rust/examples/demo/database/migrations/0001_01_01_000020_create_search_indexes.rs) sets up the trigram indexes and the vector.

### MySQL and MariaDB

Use `utf8mb4` for searchable text. Build the `FULLTEXT` index over the searchable columns in their declaration order. A term with no word that InnoDB indexes, such as a short word, matches by substring instead. InnoDB indexes committed rows alone, so a test that inserts and searches in one transaction can miss its own records.

Laravel Rust keeps the statements that a connection prepared, and runs them again. MariaDB 10.11, 11.8 and 12.3 run such a statement again with another plan once a statement of another shape has read the same table, and that plan can leave out the index that covered the first run. At a million posts, the posts list's count then scanned the whole table, and the sort by author read each post's row: the list took 289 ms instead of 93.5 ms at the median, and the sort 1.93 s instead of 627 ms. MySQL 9.7 keeps the first run's plan. Where a list on MariaDB is slower than its queries' plans account for, add `statement_cache_capacity=0` to `DATABASE_URL`, and the connection prepares each statement for each run.

### SQLite

Laravel Rust's driver turns on write-ahead logging for a writable file database, unless the URL's `journal_mode` sets another mode, so reads go on during a write. A [full-text search](../../tables/search.md#fulltext) reads an FTS5 table named `{table}_fts`, with the model's column names, whose `rowid` is the record's key. Give it the `unicode61` tokenizer with `remove_diacritics 2`, so a search matches across accents, and keep it in step with the table on each write.

## Search

A table searches with `SearchMode::Contains` unless you [choose another mode](../../tables/search.md#choose-a-search-mode), whatever its row count. A substring search reads `%` and `_` in the term as literal characters. For identifiers, `TextColumn::without_search_folding` keeps case and accents, and the term still matches part of a value.

| Engine | Default substring match | With `without_search_folding()` |
|---|---|---|
| PostgreSQL | `ILIKE` with `unaccent` on both sides | `LIKE` |
| MySQL | `LIKE` in `utf8mb4_0900_ai_ci` | `LIKE` in `utf8mb4_bin` |
| MariaDB | `LIKE` in `utf8mb4_uca1400_ai_ci` | `LIKE` in `utf8mb4_bin` |
| SQLite | `LIKE`, which folds the case of ASCII letters alone | `instr(column, term) > 0` |

| Mode | How the table finds records |
|---|---|
| `Contains` | The substring match above |
| `Trigram` | The indexed `immutable_unaccent(column)` on PostgreSQL for folded text, and the substring match elsewhere |
| `FullText` | `websearch_to_tsquery` on PostgreSQL, boolean `MATCH … AGAINST` on MySQL and MariaDB, and the FTS5 table on SQLite. Without a sort of the user's, the most relevant records come first |
| `Engine` | The model's search engine, with Halogen's `search` feature. The list keeps to the first 1,000 keys that it returns |

A full-text table can't use `cursor_paginate()`, since the relevance order has no column for a cursor to follow, and the panel refuses to boot with both.

## Sorting

Text sorts in its own collation, apart from search folding. Records without a value sort last in both directions, and `sort_nulls(Nulls::First)` puts them first.

| Engine | `Collation::CaseInsensitive`, the default | `Collation::Binary` |
|---|---|---|
| PostgreSQL | The database's collation | `"C"` |
| MySQL and MariaDB | The database's collation | `utf8mb4_bin` |
| SQLite | `NOCASE`, which folds ASCII letters alone | The column's collation |

A cursor-paginated table orders by its columns alone, in each column's own collation on every engine, since its cursor compares the stored values. It can't sort by a column that may be null, and the panel refuses to boot with one sortable.

This `OrderResource` sorts the order number by its characters, and puts the orders without a shipment time first:

::include[../../../rust/examples/shop/docs/reference/src/databases.rs#reference/databases/2]{meta='title="src/admin/resources/orders.rs"'}

The number sorts in binary order, and its search keeps case, since the column turns folding off. Sorting by the shipment time lists the unshipped orders first, in both directions.

An index holds the rows without a value at the end where its engine sorts them: PostgreSQL puts them last going up and first going down, and the other engines the other way round. A sort that wants them there orders by the column alone. One that wants them at the other end orders first by whether the value is missing, on every engine. These index parts hold each sort of a nullable column:

| Sort | PostgreSQL | MySQL and SQLite | MariaDB |
|---|---|---|---|
| Descending, nulls last | `(shipped_at is null), shipped_at desc` | `shipped_at desc` | `shipped_at desc` |
| Ascending, nulls last | `shipped_at` | `(shipped_at is null), shipped_at` | None, since it indexes no expression |
| Ascending, nulls first | `(shipped_at is null) desc, shipped_at` | `shipped_at` | `shipped_at` |
| Descending, nulls first | `shipped_at desc` | `(shipped_at is null) desc, shipped_at desc` | None |

End the index with the key in the direction of the last level. MySQL, MariaDB and SQLite end every index with the key already, going up, which serves a last level that goes up too. An index also serves the reverse of the order that it holds.

## Concurrent saves

When the Edit form sends a version, the save reads the record again in a transaction, checks its authorization and the version, and writes nothing when another save changed it. The panel then redirects back with a `conflict` flash, which holds the stored values that the user may see and their version. [Handle concurrent edits](../../resources/lifecycle-hooks.md#stale-saves) shows the form's side.

PostgreSQL, MySQL and MariaDB lock the record's row with `FOR UPDATE`. SQLite starts each transaction with `BEGIN IMMEDIATE`, which takes the write lock, so the second save waits for the first before it reads. An action that requires the record's version checks it the same way. Keep a rule over several records, such as a unique order number, in a database constraint.

## Tests on each engine

Run your feature tests on the engine that you deploy: a test on SQLite in memory exercises no PostgreSQL extension and no MySQL collation. Commit full-text fixtures before you search them on InnoDB, and include accented terms and tied sort values, so the tests go through the engine's own comparisons. [Test the stale submission](../../test-and-deploy/test-resources.md#catch-a-stale-save) too.

To run Shop's and The Forge's tests on another engine, build them with its feature and set `DATABASE_URL`, as `cargo test -p halogen-shop --no-default-features --features mysql` in `rust/`. A server database needs a user that can create the tests' databases.

## See also

- How-to: [Develop and check a contribution](../../shared/contributing.md#develop)
- How-to: [Search a table](../../tables/search.md)
- Reference: [Query strings and saved-view state](../../shared/records.md#query)
- Explanation: [Where a panel spends its time](../../test-and-deploy/performance.md#where-the-time-goes)
