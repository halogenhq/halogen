---
title: Database compatibility and behavior
description: Choose a database driver, and check how each engine handles substring search, full-text indexes, sorting and competing saves.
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

Shop runs the same orders resource on four database engines. Your application lists the [drivers](https://laravel.com/go/docs/0.x/database#drivers) in `laravel.Options.Drivers`, `DATABASE_URL` names the engine, and Halogen reads the connection's dialect when it builds a query. Search, sorting and write locks differ between engines, as this page lists.

## Supported engines

Halogen names no driver. Shop's `bootstrap/app.go` lists all three, and the URL's scheme picks one. One driver serves MySQL and MariaDB, and the `mariadb://` scheme gives MariaDB's dialect. A scheme that no listed driver handles stops the application at startup.

| Engine | Versions in CI | Driver in `bootstrap/app.go` | Example `DATABASE_URL` |
|---|---|---|---|
| PostgreSQL | 15 and 19 | `postgres.Driver` | `postgres://shop@localhost/shop` |
| MySQL | 8.4 and 9.7 | `mysql.Driver` | `mysql://shop@localhost/shop` |
| MariaDB | 10.11 and 12.3 | `mysql.Driver` | `mariadb://shop@localhost/shop` |
| SQLite | The driver's own, in memory | `sqlite.Driver` | `sqlite:storage/database.sqlite` |

A pull request runs the module, Shop and The Forge on SQLite, and The Forge and Shop's smoke cases on PostgreSQL 19. The nightly round adds The Forge, Shop's smoke cases and the Redirects plugin on PostgreSQL 15 and on each version of MySQL and MariaDB.

## What each engine needs

### PostgreSQL

A search that folds accents needs the `unaccent` extension. Shop's migration creates it on PostgreSQL alone, so it runs on all four engines:

::include[../../../go/examples/shop/database/migrations/migrations.go#reference/databases/1]{meta='title="database/migrations/migrations.go"'}

A trigram search needs `pg_trgm` and `immutable_unaccent(text)`, `unaccent` wrapped in a function marked immutable, which an index may call. Index `immutable_unaccent(column)` with GIN and `gin_trgm_ops`.

A full-text search reads its text search configuration from `Table.SearchLanguage`, `english` unless set, so match the index's configuration to it. Ranking a record parses its text again, unless the table reads the parsed words with `SearchVector`: a stored generated `tsvector` column named `search_vector` over the searched columns, with a GIN index, which the model leaves out. The Forge's [search migration](https://github.com/halogenhq/halogen/blob/main/go/examples/demo/database/migrations/search.go) sets up the trigram indexes and the vector.

### MySQL and MariaDB

Use `utf8mb4` for searchable text. Build the `FULLTEXT` index over the searchable columns in their declaration order. A term with no word that InnoDB indexes, such as a short word, matches by substring instead. InnoDB indexes committed rows alone, so a test that inserts and searches in one transaction can miss its own records.

### SQLite

Laravel Go's driver turns on write-ahead logging for a file database, so reads go on during a write. A [full-text search](../../tables/search.md#fulltext) reads an FTS5 table named `{table}_fts`, with the model's column names, whose `rowid` is the record's key. Give it the `unicode61` tokenizer with `remove_diacritics 2`, so a search matches across accents, and keep it in step with the table on each write.

## Search

`Table.SearchMode` takes a constant of `halogenhq.dev/halogen/schema`, and a table searches with `schema.SearchModeContains` unless you [choose another mode](../../tables/search.md#choose-a-search-mode), whatever its row count. A substring search reads `%` and `_` in the term as literal characters. For identifiers, `TextColumn.WithoutSearchFolding` keeps case and accents, and the term still matches part of a value. A column that isn't text keeps the panel from booting with it.

| Engine | Default substring match | With `WithoutSearchFolding()` |
|---|---|---|
| PostgreSQL | `ILIKE` with `unaccent` on both sides | `LIKE` |
| MySQL | `LIKE` in `utf8mb4_0900_ai_ci` | `LIKE` in `utf8mb4_bin` |
| MariaDB | `LIKE` in `utf8mb4_uca1400_ai_ci` | `LIKE` in `utf8mb4_bin` |
| SQLite | `LIKE`, which folds the case of ASCII letters alone | `instr(column, term) > 0` |

| Mode | How the table finds records |
|---|---|
| `schema.SearchModeContains` | The substring match above |
| `schema.SearchModeTrigram` | The indexed `immutable_unaccent(column)` on PostgreSQL for folded text, and the substring match elsewhere |
| `schema.SearchModeFullText` | `websearch_to_tsquery` on PostgreSQL, boolean `MATCH … AGAINST` on MySQL and MariaDB, and the FTS5 table on SQLite. Without a sort of the user's, the most relevant records come first |
| `schema.SearchModeEngine` | The model's Laravel Go search engine. The list keeps to the first 1,000 keys that it returns |

A full-text table can't use `CursorPaginate()`, since the relevance order has no column for a cursor to follow, and the panel refuses to boot with both.

## Sorting

Text sorts in its own collation, apart from search folding. Records without a value sort last in both directions, and `SortNulls(table.NullsFirst)` puts them first.

| Engine | `table.CollationCaseInsensitive`, the default | `table.CollationBinary` |
|---|---|---|
| PostgreSQL | The database's collation | `"C"` |
| MySQL and MariaDB | The database's collation | `utf8mb4_bin` |
| SQLite | `NOCASE`, which folds ASCII letters alone | The column's collation |

`SortCollation` on a column that isn't text keeps the panel from booting. A cursor-paginated table orders by its columns alone, in each column's own collation on every engine, since its cursor compares the stored values. It can't sort by a column that may hold `NULL`, and the panel refuses to boot with one sortable.

`OrderTable` sorts the order number by its characters, and puts the orders without a shipment time first. Pass it to the orders resource's `Table`:

::include[../../../go/examples/shop/docs/reference/databases/admin/orders.go#reference/databases/2]{meta='title="admin/orders.go"'}

The number sorts in binary order, and its search keeps case, since the column turns folding off. Sorting by **Shipped at** lists the unshipped orders first, in both directions.

An index holds the rows without a value at the end where its engine sorts them: PostgreSQL puts them last going up and first going down, and the other engines the other way round. A sort that wants them there orders by the column alone. One that wants them at the other end says `nulls first` or `nulls last` on PostgreSQL and SQLite, and orders first by whether the value is missing on MySQL and MariaDB. These index parts hold each sort of a nullable column:

| Sort | PostgreSQL | MySQL | MariaDB and SQLite |
|---|---|---|---|
| Descending, nulls last | `shipped_at desc nulls last` | `shipped_at desc` | `shipped_at desc` |
| Ascending, nulls last | `shipped_at` | `(shipped_at is null), shipped_at` | SQLite reads `shipped_at` when it's the first level. MariaDB has none, since it indexes no expression |
| Ascending, nulls first | `shipped_at nulls first` | `shipped_at` | `shipped_at` |
| Descending, nulls first | `shipped_at desc` | `(shipped_at is null) desc, shipped_at desc` | SQLite reads `shipped_at desc` when it's the first level. MariaDB has none |

End the index with the key in the direction of the last level. MySQL, MariaDB and SQLite end every index with the key already, going up, which serves a last level that goes up too. An index also serves the reverse of the order that it holds.

## Concurrent saves

When the Edit form sends a version, the save reads the record again in a transaction, checks its authorization and the version, and writes nothing when another save changed it. The panel then redirects back with a `conflict` flash, which holds the stored values that the user may see and their version. [Handle concurrent edits](../../resources/lifecycle-hooks.md#stale-saves) shows the form's side.

PostgreSQL, MySQL and MariaDB lock the record's row with `FOR UPDATE`. Laravel Go's SQLite driver starts each transaction with the write lock, so the second save waits for the first before it reads. An action that requires the record's version checks it the same way. Keep a rule over several records, such as a unique order number, in a database constraint.

## Tests on each engine

Run your feature tests on the engine that you deploy: a test on SQLite in memory exercises no PostgreSQL extension and no MySQL collation. Commit full-text fixtures before you search them on InnoDB, and include accented terms and tied sort values, so the tests go through the engine's own comparisons. Shop's test of the orders example sorts by shipment time both ways and searches for order `10263`.

To run Shop's and The Forge's tests on another engine, set `DATABASE_URL` and run `go test ./...` in `go/examples/shop` or `go/examples/demo`. On a server database, each test binary claims a numbered copy beside the one that `DATABASE_URL` names, so its user needs permission to create databases.

## See also

- How-to: [Develop and check a contribution](../../shared/contributing.md#develop)
- How-to: [Search a table](../../tables/search.md)
- Reference: [Query strings and saved-view state](../../shared/records.md#query)
- Explanation: [Where a panel spends its time](../../test-and-deploy/performance.md#where-the-time-goes)
