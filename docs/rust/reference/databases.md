---
title: Database compatibility and behavior
description: Compare supported database drivers, search semantics, ordering and concurrent writes.
type: reference
related:
  - reference/index
  - concepts/type-safety
  - concepts/writes
prerequisites:
  - concepts/schema-and-renderers
---

Shop runs the same resources on four database engines. Your application picks the driver, and `DATABASE_URL` names the engine. Search, ordering and write locks differ from one engine to the next, as this page lists.

## Supported engines

Halogen names no driver. Your application enables Laravel for Rust's driver feature, and Halogen reads the connection's engine when it builds a query. Shop uses PostgreSQL by default and offers `mysql` and `sqlite` features. One driver serves MySQL and MariaDB: the `mariadb://` scheme picks MariaDB's dialect.

| Engine | Versions exercised in CI | Laravel for Rust feature | Example connection |
|---|---|---|---|
| PostgreSQL | 15 and 19 | `database-postgres` | `postgres://shop@localhost/shop` |
| MySQL | 8.4 and 9.7 | `database-mysql` | `mysql://shop@localhost/shop` |
| MariaDB | 10.11 and 12.3 | `database-mysql` | `mariadb://shop@localhost/shop` |
| SQLite | Bundled SQLite | `database-sqlite` | `sqlite://storage/app/database.sqlite?mode=rwc&journal_mode=wal` |

## What each engine needs

### PostgreSQL

A search that folds accents needs the `unaccent` extension. Shop's migration imports `Driver` and `Transaction` from `laravel::db` and checks the transaction's driver, so it runs on all four engines.

::include[../../../rust/examples/shop/docs/reference/src/databases.rs#reference/databases/1]{meta='title="database/migrations/000002_create_unaccent_extension.rs"'}

For trigram search, install `pg_trgm` and define the immutable wrapper `immutable_unaccent(text)`. Index the expression that the query uses, `immutable_unaccent(column)`, with a GIN index. For full-text search, match the index's text search configuration to the table's language.

### MySQL and MariaDB

Use `utf8mb4` for searchable text. Build the `FULLTEXT` index over the searchable columns in their declaration order. InnoDB indexes committed rows alone, so a test that inserts and searches in one transaction can miss its own records.

Laravel for Rust keeps the statements that a connection prepared, and runs them again. MariaDB 10.11, 11.8 and 12.3 run such a statement again with another plan once a statement of another shape has read the same table, and the plan can leave out the index that covered the first run. At a million posts, the posts list's count scanned the whole table, and the keys of the sort by author read each post's row: the list took 289 ms instead of 93.5 ms at the median, and the sort 1.93 s instead of 627 ms. MySQL 9.7 keeps the first run's plan. Where a list is slower on MariaDB than its queries' plans account for, add `statement_cache_capacity=0` to `DATABASE_URL`, and each statement is prepared again for each run.

### SQLite

Use write-ahead logging, so reads go on during a write. For [full-text search](../tables/search.md#fulltext), keep an FTS5 table named `{table}_fts`. Give it the `unicode61` tokenizer with diacritic removal, so a search matches across accents.

## Search

A table searches with `SearchMode::Contains` unless you [choose another mode](../tables/search.md#choose-a-search-mode), whatever its row count. A substring search reads `%` and `_` in the term as literal characters. For identifiers, `without_search_folding()` keeps case and accents, and the term still matches part of a value.

| Engine | Default substring comparison | With `without_search_folding()` |
|---|---|---|
| PostgreSQL | `ILIKE` over `unaccent` of both operands | `LIKE` |
| MySQL | `LIKE` in `utf8mb4_0900_ai_ci` | `LIKE` in `utf8mb4_bin` |
| MariaDB | `LIKE` in `utf8mb4_uca1400_ai_ci` | `LIKE` in `utf8mb4_bin` |
| SQLite | `LIKE`, which folds the case of ASCII letters alone | `instr(column, term) > 0` |

| Mode | How it finds matches |
|---|---|
| `Contains` | The substring comparison above. |
| `Trigram` | The indexed `immutable_unaccent(column)` expression on PostgreSQL, and the substring comparison elsewhere. |
| `FullText` | PostgreSQL's `websearch_to_tsquery`, boolean `MATCH … AGAINST` on MySQL and MariaDB, or SQLite's FTS5. Without a sort of the user's, results follow relevance. |
| `Engine` | The model's search engine, with Halogen's `search` feature. The list keeps to the first 1,000 keys it returns. |

A full-text table can't use `cursor_paginate()`, since the relevance order has no column for the cursor to follow. The panel refuses to boot with both.

## Sorting

Text sorts by its own collation, apart from search folding. Missing values sort last in both directions, and `sort_nulls(Nulls::First)` puts them first.

| Engine | `Collation::CaseInsensitive`, the default | `Collation::Binary` |
|---|---|---|
| PostgreSQL | The database's collation | `"C"` |
| MySQL and MariaDB | The database's collation | `utf8mb4_bin` |
| SQLite | `NOCASE`, which folds ASCII letters alone | The column's collation |

A cursor-paginated table keeps the database's collation on SQLite too, since its cursor compares in it.

This `OrderResource` requires the number on its form. Its table imports `Collation` and `Nulls` to set the two rules apart.

::include[../../../rust/examples/shop/docs/reference/src/databases.rs#reference/databases/2]{meta='title="src/admin/resources/orders.rs"'}

The number sorts in binary order, and its search keeps case, since the column turns folding off. The shipment time sorts unshipped orders first.

An index holds nulls at the end where its engine sorts them: PostgreSQL puts them last going up and first going down, and the other engines the other way round. A sort that wants them there orders by the column alone. One that wants them at the other end orders first by whether the value is missing. These index parts hold each sort of a nullable column.

| Sort | PostgreSQL | MySQL and SQLite | MariaDB |
|---|---|---|---|
| Descending, nulls last | `(shipped_at is null), shipped_at desc` | `shipped_at desc` | `shipped_at desc` |
| Ascending, nulls last | `shipped_at` | `(shipped_at is null), shipped_at` | None, since it indexes no expression |
| Ascending, nulls first | `(shipped_at is null) desc, shipped_at` | `shipped_at` | `shipped_at` |
| Descending, nulls first | `shipped_at desc` | `(shipped_at is null) desc, shipped_at desc` | None |

End the index with the key in the direction of the last level. MySQL, MariaDB and SQLite end every index with the key already, going up, which serves a last level that goes up too. An index also serves the reverse of the order it holds.

## Concurrent saves

A versioned save checks the stored record inside the write's transaction. PostgreSQL, MySQL and MariaDB lock the row with `SELECT … FOR UPDATE`. SQLite takes the write lock as the transaction begins, so one save waits for the other before it reads.

The second save then reads the committed version and reports a conflict. [Test the stale submission](../testing/resources.md#catch-a-stale-save), and keep a rule over several records in a database constraint.

## Tests on each engine

Run The Forge's feature tests and HTTP cases on the driver you deploy, each run against a database of its own. Commit full-text fixtures before you search them on InnoDB. Include accented terms and tied sort values, so the tests go through the engine's own comparison rules.

## See also

- **How-to** [Deploy a panel](../deployment/deployment.md)
- **How-to** [Search a table](../tables/search.md)
- **Testing** [Set up tests](../testing/set-up.md)
- **Explanation** [Declarations, the schema and the renderer](../concepts/schema-and-renderers.md)
