---
title: Databases
description: The database engines and versions Halogen runs on, the driver feature and setup each needs, and how search, sorting and concurrent saves behave on each.
type: reference
related:
  - tables/search
  - tables/sort
  - tables/large-tables
  - production/performance
  - testing/set-up
---

Halogen runs on PostgreSQL, MySQL, MariaDB and SQLite, and a list searches, sorts and saves the same way on each. This page lists the versions tested, what each engine needs, and how each reaches the same behaviour.

## Supported engines

| Engine | Versions tested | laravel-rust feature | `DATABASE_URL` |
|---|---|---|---|
| PostgreSQL | 15 to 19 | `database-postgres` | `postgres://shop:secret@db.internal/shop` |
| MySQL | 8.4 and 9.7, the LTS releases | `database-mysql` | `mysql://shop:secret@db.internal/shop` |
| MariaDB | 10.11 to 12.3, the LTS releases | `database-mysql` | `mariadb://shop:secret@db.internal/shop` |
| SQLite | The version laravel-rust compiles in, through `rusqlite`'s bundled build | `database-sqlite` | `sqlite://storage/app/database.sqlite?mode=rwc&journal_mode=wal` |

CI runs Halogen's whole feature suite and a browser smoke test on the oldest and newest version of each, and a failure on any engine fails the build. One driver serves MySQL and MariaDB, and the `DATABASE_URL`'s scheme tells the query builder which it talks to.

The `halogen` crate names no database driver. Your application enables laravel-rust's feature for its engine, and the code that reads and writes your records is generated into your crate by `#[halogen::resource]`, compiled for that driver. Shop builds for PostgreSQL by default, and for the others with `--no-default-features --features mysql` or `--features sqlite`.

## What each engine needs

### PostgreSQL

The search ignores accents through the `unaccent` extension, which a migration creates:

```rust,standalone_crate {title="database/migrations/0001_01_01_000002_create_unaccent_extension.rs"}
use laravel::db::{Driver, Transaction};

/// The panel's search ignores accents on Postgres through `unaccent`. MySQL, MariaDB and SQLite
/// need no extension for it.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    if tx.driver() == Driver::Postgres {
        tx.query("CREATE EXTENSION IF NOT EXISTS unaccent").statement().await?;
    }
    Ok(())
}
# fn main() {}
```

A table that searches with `SearchMode::Trigram` also needs the `pg_trgm` extension and a `gin_trgm_ops` index, and one with `SearchMode::FullText` a full-text index in its text search configuration. [Search a table](../tables/search.md) shows both migrations.

### MySQL and MariaDB

The search folds case and accents through a collation, so the searched text columns use the `utf8mb4` character set. `SearchMode::FullText` reads a `FULLTEXT` index over exactly the table's searchable text columns, in the order the table names them.

InnoDB's full-text index holds committed rows only. A test that runs inside a transaction that never commits finds nothing through it, so full-text tests on these engines commit their records.

### SQLite

Use WAL mode (`journal_mode=wal` in the URL), so reads go on while a write runs. `SearchMode::FullText` reads an FTS5 table named after the model's table with `_fts`, such as `products_fts`, with the `unicode61` tokenizer and `remove_diacritics`, which [Search a table](../tables/search.md) creates in a migration.

## Search

A list's search ignores case and accents on every engine, so "cafe" and "CAFÉ" both find "Café", and each engine gets there with its own tool:

| Engine | Folded search, the default | `without_search_folding()` |
|---|---|---|
| PostgreSQL | `unaccent(column) ilike unaccent(pattern)` | `column like pattern` |
| MySQL | `column collate utf8mb4_0900_ai_ci like pattern` | `column like pattern collate utf8mb4_bin` |
| MariaDB | `column collate utf8mb4_uca1400_ai_ci like pattern` | `column like pattern collate utf8mb4_bin` |
| SQLite | A Unicode folding of case and accents | `instr(column, term) > 0` |

A column such as a SKU or a path, where `ab-12` and `AB-12` differ, opts out with `TextColumn::without_search_folding()` and matches its exact text. The search modes run on every engine:

| Mode | PostgreSQL | MySQL and MariaDB | SQLite |
|---|---|---|---|
| `Contains`, the default | `ilike` over the folded text | The collation's `like` | Folded `like` |
| `Trigram` | A `gin_trgm_ops` index over `immutable_unaccent(column)` | Matches as `Contains` | Matches as `Contains` |
| `FullText` | `db::search` with `websearch_to_tsquery` | `MATCH .. AGAINST` in boolean mode | An FTS5 table |
| `Engine` | The model's search engine, behind Halogen's `search` feature | The same | The same |

No mode falls back to an unbounded `like '%…%'` on a large table: SQLite's large-table search is FTS5. The search's text is bound as a parameter, or escaped as a literal where the engine needs one, and no column name comes from the query string.

## Sorting

Records without a value sort last, in both directions, on every engine. PostgreSQL puts `NULL` last going up and first going down, and the others do the opposite, so Halogen orders by `column IS NULL` first where the engine's own order differs. `TextColumn::sort_nulls(Nulls::First)` puts them first instead.

Text sorts alphabetically with upper and lower case together, by default:

| Engine | `Collation::CaseInsensitive`, the default | `Collation::Binary` |
|---|---|---|
| PostgreSQL | The database's own collation | `"C"` |
| MySQL and MariaDB | The database's own collation | `utf8mb4_bin` |
| SQLite | `NOCASE`, which folds the case of ASCII letters | `BINARY` |

`TextColumn::sort_collation(Collation::Binary)` sorts by code point, upper case first, as codes and paths read:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{Collation, Nulls, Table, TextColumn};

use crate::models::{Order, OrderPolicy};

#[halogen::resource(model = Order, policy = OrderPolicy)]
impl OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((TextInput::new(Order::number).required(),))
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns((
            TextColumn::new(Order::number)
                .sortable()
                .searchable()
                .without_search_folding()
                .sort_collation(Collation::Binary),
            TextColumn::new(Order::shipped_at)
                .date_time()
                .sortable()
                .sort_nulls(Nulls::First),
        ))
    }
}
# fn main() {}
```

A cursor-paginated table compares its cursor with the database's own collation, and it can't sort by a column that holds `NULL`, since a cursor can't hold one: the boot refuses such a table and names the column.

## Concurrent saves

An edit page carries its record's version, and a save that finds the record changed since the page loaded writes nothing and offers the user a merge, as [Handle concurrent edits](../resources/stale-saves.md) shows. The check and the write see the same row on every engine:

- PostgreSQL, MySQL and MariaDB lock the record with `SELECT … FOR UPDATE` inside the write's transaction, and so do the actions' checks.
- SQLite drops `FOR UPDATE` and refuses a transaction that read before another wrote. The write's transaction on SQLite first takes the write lock with a write that changes no row, as `BEGIN IMMEDIATE` would, so the second of two saves waits, then sees the first and ends in the conflict dialog rather than an error.

## Tests on each engine

`refresh_database` gives each test a database of its own, on every engine, and an in-memory database on SQLite, so tests run in parallel. A test that needs one engine says so and is rare. [Set up tests](../testing/set-up.md) shows the configuration.

## See also

- How-to: [Search a table](../tables/search.md)
- How-to: [Keep large tables fast](../tables/large-tables.md)
- How-to: [Tune performance](performance.md)
- Reference: [Cargo features](../reference/cargo-features.md)
