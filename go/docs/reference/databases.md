# Databases

Look up how the panel searches, sorts and saves on PostgreSQL, MySQL, MariaDB and SQLite.

## Introduction

A panel works with PostgreSQL, MySQL, MariaDB and SQLite. You don't tell Halogen which one you use, because it follows your application's connection.

Most of the time you don't need this page. It helps when a search finds something on one database and not on another, or when a large table needs an index.

## Choosing a driver

List the driver of your database in `Drivers`, in your `laravel.Options`, and set `DATABASE_URL` to match:

| Database | Driver | Example of `DATABASE_URL` | Tested with |
|---|---|---|---|
| PostgreSQL | `postgres.Driver` | `postgres://shop@localhost/shop` | 15 and 19 |
| MySQL | `mysql.Driver` | `mysql://shop@localhost/shop` | 8.4 and 9.7 |
| MariaDB | `mysql.Driver` | `mariadb://shop@localhost/shop` | 10.11 and 12.3 |
| SQLite | `sqlite.Driver` | `sqlite:storage/database.sqlite` | The driver's own version |

Each driver is in a package of that name under `go.laravel.com/db`.

## Searching

By default, a [search](../tables/searching.md) of a text column finds the typed text anywhere in a value. Capital letters and accents don't matter, except where this table says so:

| Database | How it compares | With `WithoutSearchFolding` |
|---|---|---|
| PostgreSQL | `ILIKE` with `unaccent` | `LIKE` |
| MySQL | `LIKE` in the `utf8mb4_0900_ai_ci` collation | `LIKE` in `utf8mb4_bin` |
| MariaDB | `LIKE` in the `utf8mb4_uca1400_ai_ci` collation | `LIKE` in `utf8mb4_bin` |
| SQLite | `LIKE`, which ignores the case of A to Z only and tells accents apart | `instr` |

MySQL and MariaDB compare one letter with one letter. A search for `strasse` therefore doesn't find `Straße` there, whatever the collation of your column.

The characters `%` and `_` have no special meaning. A search for `10%` finds exactly that text.

A search also looks inside the text of a number, so `10` finds 100 as well. With a full-text search, the number has to be equal.

### Turning on accents in PostgreSQL

PostgreSQL needs its `unaccent` extension, even if none of your data has accents. Add it in a migration:

```go title="database/migrations/create_unaccent_extension.go"
import (
	"context"

	"go.laravel.com/db"
)

// PostgreSQL uses unaccent to fold accents in substring searches.
func createUnaccentExtension(ctx context.Context) error {
	if db.From(ctx).Dialect() != db.Postgres {
		return nil
	}
	_, err := db.Exec(ctx, "CREATE EXTENSION IF NOT EXISTS unaccent")

	return err
}

```

### Searching with an index

The `SearchMode` method chooses a search that can use an index. Each mode works differently on each database:

| Mode | PostgreSQL | MySQL and MariaDB | SQLite |
|---|---|---|---|
| `SearchModeContains` | Reads every row | Reads every row | Reads every row |
| `SearchModeTrigram` | A `pg_trgm` index | Works like the first mode | Works like the first mode |
| `SearchModeFullText` | A GIN index | A `FULLTEXT` index | An FTS5 table |
| `SearchModeEngine` | Your search engine | Your search engine | Your search engine |

[Searching large tables](../tables/searching.md#searching-large-tables) explains when to use each and shows the migrations.

A full-text search shows the best matches first, unless the user sorts the list. It therefore can't use [cursor pagination](../tables/sorting-and-pagination.md#keep-a-cursor-stable).

Your search engine gives the first 1,000 matches. To use it, list the model in `Searchable`, in your `laravel.Options`. See [using a search engine](../tables/searching.md#engine).

These details matter when you write a migration yourself:

- **Trigram.** Index `immutable_unaccent(column)` with `gin_trgm_ops`. You define this function in the same migration, because PostgreSQL can't index `unaccent` itself.
- **Full text on PostgreSQL.** The index must use the language of `SearchLanguage`, which is `english` by default. For `SearchVector`, add a generated `tsvector` column named `search_vector` with a GIN index.
- **Full text on MySQL and MariaDB.** Use the `utf8mb4` character set, and list the columns in the order that your table searches them. A row can be found only after its transaction is complete, so a test has to save its records first. The index holds no short words, so Halogen looks for those anywhere in the text instead. A common word such as `the` is ignored when you search for other words too.
- **Full text on SQLite.** Name the FTS5 table after yours, with `_fts` at the end. Give it the same column names, and use your primary key as its `rowid`. Update it whenever a record changes. To ignore accents, create it with `unicode61 remove_diacritics 2`.

## Sorting text

By default, text sorts in the order of your database, which depends on its collation. Most of them sort capital and small letters together. SQLite does this for A to Z only.

For a column that holds codes, you may tell them apart with `SortCollation`. This has no effect on the search. Each database uses these collations:

| Database | `table.CollationCaseInsensitive`, the default | `table.CollationBinary` |
|---|---|---|
| PostgreSQL | The database's own | `"C"` |
| MySQL and MariaDB | The database's own | `utf8mb4_bin` |
| SQLite | `NOCASE` | The column's own |

In this example, order numbers tell capital and small letters apart, both in a search and in a sort. When you sort by the shipping date, orders that haven't shipped come first:

```go title="admin/orders.go"
import (
	"halogenhq.dev/halogen/table"

	"shop/models"
)

// OrderTable puts unshipped orders first when sorting by shipment.
func OrderTable(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number).
			Sortable().
			Searchable().
			WithoutSearchFolding().
			SortCollation(table.CollationBinary),
		table.NewTextColumn(&o.ShippedAt).
			DateTime().
			Sortable().
			SortNulls(table.NullsFirst),
	)
}

```

With [cursor pagination](../tables/sorting-and-pagination.md#keep-a-cursor-stable), text always sorts in the column's own collation.

## Sorting empty values

Databases disagree about where `null` goes. Halogen puts it last in both directions, unless you choose `SortNulls(table.NullsFirst)`. Cursor pagination needs columns that are never `null`.

### Adding an index for a column that may be empty

An index only helps if its order is the one the query asks for. This table gives the index for a list that sorts by `shipped_at`, which is `null` until an order ships. End each index with the primary key, in the same direction as the last column:

| Order | PostgreSQL | MySQL | MariaDB | SQLite |
|---|---|---|---|---|
| Latest first, empty last | `shipped_at desc nulls last` | `shipped_at desc` | `shipped_at desc` | `shipped_at desc` |
| Oldest first, empty last | `shipped_at` | `(shipped_at is null), shipped_at` | None | `shipped_at` |
| Oldest first, empty first | `shipped_at nulls first` | `shipped_at` | `shipped_at` | `shipped_at` |
| Latest first, empty first | `shipped_at desc` | `(shipped_at is null) desc, shipped_at desc` | None | `shipped_at desc` |

MariaDB can't index an expression, so two of these orders have no index there. On SQLite, the second and fourth indexes work only when `shipped_at` is the first column of the order.

The [health checks](../production/health-checks.md#indexes) tell you which index the default order of a large list is missing.

## Saving at the same time

By default, Halogen checks whether a record has changed before it saves. When two people save the same record, the database makes the second one wait. PostgreSQL, MySQL and MariaDB lock that record with `FOR UPDATE`. SQLite lets one transaction write at a time. The second save waits for the first one to finish.

If the record changed while the second person was editing, they see a message in place of their save. See [handling conflicting edits](../resources/editing-records.md#stale-saves).

If you [turn off this check](../resources/editing-records.md#allowing-one-save-to-overwrite-another) for a resource, the last save wins.

A lock on one record can't stop two people from creating the same thing. If a value must be [unique](../forms/validation.md#keep-a-value-unique), give its column a unique index too.
