---
title: Database compatibility and behavior
description: Choose a database driver and check how the engine handles substring search, full-text indexes, sorting and competing saves.
type: reference
related:
  - getting-started/compatibility
  - reference/optional-features
  - tables/search
  - tables/sort
  - resources/stale-saves
prerequisites:
  - concepts/schema-and-renderers
---

Shop runs the same orders resource on four database engines. Your application lists the [drivers](https://laravel.com/go/docs/0.x/database#drivers) in `laravel.Options.Drivers`, and Halogen reads the connection's dialect when it builds a query.

## Supported engines

The URL's scheme picks a registered driver. Use `mariadb://` for MariaDB, so the query uses its collation. A missing driver stops the application at boot.

| Engine | Driver in `bootstrap/app.go` | Example `DATABASE_URL` | Go CI |
|---|---|---|---|
| PostgreSQL | `postgres.Driver` | `postgres://shop@localhost/shop` | 15 and 19 |
| MySQL | `mysql.Driver` | `mysql://shop@localhost/shop` | 8.4 and 9.7 |
| MariaDB | `mysql.Driver` | `mariadb://shop@localhost/shop` | 10.11 and 12.3 |
| SQLite | `sqlite.Driver` | `sqlite:storage/database.sqlite` | In memory |

## What each engine needs

### PostgreSQL

Install `unaccent` in each database whose lists search text with accent folding. Shop imports `context` and `go.laravel.com/db` and registers this function as the migration's `Run`.

::include[../../../go/examples/shop/database/migrations/migrations.go#reference/databases/1]{meta='title="database/migrations/migrations.go"'}

For trigram search, install `pg_trgm` and define the immutable wrapper `immutable_unaccent(text)`. Index the expression that the query uses, `immutable_unaccent(column)`, with a GIN index and `gin_trgm_ops`. For full-text search, match the index's text search configuration to `Table.SearchLanguage`, which defaults to `english`.

A full-text index finds the words, but ranking a record parses its text again. `Table.SearchVector` reads the parsed words from the table's `search_vector` column, a stored generated `tsvector` over the columns that the list searches, with a GIN index. Leave the column out of the model. The Forge's [search migration](https://github.com/halogenhq/halogen/blob/main/go/examples/demo/database/migrations/search.go) sets up the trigram indexes and the vector.

### MySQL and MariaDB

Use `utf8mb4` for searchable text. Build a `FULLTEXT` index over the searchable text columns in declaration order. InnoDB indexes committed rows, so a test that inserts and searches in one transaction can miss its own records.

### SQLite

Laravel for Go's SQLite driver turns on write-ahead logging for file databases. For full-text search, create an FTS5 table named `{table}_fts` with the model's column names, whose `rowid` is the record's key. Keep the index up to date on insert, update and delete.

The Forge's FTS5 tokenizer is `unicode61 remove_diacritics 2`. An ordinary substring search uses SQLite's `LIKE`, which folds the case of ASCII letters alone.

## Search

`Table.SearchMode` takes a constant from `halogenhq.dev/halogen/schema`, as [Search a table](../tables/search.md#choose-a-search-mode) shows. A table uses `schema.SearchModeContains` unless set, whatever its row count. A substring search reads `%` and `_` in the term as literal characters.

| Engine | Default substring match | `TextColumn.WithoutSearchFolding()` |
|---|---|---|
| PostgreSQL | `ILIKE` with `unaccent` on both sides | `LIKE` |
| MySQL | `LIKE` with `utf8mb4_0900_ai_ci` | `LIKE` with `utf8mb4_bin` |
| MariaDB | `LIKE` with `utf8mb4_uca1400_ai_ci` | `LIKE` with `utf8mb4_bin` |
| SQLite | `LIKE` | `instr(column, term) > 0` |

For identifiers, `WithoutSearchFolding` keeps case and accents, and the term still matches part of a value. The boot refuses it on a numeric column.

| Mode | How the table finds records |
|---|---|
| `schema.SearchModeTrigram` | Uses the indexed expression on PostgreSQL for folded text. Other engines keep the substring match. |
| `schema.SearchModeFullText` | Uses PostgreSQL's web search, MySQL's or MariaDB's boolean search, or SQLite's FTS5. Without a sort of the user's, results follow relevance. |
| `schema.SearchModeEngine` | Asks the model's Laravel for Go search engine for keys, then keeps the list's query to the first 1,000 matches. |

A full-text table can't use `CursorPaginate()`, since the relevance order has no column for the cursor to follow.

## Sorting

Missing values sort last in either direction, and `SortNulls(table.NullsFirst)` puts them first. Text sorts by its own collation, apart from search folding.

| Engine | `table.CollationCaseInsensitive` (default) | `table.CollationBinary` |
|---|---|---|
| PostgreSQL | Database collation | `"C"` |
| MySQL and MariaDB | Database collation | `utf8mb4_bin` |
| SQLite | `NOCASE` for ASCII letters, column collation with cursor pagination | Column collation |

Pass `OrderTable` to the orders resource's `Table` method. Sorting by **Shipped at** keeps the unshipped orders at the top, and **Number** sorts in binary order.

::include[../../../go/examples/shop/docs/reference/databases/admin/orders.go#reference/databases/2]{meta='title="admin/orders.go"'}

An index holds missing values at the end where its engine sorts them: PostgreSQL puts them last going up and first going down, and the other engines the other way round. A sort that wants them there orders by the column alone. One that wants them at the other end says so with `nulls first` or `nulls last` on PostgreSQL and SQLite, and orders first by whether the value is missing on MySQL and MariaDB. These index parts hold each sort of a nullable column.

| Sort | PostgreSQL | MySQL | MariaDB and SQLite |
|---|---|---|---|
| Descending, nulls last | `shipped_at desc nulls last` | `shipped_at desc` | `shipped_at desc` |
| Ascending, nulls last | `shipped_at` | `(shipped_at is null), shipped_at` | SQLite reads `shipped_at` when it's the first level. MariaDB has none, since it indexes no expression |
| Ascending, nulls first | `shipped_at nulls first` | `shipped_at` | `shipped_at` |
| Descending, nulls first | `shipped_at desc` | `(shipped_at is null) desc, shipped_at desc` | SQLite reads `shipped_at desc` when it's the first level. MariaDB has none |

End the index with the key in the direction of the last level. MySQL, MariaDB and SQLite already end every index with the key, going up, which serves a last level that goes up too. An index also serves the reverse of the order it holds.

A cursor needs a value for each sort key, so keep numbered pagination for a sortable nullable column such as `ShippedAt`.

## Concurrent saves

When the Edit form sends a version, the resource reads the record again in a transaction and checks its authorization and the version. When another save changed it, the panel redirects back with a `conflict` flash, which holds the stored values that the user may see and their version, and the save writes nothing. [Handle concurrent edits](../resources/stale-saves.md) shows the form's side.

PostgreSQL, MySQL and MariaDB lock the selected row with `FOR UPDATE`. SQLite runs one writer at a time, and its driver starts write transactions in immediate mode. An action that requires a version checks it in a transaction too. Keep a rule that involves other records, such as a unique order number, in a database constraint.

## Tests on each engine

Run `go test ./...` in `go/examples/shop` for the stores' smoke cases and the samples, and in `go/examples/demo` for The Forge's feature tests and HTTP cases. Set `DATABASE_URL` for each application. For a server database, use a test database of its own and a user that can create the numbered copies that the tests use.

The orders example checks both sort directions and searches for order `10263`. Run it on the engine you deploy: an in-memory SQLite test exercises no PostgreSQL extension or MySQL collation.

## See also

- How-to: [Develop and check this edition](contributing.md)
- Reference: [Query strings and saved-view state](../../shared/query.md)
- Explanation: [How a panel handles a request](../concepts/request-lifecycle.md)
