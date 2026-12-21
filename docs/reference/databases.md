---
title: Databases
description: Compare drivers, database versions in CI, search indexes, text collations, null ordering and write locks.
type: reference
related:
  - reference/configuration
  - tables/search
  - resources/lifecycle-hooks
  - test-and-deploy/performance
---

Your application :rust[enables a `laravel-rust` driver feature]:go[lists drivers from `go.laravel.com/db` in `laravel.Options.Drivers`]. Halogen uses the connection's dialect.

| Engine | Versions in CI | :rust[Feature]:go[Driver] | `DATABASE_URL` |
|---|---|---|---|
| PostgreSQL | 15, 19 | :rust[`database-postgres`]:go[`go.laravel.com/db/postgres` → `postgres.Driver`] | `postgres://shop@localhost/shop` |
| MySQL | 8.4, 9.7 | :rust[`database-mysql`]:go[`go.laravel.com/db/mysql` → `mysql.Driver`] | `mysql://shop@localhost/shop` |
| MariaDB | 10.11, 12.3 | :rust[`database-mysql`]:go[`go.laravel.com/db/mysql` → `mysql.Driver`] | `mariadb://shop@localhost/shop` |
| SQLite | Driver's version | :rust[`database-sqlite`]:go[`go.laravel.com/db/sqlite` → `sqlite.Driver`] | :rust[`sqlite://storage/app/database.sqlite?mode=rwc&journal_mode=wal`]:go[`sqlite:storage/database.sqlite`] |

## Search

[Choose the mode](../tables/search.md) with :rust[`search_mode`]:go[`SearchMode`]. Substrings treat `%` and `_` literally.

| Mode | Matching |
|---|---|
| :rust[`SearchMode::Contains`]:go[`schema.SearchModeContains`] | Substring (default) |
| :rust[`SearchMode::Trigram`]:go[`schema.SearchModeTrigram`] | Indexed folded text on PostgreSQL, substring elsewhere |
| :rust[`SearchMode::FullText`]:go[`schema.SearchModeFullText`] | Relevance unless explicitly sorted. Incompatible with :rust[`cursor_paginate`]:go[`CursorPaginate`]. |
| :rust[`SearchMode::Engine`]:go[`schema.SearchModeEngine`] | First 1,000 keys from :rust[`search_engine(Product::search)` with feature `search`]:go[a model in `laravel.Options.Searchable`] |

| Engine | Folded substring | :rust[`without_search_folding`]:go[`WithoutSearchFolding`] |
|---|---|---|
| PostgreSQL | `ILIKE` with `unaccent` | `LIKE` |
| MySQL | `utf8mb4_0900_ai_ci` | `utf8mb4_bin` |
| MariaDB | `utf8mb4_uca1400_ai_ci` | `utf8mb4_bin` |
| SQLite | `LIKE` (ASCII case only) | `instr(column, term) > 0` |

### PostgreSQL

Install `unaccent` for folded searches.

::include[../../rust/examples/shop/docs/reference/src/databases.rs#reference/databases/1]{meta='title="database/migrations/000002_create_unaccent_extension.rs"'}

::include[../../go/examples/shop/database/migrations/migrations.go#reference/databases/1]{meta='title="database/migrations/migrations.go"'}

Trigrams need `pg_trgm` and a GIN index on `immutable_unaccent(column)` with `gin_trgm_ops`. Define the immutable wrapper in the migration.

Full text uses `websearch_to_tsquery`. Match :rust[`search_language`]:go[`SearchLanguage`] (default `english`) to the index. With :rust[`search_vector`]:go[`SearchVector`], store a generated `search_vector` column of type `tsvector` and index it with GIN.

### MySQL and MariaDB

Use `utf8mb4` and a `FULLTEXT` index in search column order. Boolean `MATCH … AGAINST` falls back to substring matching for terms without indexable words. Commit InnoDB fixtures before searching.

:::rust
If MariaDB loses a query plan on statement reuse, compare with `statement_cache_capacity=0` in `DATABASE_URL`.
:::

### SQLite

Synchronize an FTS5 table named `{table}_fts` on writes. Match column names and set `rowid` to the primary key. Use `unicode61 remove_diacritics 2` for accent folding.

## Sorting

:rust[`sort_collation`]:go[`SortCollation`] controls text order independently of search.

| Engine | :rust[`Collation::CaseInsensitive`]:go[`table.CollationCaseInsensitive`] (default) | :rust[`Collation::Binary`]:go[`table.CollationBinary`] |
|---|---|---|
| PostgreSQL | Database | `"C"` |
| MySQL and MariaDB | Database | `utf8mb4_bin` |
| SQLite | `NOCASE` | Column |

Nulls sort last in both directions unless you set :rust[`sort_nulls(Nulls::First)`]:go[`SortNulls(table.NullsFirst)`]. Cursor pages require non-null sort columns and use their stored collations.

::include[../../rust/examples/shop/docs/reference/src/databases.rs#reference/databases/2]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/reference/databases/admin/orders.go#reference/databases/2]{meta='title="admin/orders.go"'}

### Index a nullable shipment time

Let `s` stand for `shipped_at` and `n` for `(shipped_at is null)`. End the index with the key in the final sort direction.

| Order | PostgreSQL | MySQL | MariaDB | SQLite |
|---|---|---|---|---|
| Descending, nulls last | :rust[`n, s desc`]:go[`s desc nulls last`] | `s desc` | `s desc` | `s desc` |
| Ascending, nulls last | `s` | `n, s` | No expression index | :rust[`n, s`]:go[`s` at first level] |
| Ascending, nulls first | :rust[`n desc, s`]:go[`s nulls first`] | `s` | `s` | `s` |
| Descending, nulls first | `s desc` | `n desc, s desc` | No expression index | :rust[`n desc, s desc`]:go[`s desc` at first level] |

## Concurrent saves

Versioned saves recheck the locked record. Server engines use `FOR UPDATE`. SQLite takes the write lock at transaction start. A stale Edit returns a [conflict](../resources/lifecycle-hooks.md#stale-saves). Enforce cross-record uniqueness in the database.
