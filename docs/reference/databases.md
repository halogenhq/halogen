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

:::rust
Turn on the feature of your database for `laravel-rust`, and set `DATABASE_URL` to match:
:::

:::go
List the driver of your database in `Drivers`, in your `laravel.Options`, and set `DATABASE_URL` to match:
:::

| Database | :rust[Feature]:go[Driver] | Example of `DATABASE_URL` | Tested with |
|---|---|---|---|
| PostgreSQL | :rust[`database-postgres`]:go[`postgres.Driver`] | `postgres://shop@localhost/shop` | 15 and 19 |
| MySQL | :rust[`database-mysql`]:go[`mysql.Driver`] | `mysql://shop@localhost/shop` | 8.4 and 9.7 |
| MariaDB | :rust[`database-mysql`]:go[`mysql.Driver`] | `mariadb://shop@localhost/shop` | 10.11 and 12.3 |
| SQLite | :rust[`database-sqlite`]:go[`sqlite.Driver`] | :rust[`sqlite://storage/app/database.sqlite?mode=rwc&journal_mode=wal`]:go[`sqlite:storage/database.sqlite`] | The driver's own version |

:go[Each driver is in a package of that name under `go.laravel.com/db`.]

## Searching

By default, a [search](../tables/searching.md) of a text column finds the typed text anywhere in a value. Capital letters and accents don't matter, except where this table says so:

| Database | How it compares | With :rust[`without_search_folding`]:go[`WithoutSearchFolding`] |
|---|---|---|
| PostgreSQL | `ILIKE` with `unaccent` | `LIKE` |
| MySQL | `LIKE` in the `utf8mb4_0900_ai_ci` collation | `LIKE` in `utf8mb4_bin` |
| MariaDB | `LIKE` in the `utf8mb4_uca1400_ai_ci` collation | `LIKE` in `utf8mb4_bin` |
| SQLite | `LIKE`, which ignores the case of A to Z only and tells accents apart | `instr` |

The characters `%` and `_` have no special meaning. A search for `10%` finds exactly that text.

:::rust
A column that isn't text, such as a number, has to equal the word. A search for `10` finds an order with 10 items, but not one with 100.
:::

:::go
A search also looks inside the text of a number, so `10` finds 100 as well. With a full-text search, the number has to be equal.
:::

### Turning on accents in PostgreSQL

PostgreSQL needs its `unaccent` extension, even if none of your data has accents. Add it in a migration:

::include[../../rust/examples/shop/docs/reference/src/databases.rs#reference/databases/1]{meta='title="database/migrations/000002_create_unaccent_extension.rs"'}

::include[../../go/examples/shop/database/migrations/migrations.go#reference/databases/1]{meta='title="database/migrations/migrations.go"'}

### Searching with an index

The :rust[`search_mode`]:go[`SearchMode`] method chooses a search that can use an index. Each mode works differently on each database:

| Mode | PostgreSQL | MySQL and MariaDB | SQLite |
|---|---|---|---|
| :rust[`Contains`]:go[`SearchModeContains`] | Reads every row | Reads every row | Reads every row |
| :rust[`Trigram`]:go[`SearchModeTrigram`] | A `pg_trgm` index | Works like the first mode | Works like the first mode |
| :rust[`FullText`]:go[`SearchModeFullText`] | A GIN index | A `FULLTEXT` index | An FTS5 table |
| :rust[`Engine`]:go[`SearchModeEngine`] | Your search engine | Your search engine | Your search engine |

[Searching large tables](../tables/searching.md#searching-large-tables) explains when to use each and shows the migrations.

A full-text search shows the best matches first, unless the user sorts the list. It therefore can't use [cursor pagination](../tables/sorting-and-pagination.md#keep-a-cursor-stable).

Your search engine gives the first 1,000 matches. :rust[To use it, turn on the `search` feature and call `search_engine(Product::search)` on the table, which also sets the mode.]:go[To use it, list the model in `Searchable`, in your `laravel.Options`.] See [using a search engine](../tables/searching.md#engine).

These details matter when you write a migration yourself:

- **Trigram.** Index `immutable_unaccent(column)` with `gin_trgm_ops`. You define this function in the same migration, because PostgreSQL can't index `unaccent` itself.
- **Full text on PostgreSQL.** The index must use the language of :rust[`search_language`]:go[`SearchLanguage`], which is `english` by default. For :rust[`search_vector`]:go[`SearchVector`], add a generated `tsvector` column named `search_vector` with a GIN index.
- **Full text on MySQL and MariaDB.** Use the `utf8mb4` character set, and list the columns in the order that your table searches them. A row can be found only after its transaction is complete, so a test has to save its records first. The index holds no short words, so Halogen looks for those anywhere in the text instead. A common word such as `the` is ignored when you search for other words too.
- **Full text on SQLite.** Name the FTS5 table after yours, with `_fts` at the end. Give it the same column names, and use your primary key as its `rowid`. Update it whenever a record changes. To ignore accents, create it with `unicode61 remove_diacritics 2`.

## Sorting text

By default, text sorts in the order of your database, which depends on its collation. Most of them sort capital and small letters together. SQLite does this for A to Z only. For a column that holds codes, you may tell them apart with :rust[`sort_collation`]:go[`SortCollation`]. This has no effect on the search. Each database uses these collations:

| Database | :rust[`Collation::CaseInsensitive`]:go[`table.CollationCaseInsensitive`], the default | :rust[`Collation::Binary`]:go[`table.CollationBinary`] |
|---|---|---|
| PostgreSQL | The database's own | `"C"` |
| MySQL and MariaDB | The database's own | `utf8mb4_bin` |
| SQLite | `NOCASE` | The column's own |

In this example, order numbers tell capital and small letters apart, both in a search and in a sort. When you sort by the shipping date, orders that haven't shipped come first:

::include[../../rust/examples/shop/docs/reference/src/databases.rs#reference/databases/2]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/reference/databases/admin/orders.go#reference/databases/2]{meta='title="admin/orders.go"'}

With [cursor pagination](../tables/sorting-and-pagination.md#keep-a-cursor-stable), text always sorts in the column's own collation.

## Sorting empty values

Databases disagree about where `null` goes. Halogen puts it last in both directions, unless you choose :rust[`sort_nulls(Nulls::First)`]:go[`SortNulls(table.NullsFirst)`]. Cursor pagination needs columns that are never `null`.

### Adding an index for a column that may be empty

An index only helps if its order is the one the query asks for. This table gives the index for a list that sorts by `shipped_at`, which is `null` until an order ships. End each index with the primary key, in the same direction as the last column:

| Order | PostgreSQL | MySQL | MariaDB | SQLite |
|---|---|---|---|---|
| Latest first, empty last | :rust[`(shipped_at is null), shipped_at desc`]:go[`shipped_at desc nulls last`] | `shipped_at desc` | `shipped_at desc` | `shipped_at desc` |
| Oldest first, empty last | `shipped_at` | `(shipped_at is null), shipped_at` | None | :rust[`(shipped_at is null), shipped_at`]:go[`shipped_at`] |
| Oldest first, empty first | :rust[`(shipped_at is null) desc, shipped_at`]:go[`shipped_at nulls first`] | `shipped_at` | `shipped_at` | `shipped_at` |
| Latest first, empty first | `shipped_at desc` | `(shipped_at is null) desc, shipped_at desc` | None | :rust[`(shipped_at is null) desc, shipped_at desc`]:go[`shipped_at desc`] |

MariaDB can't index an expression, so two of these orders have no index there. :go[On SQLite, the second and fourth indexes work only when `shipped_at` is the first column of the order.]

The [health checks](../production/health-checks.md#indexes) tell you which index the default order of a large list is missing.

:::rust
If a query on MariaDB gets slower once it has run a few times, compare it with `statement_cache_capacity=0` in your `DATABASE_URL`. MariaDB then plans the query each time.
:::

## Saving at the same time

By default, Halogen checks whether a record has changed before it saves. When two people save the same record, the database makes the second one wait. PostgreSQL, MySQL and MariaDB lock that record with `FOR UPDATE`. SQLite lets one transaction write at a time, so it waits for the other one to finish before it starts.

If the record changed while the second person was editing, they see a message in place of their save. See [handling conflicting edits](../resources/editing-records.md#stale-saves).

If you [turn off this check](../resources/editing-records.md#allowing-one-save-to-overwrite-another) for a resource, the last save wins.

A lock on one record can't stop two people from creating the same thing. If a value must be [unique](../forms/validation.md#keep-a-value-unique), give its column a unique index too.
