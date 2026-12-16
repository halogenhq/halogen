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

Choose the driver in your application and match `DATABASE_URL` to it. The same resource can run on all four engines, with differences in search, ordering and write locks.

## Supported engines

Halogen enables Laravel for Rust's database support. The application enables a driver feature. Shop uses PostgreSQL by default and offers `mysql` and `sqlite` features. Use the MariaDB URL scheme to select its dialect on the MySQL driver.

| Engine | Versions exercised in CI | Laravel for Rust feature | Example connection |
|---|---|---|---|
| PostgreSQL | 15, 18 and 19 | `database-postgres` | `postgres://shop@localhost/shop` |
| MySQL | 8.4 and 9.7 | `database-mysql` | `mysql://shop@localhost/shop` |
| MariaDB | 10.11 and 12.3 | `database-mysql` | `mariadb://shop@localhost/shop` |
| SQLite | Bundled SQLite | `database-sqlite` | `sqlite://storage/app/database.sqlite?mode=rwc&journal_mode=wal` |

## What each engine needs

### PostgreSQL

Folded substring search needs `unaccent`. Import `Driver` and `Transaction` from `laravel::db`. The migration checks the transaction's driver so it can run on all four engines.

::include[../../../rust/examples/shop/docs/reference/src/databases.rs#reference/databases/1]{meta='title="database/migrations/000002_create_unaccent_extension.rs"'}

For trigram search, install `pg_trgm`, supply the immutable wrapper `immutable_unaccent(text)` and create a GIN index on the same expression the query uses. For full text, match the index's text search configuration to the table's language.

### MySQL and MariaDB

Use `utf8mb4` for searchable text. Build the full-text index over the searchable columns in declaration order. InnoDB full-text search needs committed rows.

### SQLite

Use write-ahead logging for reads during writes. For [full-text search](../tables/search.md#fulltext), maintain an FTS5 table named `{table}_fts`. Configure the `unicode61` tokenizer with diacritic removal for accent matching.

## Search

`Contains` remains the default at every table size. For case-sensitive identifiers, use `without_search_folding()`. A term can still match part of an identifier. The query treats wildcard characters in the search term literally.

| Engine | Default substring comparison | Without folding |
|---|---|---|
| PostgreSQL | `ILIKE` with `unaccent` on both operands | `LIKE` |
| MySQL | `LIKE` with `utf8mb4_0900_ai_ci` | `utf8mb4_bin` |
| MariaDB | `LIKE` with `utf8mb4_uca1400_ai_ci` | `utf8mb4_bin` |
| SQLite | `LIKE` folds ASCII case only | `instr(column, term) > 0` |

| Mode | How it finds matches |
|---|---|
| `Contains` | Uses the substring comparison above. |
| `Trigram` | Uses the indexed `immutable_unaccent(column)` expression on PostgreSQL and substring matching elsewhere. |
| `FullText` | Uses PostgreSQL's `websearch_to_tsquery`, boolean `MATCH … AGAINST` on MySQL and MariaDB, or SQLite FTS5. |
| `Engine` | Uses the model's search engine with Halogen's `search` feature. |

## Sorting

Text ordering has its own collation. Nulls sort last in both directions by default.

| Engine | Default `Collation::CaseInsensitive` | `Collation::Binary` |
|---|---|---|
| PostgreSQL | Database collation | `"C"` |
| MySQL and MariaDB | Database collation | `utf8mb4_bin` |
| SQLite | `NOCASE` for ASCII letters | Column collation |

This `OrderResource` requires the number on its form. Its table imports `Collation` and `Nulls` to set two independent ordering rules.

::include[../../../rust/examples/shop/docs/reference/src/databases.rs#reference/databases/2]{meta='title="src/admin/resources/orders.rs"'}

Sorting by number uses binary order. Searching the number also preserves case because the column disables folding. Sorting by shipment time puts unshipped orders first.

An index holds nulls at the end where its engine sorts them: PostgreSQL puts them last going up and first going down, and the other engines the other way round. A sort that wants them there orders by the column alone. One that wants them at the other end orders first by whether the value is missing. These index parts hold each sort of a nullable column.

| Sort | PostgreSQL | MySQL and SQLite | MariaDB |
|---|---|---|---|
| Descending, nulls last | `(shipped_at is null), shipped_at desc` | `shipped_at desc` | `shipped_at desc` |
| Ascending, nulls last | `shipped_at` | `(shipped_at is null), shipped_at` | None, since it indexes no expression |
| Ascending, nulls first | `(shipped_at is null) desc, shipped_at` | `shipped_at` | `shipped_at` |
| Descending, nulls first | `shipped_at desc` | `(shipped_at is null) desc, shipped_at desc` | None |

End the index with the key in the direction of the last level. MySQL, MariaDB and SQLite end every index with the key already, going up, which serves a last level that goes up too. An index also serves the reverse of the order it holds.

## Concurrent saves

A versioned save checks the stored record inside the write transaction. PostgreSQL, MySQL and MariaDB lock the row with `SELECT … FOR UPDATE`. SQLite takes the write lock as the transaction begins, so one save waits for the other before it reads.

A competing save can then see the committed version and report a conflict. [Test the stale submission](../testing/resources.md#catch-a-stale-save) and use database constraints for rules involving multiple records.

## Tests on each engine

Run The Forge's feature tests and HTTP cases with the driver you deploy. Point each run at a dedicated test database. Commit full-text fixtures before searching on InnoDB. Include accented terms and tied sort values so the tests exercise the engine's actual comparison rules.

## See also

- **How-to** [Deploy a panel](../deployment/deployment.md)
- **Testing** [Set up tests](../testing/set-up.md)
- **Explanation** [Declarations, the schema and the renderer](../concepts/schema-and-renderers.md)
