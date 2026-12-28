# Databases

Look up how the panel searches, sorts and saves on PostgreSQL, MySQL, MariaDB and SQLite.

## Introduction

A panel works with PostgreSQL, MySQL, MariaDB and SQLite. You don't tell Halogen which one you use, because it follows your application's connection.

Most of the time you don't need this page. It helps when a search finds something on one database and not on another, or when a large table needs an index.

## Choosing a driver

Set `DB_CONNECTION` in your `.env` file, with the [other settings](https://laravel.com/docs/13.x/database) of your connection:

| Database | `DB_CONNECTION` | PHP extension | Tested with |
|---|---|---|---|
| PostgreSQL | `pgsql` | `pdo_pgsql` | 15 and 19 |
| MySQL | `mysql` | `pdo_mysql` | 8.4 and 9.7 |
| MariaDB | `mariadb` | `pdo_mysql` | 10.11 and 12.3 |
| SQLite | `sqlite` | `pdo_sqlite` | The extension's own version |

Halogen recognizes a MariaDB server behind the `mysql` connection as well.

## Searching

By default, a [search](../tables/searching.md) of a text column finds the typed text anywhere in a value. Capital letters and accents don't matter, except where this table says so:

| Database | How it compares | With `withoutSearchFolding` |
|---|---|---|
| PostgreSQL | `ILIKE` with `unaccent` | `LIKE` |
| MySQL | `LIKE` in the `utf8mb4_0900_ai_ci` collation | `LIKE` in `utf8mb4_bin` |
| MariaDB | `LIKE` in the `utf8mb4_uca1400_ai_ci` collation | `LIKE` in `utf8mb4_bin` |
| SQLite | `LIKE`, which ignores the case of A to Z only and tells accents apart | `instr` |

MySQL and MariaDB compare one letter with one letter. A search for `strasse` therefore doesn't find `Straße` there, whatever the collation of your column.

The characters `%` and `_` have no special meaning. A search for `10%` finds exactly that text.

A search also looks inside the text of a number, so `10` finds 100 as well.

### Turning on accents in PostgreSQL

PostgreSQL needs its `unaccent` extension, even if none of your data has accents. Add it in a migration:

```php title="database/migrations/0001_01_01_000009_enable_unaccent.php"
use Illuminate\Database\Migrations\Migration;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        if (Schema::getConnection()->getDriverName() === 'pgsql') {
            Schema::ensureExtensionExists('unaccent');
        }
    }
};
```

### Searching with an index

The `searchMode` method chooses a search that can use an index. Each mode works differently on each database:

| Mode | PostgreSQL | MySQL and MariaDB | SQLite |
|---|---|---|---|
| `Contains` | Reads every row | Reads every row | Reads every row |
| `Trigram` | A `pg_trgm` index | Works like the first mode | Works like the first mode |
| `FullText` | A GIN index | A `FULLTEXT` index | Works like the first mode |
| `Engine` | Your search engine | Your search engine | Your search engine |

[Searching large tables](../tables/searching.md#searching-large-tables) explains when to use each and shows the migrations.

A full-text search shows the best matches first, unless the user sorts the list. It therefore can't use [cursor pagination](../tables/sorting-and-pagination.md#keep-a-cursor-stable).

Your search engine gives the first 1,000 matches. To use it, pass a function that returns the keys of the matches to `searchEngine`, which also sets the mode. See [using a search engine](../tables/searching.md#engine).

These details matter when you write a migration yourself:

- **Trigram.** Index `immutable_unaccent(column)` with `gin_trgm_ops`. You define this function in the same migration, because PostgreSQL can't index `unaccent` itself.
- **Full text on PostgreSQL.** The index must use the language of `searchLanguage`, which is `english` by default. For `searchVector`, add a generated `tsvector` column with a GIN index. Without it, none of the columns you search may be `null`.
- **Full text on MySQL and MariaDB.** Use the `utf8mb4` character set, and list the columns in the order that your table searches them. A row can be found only after its transaction is complete, so a test has to save its records first. The index holds no short words, so Halogen looks for those anywhere in the text instead. A common word such as `the` is ignored when you search for other words too.


## Sorting text

By default, text sorts in the order of your database, which depends on its collation. Most of them sort capital and small letters together. SQLite does this for A to Z only.

For a column that holds codes, you may tell them apart with `sortCollation`. This has no effect on the search. Each database uses these collations:

| Database | `Collation::CaseInsensitive`, the default | `Collation::Binary` |
|---|---|---|
| PostgreSQL | The database's own | `"C"` |
| MySQL and MariaDB | The database's own | `utf8mb4_bin` |
| SQLite | `NOCASE` | The column's own |

In this example, order numbers tell capital and small letters apart, both in a search and in a sort. When you sort by the shipping date, orders that haven't shipped come first:

```php title="app/Admin/OrderResource.php"
use App\Models\Order;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Collation;
use Halogen\Table\Nulls;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Order> */
final class OrderResource extends Resource
{
    public function form(Columns $order): Form
    {
        return Form::make([
            TextInput::make($order->number)->required(),
        ]);
    }

    public function table(Columns $order): Table
    {
        return Table::make([
            TextColumn::make($order->number)
                ->sortable()
                ->searchable()
                ->withoutSearchFolding()
                ->sortCollation(Collation::Binary),
            TextColumn::make($order->shipped_at)
                ->dateTime()
                ->sortable()
                ->sortNulls(Nulls::First),
        ]);
    }
}
```

With [cursor pagination](../tables/sorting-and-pagination.md#keep-a-cursor-stable), text always sorts in the column's own collation.

## Sorting empty values

Databases disagree about where `null` goes. Halogen puts it last in both directions, unless you choose `sortNulls(Nulls::First)`. Cursor pagination needs columns that are never `null`.

### Adding an index for a column that may be empty

An index only helps if its order is the one the query asks for. This table gives the index for a list that sorts by `shipped_at`, which is `null` until an order ships. End each index with the primary key, in the same direction as the last column:

| Order | PostgreSQL | MySQL | MariaDB | SQLite |
|---|---|---|---|---|
| Latest first, empty last | `(shipped_at is null), shipped_at desc` | `shipped_at desc` | `shipped_at desc` | `shipped_at desc` |
| Oldest first, empty last | `shipped_at` | `(shipped_at is null), shipped_at` | None | `(shipped_at is null), shipped_at` |
| Oldest first, empty first | `(shipped_at is null) desc, shipped_at` | `shipped_at` | `shipped_at` | `shipped_at` |
| Latest first, empty first | `shipped_at desc` | `(shipped_at is null) desc, shipped_at desc` | None | `(shipped_at is null) desc, shipped_at desc` |

MariaDB can't index an expression, so two of these orders have no index there.

In a migration, pass such an index to `rawIndex` with a name of your own, as in `$table->rawIndex('(shipped_at is null), shipped_at desc, id desc', 'orders_latest_shipped')`. If a column is never `null`, leave it out of `nullable`, and a plain index serves both directions.

The [health checks](../production/health-checks.md#indexes) tell you which index the default order of a large list is missing.

## Saving at the same time

By default, Halogen checks whether a record has changed before it saves. When two people save the same record, the database makes the second one wait. PostgreSQL, MySQL and MariaDB lock that record with `FOR UPDATE`. SQLite lets one transaction write at a time.

On SQLite, set `transaction_mode` to `IMMEDIATE` for the connection in `config/database.php`. The second save then waits before it reads the record. With Laravel's default, `DEFERRED`, it may fail with `database is locked`.

If the record changed while the second person was editing, they see a message in place of their save. See [handling conflicting edits](../resources/editing-records.md#stale-saves).

If you [turn off this check](../resources/editing-records.md#allowing-one-save-to-overwrite-another) for a resource, the last save wins.

A lock on one record can't stop two people from creating the same thing. If a value must be [unique](../forms/validation.md#keep-a-value-unique), give its column a unique index too.
