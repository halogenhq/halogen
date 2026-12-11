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

The application selects the database driver; Halogen keeps the same resource declaration across supported engines.

## Supported engines

The table records the repository’s CI engine matrix. Main Rust jobs use PostgreSQL 18; matrix jobs cover the listed edge releases and browser smoke. MySQL and MariaDB share a driver. Shop’s driver flags select the corresponding framework feature.

| Engine | CI versions | laravel-rust feature | Example `DATABASE_URL` |
|---|---|---|---|
| PostgreSQL | 15, 18 and 19 | `database-postgres` | `postgres://shop:secret@db.internal/shop` |
| MySQL | 8.4 and 9.7 | `database-mysql` | `mysql://shop:secret@db.internal/shop` |
| MariaDB | 10.11 and 12.3 | `database-mysql` | `mariadb://shop:secret@db.internal/shop` |
| SQLite | The bundled `rusqlite` build | `database-sqlite` | `sqlite://storage/app/database.sqlite?mode=rwc&journal_mode=wal` |

## What each engine needs

### PostgreSQL

Create `unaccent` for folded contains search. Trigram search also needs `pg_trgm`, an immutable unaccent wrapper and a matching GIN index. Full-text indexes must match the chosen text-search configuration.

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

### MySQL and MariaDB

Use `utf8mb4` text for folding collations. Full-text indexes cover the declared searchable columns in their declared order. InnoDB full-text queries require committed rows.

### SQLite

Use WAL for reads during writes. Full-text search needs `{table}_fts` with FTS5, `unicode61` and diacritic removal. See [search setup](../tables/search.md).

## Search

Folded search ignores case and accents. `without_search_folding` chooses exact matching semantics for identifiers. Contains never changes modes automatically with table size. Values are bound or escaped for literal syntax; identifiers come from declarations.

| Engine | Folded substring search | `without_search_folding()` |
|---|---|---|
| PostgreSQL | `unaccent(column) ilike unaccent(pattern)` | `column like pattern` |
| MySQL | `column collate utf8mb4_0900_ai_ci like pattern` | `column like pattern collate utf8mb4_bin` |
| MariaDB | `column collate utf8mb4_uca1400_ai_ci like pattern` | `column like pattern collate utf8mb4_bin` |
| SQLite | Unicode case and accent folding | `instr(column, term) > 0` |

| Mode | PostgreSQL | MySQL and MariaDB | SQLite |
|---|---|---|---|
| `Contains` | Folded substring match | Collated substring match | Folded substring match |
| `Trigram` | Substring match through an index over `immutable_unaccent(column)` | Same matching as `Contains` | Same matching as `Contains` |
| `FullText` | `db::search` with `websearch_to_tsquery` | Boolean `MATCH … AGAINST` | FTS5 |
| `Engine` | Model search engine, with Halogen's `search` feature | Model search engine | Model search engine |

## Sorting

Nulls sort last in either direction unless `Nulls::First` is selected. The engine’s native placement is used where possible; otherwise a null-order expression enforces it. Choose database collation according to the text order your application requires.

| Engine | `Collation::CaseInsensitive`, the default | `Collation::Binary` |
|---|---|---|
| PostgreSQL | Database collation | `"C"` |
| MySQL and MariaDB | Database collation | `utf8mb4_bin` |
| SQLite | `NOCASE`, which folds ASCII case | Column's declared collation |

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

## Concurrent saves

Version checks reject stale record writes. Use [stale-save tests](../testing/resources.md#catch-a-stale-save) and database constraints for invariants spanning concurrent requests. Transactions preserve the write and its related work together.

| Engine | Write coordination |
|---|---|
| PostgreSQL, MySQL and MariaDB | Lock the row with `SELECT … FOR UPDATE` during the write transaction. Action checks use row locks too. |
| SQLite | Acquire the write lock through a write that changes no row before reading. A second save waits, then sees the committed version and reports the conflict. |

## Tests on each engine

Run The Forge with an explicit dedicated database and its selected driver. Its feature and HTTP suites verify engine behavior against the shared cases. Keep full-text test writes committed before searching.

## See also

- How-to: [Deploy a panel](../deployment/deployment.md)
- Testing: [Set up tests](../testing/set-up.md)
- Explanation: [Declarations, the schema and the renderer](../concepts/schema-and-renderers.md)
