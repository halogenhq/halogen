---
title: Databases
description: Database drivers, tested versions, setup requirements, search modes, sorting and concurrent saves on each supported engine.
type: reference
related:
  - tables/search
  - tables/sort
  - tables/large-tables
  - deployment/performance
  - testing/set-up
---

Use the application's database driver to run Halogen on PostgreSQL, MySQL, MariaDB or SQLite; the engine-specific requirements are listed below.

## Supported engines

| Engine | CI versions | laravel-rust feature | Example `DATABASE_URL` |
|---|---|---|---|
| PostgreSQL | 15, 18 and 19 | `database-postgres` | `postgres://shop:secret@db.internal/shop` |
| MySQL | 8.4 and 9.7 | `database-mysql` | `mysql://shop:secret@db.internal/shop` |
| MariaDB | 10.11 and 12.3 | `database-mysql` | `mariadb://shop:secret@db.internal/shop` |
| SQLite | The bundled `rusqlite` build | `database-sqlite` | `sqlite://storage/app/database.sqlite?mode=rwc&journal_mode=wal` |

The CI engine matrix runs feature tests and a browser smoke test on PostgreSQL 15 and 19, both listed MySQL and MariaDB versions, and SQLite. The main test jobs use PostgreSQL 18. MySQL and MariaDB share a driver; the connection URL identifies which engine it uses.

The `halogen` crate enables database support without selecting a driver. Your application enables the driver feature, and the resource macro generates database operations into that host crate. Shop defaults to PostgreSQL. Select another driver with `--no-default-features --features mysql` or `--no-default-features --features sqlite`.

## What each engine needs

### PostgreSQL

Folded substring search uses the `unaccent` extension. Create it in a migration:

```rust,standalone_crate {title="database/migrations/000002_create_unaccent_extension.rs"}
use laravel::db::{Driver, Transaction};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    if tx.driver() == Driver::Postgres {
        tx.query("CREATE EXTENSION IF NOT EXISTS unaccent").statement().await?;
    }
    Ok(())
}
# fn main() {}
```

Trigram search also needs `pg_trgm`, an `immutable_unaccent` wrapper and a matching `gin_trgm_ops` index. Full-text search needs an index matching its text-search configuration. [Search a table](../tables/search.md) supplies the migrations.

### MySQL and MariaDB

Searchable text columns need the `utf8mb4` character set for Halogen's folding collations. Full-text search requires a `FULLTEXT` index over the declared searchable text columns in their declared order.

InnoDB full-text search sees committed rows. Tests that insert records inside an uncommitted transaction must commit before exercising it.

### SQLite

Use `journal_mode=wal` to allow reads during writes. Full-text search needs an FTS5 table named `{table}_fts`, such as `products_fts`, configured with `unicode61` and diacritic removal.

## Search

Folded search ignores case and accents: `cafe` and `CAFÉ` match `Café`.

| Engine | Folded substring search | `without_search_folding()` |
|---|---|---|
| PostgreSQL | `unaccent(column) ilike unaccent(pattern)` | `column like pattern` |
| MySQL | `column collate utf8mb4_0900_ai_ci like pattern` | `column like pattern collate utf8mb4_bin` |
| MariaDB | `column collate utf8mb4_uca1400_ai_ci like pattern` | `column like pattern collate utf8mb4_bin` |
| SQLite | Unicode case and accent folding | `instr(column, term) > 0` |

Use `TextColumn::without_search_folding()` for identifiers whose case matters, such as SKUs. Search mode determines the matching operation:

| Mode | PostgreSQL | MySQL and MariaDB | SQLite |
|---|---|---|---|
| `Contains` | Folded substring match | Collated substring match | Folded substring match |
| `Trigram` | Substring match through an index over `immutable_unaccent(column)` | Same matching as `Contains` | Same matching as `Contains` |
| `FullText` | `db::search` with `websearch_to_tsquery` | Boolean `MATCH … AGAINST` | FTS5 |
| `Engine` | Model search engine, with Halogen's `search` feature | Model search engine | Model search engine |

`Contains` is the default and remains a substring search at every table size. It doesn't switch modes automatically. Values are bound as query parameters or escaped where literal syntax is required; column names come from the resource declaration.

## Sorting

Nulls sort last in either direction unless the column selects `Nulls::First`. Halogen uses the engine's null ordering where it matches the requested placement and adds a null-order expression where necessary.

| Engine | `Collation::CaseInsensitive`, the default | `Collation::Binary` |
|---|---|---|
| PostgreSQL | Database collation | `"C"` |
| MySQL and MariaDB | Database collation | `utf8mb4_bin` |
| SQLite | `NOCASE`, which folds ASCII case | Column's declared collation |

Choose the database collation for the text ordering your application needs. This order list selects binary ordering for order numbers and puts unshipped orders first:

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

Cursor pagination compares using the database's own collation. A cursor sort can't contain nullable columns; the boot check rejects them and names the column.

## Concurrent saves

A versioned edit that finds an intervening write makes no change and offers a merge, as [Handle concurrent edits](../resources/stale-saves.md) explains. The transaction must check the same row it writes:

| Engine | Write coordination |
|---|---|
| PostgreSQL, MySQL and MariaDB | Lock the row with `SELECT … FOR UPDATE` during the write transaction. Action checks use row locks too. |
| SQLite | Acquire the write lock through a write that changes no row before reading. A second save waits, then sees the committed version and reports the conflict. |

SQLite omits `FOR UPDATE`; taking its write lock first avoids upgrading a stale read transaction after another writer commits.

## Tests on each engine

`refresh_database` creates an isolated database per test, using an in-memory database on SQLite. Tests can run in parallel. [Set up tests](../testing/set-up.md) shows the engine configuration.

## See also

- How-to: [Keep large tables fast](../tables/large-tables.md)
- How-to: [Tune performance](../deployment/performance.md)
- Reference: [Cargo features](optional-features.md)
