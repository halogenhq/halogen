---
title: Databases
description: Look up how the panel searches, sorts and saves on PostgreSQL, MySQL, MariaDB and SQLite.
type: reference
related:
  - reference/configuration
  - tables/searching
  - tables/sorting-and-pagination
  - production/performance
  - production/health-checks
---

## Introduction

A panel works with PostgreSQL, MySQL, MariaDB and SQLite. You don't tell Halogen which one you use, because it follows your application's connection.

Most of the time you don't need this page. It helps when a search finds something on one database and not on another, or when a large table needs an index.

## Choosing a driver

::::rust
Turn on the feature of your database for `laravel-rust`, and set `DATABASE_URL` to match:

| Database | Feature | Example of `DATABASE_URL` | Tested with |
|---|---|---|---|
| PostgreSQL | `database-postgres` | `postgres://shop@localhost/shop` | 15 and 19 |
| MySQL | `database-mysql` | `mysql://shop@localhost/shop` | 8.4 and 9.7 |
| MariaDB | `database-mysql` | `mariadb://shop@localhost/shop` | 10.11 and 12.3 |
| SQLite | `database-sqlite` | `sqlite://storage/app/database.sqlite?mode=rwc&journal_mode=wal` | The driver's own version |
::::

::::go
List the driver of your database in `Drivers`, in your `laravel.Options`, and set `DATABASE_URL` to match:

| Database | Driver | Example of `DATABASE_URL` | Tested with |
|---|---|---|---|
| PostgreSQL | `postgres.Driver` | `postgres://shop@localhost/shop` | 15 and 19 |
| MySQL | `mysql.Driver` | `mysql://shop@localhost/shop` | 8.4 and 9.7 |
| MariaDB | `mysql.Driver` | `mariadb://shop@localhost/shop` | 10.11 and 12.3 |
| SQLite | `sqlite.Driver` | `sqlite:storage/database.sqlite` | The driver's own version |

Each driver is in a package of that name under `go.laravel.com/db`.
::::

::::php
Set `DB_CONNECTION` in your `.env` file, with the [other settings](https://laravel.com/docs/13.x/database) of your connection:

| Database | `DB_CONNECTION` | PHP extension | Tested with |
|---|---|---|---|
| PostgreSQL | `pgsql` | `pdo_pgsql` | 15 and 19 |
| MySQL | `mysql` | `pdo_mysql` | 8.4 and 9.7 |
| MariaDB | `mariadb` | `pdo_mysql` | 10.11 and 12.3 |
| SQLite | `sqlite` | `pdo_sqlite` | The extension's own version |

Halogen recognizes a MariaDB server behind the `mysql` connection as well.
::::

## Searching

By default, a [search](../tables/searching.md) of a text column finds the typed text anywhere in a value. Capital letters and accents don't matter, except where this table says so:

:::rust
| Database | How it compares | With `without_search_folding` |
|---|---|---|
| PostgreSQL | `ILIKE` with `unaccent` | `LIKE` |
| MySQL | `LIKE` in the `utf8mb4_0900_ai_ci` collation | `LIKE` in `utf8mb4_bin` |
| MariaDB | `LIKE` in the `utf8mb4_uca1400_ai_ci` collation | `LIKE` in `utf8mb4_bin` |
| SQLite | `LIKE`, which ignores the case of A to Z only and tells accents apart | `instr` |
:::

:::go
| Database | How it compares | With `WithoutSearchFolding` |
|---|---|---|
| PostgreSQL | `ILIKE` with `unaccent` | `LIKE` |
| MySQL | `LIKE` in the `utf8mb4_0900_ai_ci` collation | `LIKE` in `utf8mb4_bin` |
| MariaDB | `LIKE` in the `utf8mb4_uca1400_ai_ci` collation | `LIKE` in `utf8mb4_bin` |
| SQLite | `LIKE`, which ignores the case of A to Z only and tells accents apart | `instr` |
:::

:::php
| Database | How it compares |
|---|---|
| PostgreSQL | `ILIKE` with `unaccent` |
| MySQL | `LIKE` in the `utf8mb4_0900_ai_ci` collation |
| MariaDB | `LIKE` in the `utf8mb4_uca1400_ai_ci` collation |
| SQLite | `LIKE` on what the function `halogen_fold` makes of the value |

Halogen writes `halogen_fold` in PHP and adds it to the connection. It lowers every letter and takes the accents off, and reads `ß` as `ss`.
:::

MySQL and MariaDB compare one letter with one letter. A search for `strasse` therefore doesn't find `Straße` there, whatever the collation of your column.

The characters `%` and `_` have no special meaning. A search for `10%` finds exactly that text.

:::rust
A column that isn't text, such as a number, has to equal the word. A search for `10` finds an order with 10 items, but not one with 100.
:::

:::go
A search also looks inside the text of a number, so `10` finds 100 as well. With a full-text search, the number has to be equal.
:::

:::php
A search also looks inside the text of a number, so `10` finds 100 as well.
:::

### Turning on accents in PostgreSQL

PostgreSQL needs its `unaccent` extension, even if none of your data has accents. Add it in a migration:

::include[../../rust/examples/shop/docs/reference/src/databases.rs#reference/databases/1]{meta='title="database/migrations/000002_create_unaccent_extension.rs"'}

::include[../../go/examples/shop/database/migrations/migrations.go#reference/databases/1]{meta='title="database/migrations/migrations.go"'}

::include[../../php/examples/shop/docs/database/samples/2026_12_24_000001_enable_unaccent.php#reference/databases/1]{meta='title="database/migrations/2026_12_24_000001_enable_unaccent.php"'}

### Searching with an index

The :rust[`search_mode`]:go[`SearchMode`]:php[`searchMode`] method chooses a search that can use an index. Each mode works differently on each database:

| Mode | PostgreSQL | MySQL and MariaDB | SQLite |
|---|---|---|---|
| :rust[`Contains`]:go[`SearchModeContains`]:php[`Contains`] | Reads every row | Reads every row | Reads every row |
| :rust[`Trigram`]:go[`SearchModeTrigram`]:php[`Trigram`] | A `pg_trgm` index | Works like the first mode | Works like the first mode |
| :rust[`FullText`]:go[`SearchModeFullText`]:php[`FullText`] | A GIN index | A `FULLTEXT` index | :rust[An FTS5 table]:go[An FTS5 table]:php[Works like the first mode] |
| :rust[`Engine`]:go[`SearchModeEngine`]:php[`Engine`] | Your search engine | Your search engine | Your search engine |

[Searching large tables](../tables/searching.md#searching-large-tables) explains when to use each and shows the migrations.

A full-text search shows the best matches first, unless the user sorts the list. It therefore can't use [cursor pagination](../tables/sorting-and-pagination.md#keep-a-cursor-stable).

Your search engine gives the first 1,000 matches. :rust[To use it, turn on the `search` feature and call `search_engine(Product::search)` on the table, which also sets the mode.]:go[To use it, list the model in `Searchable`, in your `laravel.Options`.]:php[To use it, pass a function that returns the keys of the matches to `searchEngine`, which also sets the mode.] See [using a search engine](../tables/searching.md#engine).

These details matter when you write a migration yourself:

- **Trigram.** Index `immutable_unaccent(column)` with `gin_trgm_ops`. You define this function in the same migration, because PostgreSQL can't index `unaccent` itself.
- **Full text on PostgreSQL.** The index must use the language of :rust[`search_language`]:go[`SearchLanguage`]:php[`searchLanguage`], which is `english` by default. For :rust[`search_vector`]:go[`SearchVector`]:php[`searchVector`], add a generated `tsvector` column:rust[ named `search_vector`]:go[ named `search_vector`] with a GIN index.:php[ Without it, none of the columns you search may be `null`.]
- **Full text on MySQL and MariaDB.** Use the `utf8mb4` character set, and list the columns in the order that your table searches them. A row can be found only after its transaction is complete, so a test has to save its records first. The index holds no short words, so Halogen looks for those anywhere in the text instead. A common word such as `the` is ignored when you search for other words too.
:rust[- **Full text on SQLite.** Name the FTS5 table after yours, with `_fts` at the end. Give it the same column names, and use your primary key as its `rowid`. Update it whenever a record changes. To ignore accents, create it with `unicode61 remove_diacritics 2`.]:go[- **Full text on SQLite.** Name the FTS5 table after yours, with `_fts` at the end. Give it the same column names, and use your primary key as its `rowid`. Update it whenever a record changes. To ignore accents, create it with `unicode61 remove_diacritics 2`.]

## Sorting text

By default, text sorts in the order of your database, which depends on its collation. Most of them sort capital and small letters together. SQLite does this for A to Z only.

::::rust
For a column that holds codes, you may tell them apart with `sort_collation`. This has no effect on the search. Each database uses these collations:

| Database | `Collation::CaseInsensitive`, the default | `Collation::Binary` |
|---|---|---|
| PostgreSQL | The database's own | `"C"` |
| MySQL and MariaDB | The database's own | `utf8mb4_bin` |
| SQLite | `NOCASE` | The column's own |

In this example, order numbers tell capital and small letters apart, both in a search and in a sort. When you sort by the shipping date, orders that haven't shipped come first:
::::

::::go
For a column that holds codes, you may tell them apart with `SortCollation`. This has no effect on the search. Each database uses these collations:

| Database | `table.CollationCaseInsensitive`, the default | `table.CollationBinary` |
|---|---|---|
| PostgreSQL | The database's own | `"C"` |
| MySQL and MariaDB | The database's own | `utf8mb4_bin` |
| SQLite | `NOCASE` | The column's own |

In this example, order numbers tell capital and small letters apart, both in a search and in a sort. When you sort by the shipping date, orders that haven't shipped come first:
::::

::include[../../rust/examples/shop/docs/reference/src/databases.rs#reference/databases/2]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/reference/databases/admin/orders.go#reference/databases/2]{meta='title="admin/orders.go"'}

:::php
To sort a column of codes by its exact letters, give it another collation in a migration, as in `$table->string('number')->collation('utf8mb4_bin')` on MySQL. SQLite keeps `NOCASE` whatever the column says.
:::

With [cursor pagination](../tables/sorting-and-pagination.md#keep-a-cursor-stable), text always sorts in the column's own collation.

## Sorting empty values

Databases disagree about where `null` goes. Halogen puts it last in both directions:rust[, unless you choose `sort_nulls(Nulls::First)`]:go[, unless you choose `SortNulls(table.NullsFirst)`]. Cursor pagination needs columns that are never `null`.

### Adding an index for a column that may be empty

An index only helps if its order is the one the query asks for. This table gives the index for a list that sorts by `shipped_at`, which is `null` until an order ships. End each index with the primary key, in the same direction as the last column:

::::rust
| Order | PostgreSQL | MySQL | MariaDB | SQLite |
|---|---|---|---|---|
| Latest first, empty last | `(shipped_at is null), shipped_at desc` | `shipped_at desc` | `shipped_at desc` | `shipped_at desc` |
| Oldest first, empty last | `shipped_at` | `(shipped_at is null), shipped_at` | None | `(shipped_at is null), shipped_at` |
| Oldest first, empty first | `(shipped_at is null) desc, shipped_at` | `shipped_at` | `shipped_at` | `shipped_at` |
| Latest first, empty first | `shipped_at desc` | `(shipped_at is null) desc, shipped_at desc` | None | `(shipped_at is null) desc, shipped_at desc` |

MariaDB can't index an expression, so two of these orders have no index there.
::::

::::go
| Order | PostgreSQL | MySQL | MariaDB | SQLite |
|---|---|---|---|---|
| Latest first, empty last | `shipped_at desc nulls last` | `shipped_at desc` | `shipped_at desc` | `shipped_at desc` |
| Oldest first, empty last | `shipped_at` | `(shipped_at is null), shipped_at` | None | `shipped_at` |
| Oldest first, empty first | `shipped_at nulls first` | `shipped_at` | `shipped_at` | `shipped_at` |
| Latest first, empty first | `shipped_at desc` | `(shipped_at is null) desc, shipped_at desc` | None | `shipped_at desc` |

MariaDB can't index an expression, so two of these orders have no index there. On SQLite, the second and fourth indexes work only when `shipped_at` is the first column of the order.
::::

::::php
| Order | PostgreSQL | MySQL | MariaDB | SQLite |
|---|---|---|---|---|
| Latest first, empty last | `(shipped_at is null), shipped_at desc` | `shipped_at desc` | `shipped_at desc` | `shipped_at desc` |
| Oldest first, empty last | `shipped_at` | `(shipped_at is null), shipped_at` | None | `(shipped_at is null), shipped_at` |

MariaDB can't index an expression, so the second order has no index there.

In a migration, pass such an index to `rawIndex` with a name of your own, as in `$table->rawIndex('(shipped_at is null), shipped_at desc, id desc', 'orders_latest_shipped')`. If a column is never `null`, leave it out of `nullable`, and a plain index serves both directions.
::::

:::rust
The [health checks](../production/health-checks.md#indexes) tell you which index the default order of a large list is missing.
:::

:::go
The [health checks](../production/health-checks.md#indexes) tell you which index the default order of a large list is missing.
:::

:::rust
If a query on MariaDB gets slower once it has run a few times, compare it with `statement_cache_capacity=0` in your `DATABASE_URL`. MariaDB then plans the query each time.
:::

## Saving at the same time

By default, Halogen checks whether a record has changed before it saves. When two people save the same record, the database makes the second one wait. PostgreSQL, MySQL and MariaDB lock that record with `FOR UPDATE`. SQLite lets one transaction write at a time:rust[, so it waits for the other one to finish before it starts]:go[, so it waits for the other one to finish before it starts].

:::php
On SQLite, set `transaction_mode` to `IMMEDIATE` for the connection in `config/database.php`. The second save then waits before it reads the record. With Laravel's default, `DEFERRED`, it may fail with `database is locked`.
:::

If the record changed while the second person was editing, they see a message in place of their save. See [handling conflicting edits](../resources/editing-records.md#stale-saves).

:::rust
If you [turn off this check](../resources/editing-records.md#allowing-one-save-to-overwrite-another) for a resource, the last save wins.
:::

:::go
If you [turn off this check](../resources/editing-records.md#allowing-one-save-to-overwrite-another) for a resource, the last save wins.
:::

A lock on one record can't stop two people from creating the same thing. If a value must be [unique](../forms/validation.md#keep-a-value-unique), give its column a unique index too.
