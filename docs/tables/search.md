---
title: Search a table
description: Let users search a list by its columns, each column on its own, through a full-text or trigram index, a search engine or a method of yours.
type: how-to
related:
  - tables/column-basics
  - tables/large-tables
  - tables/client-side
  - testing/tables
  - production/databases
prerequisites:
  - tables
filament: searchable
---

Let the team find an order by its number or its customer's name from the list's search box, ignoring case and accents, with an index behind it when the table grows.

Before you start: a resource with a table, as in [Tables](index.md).

## Make a column searchable

Call `searchable()` on a text column. The list shows its search box as soon as one column is searchable:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Customer, Order, OrderPolicy};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((TextInput::new(Order::number).required(),))
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table
            .columns((
                TextColumn::new(Order::number).prefix("#").searchable(),
                TextColumn::relationship(Order::customer, Customer::name)
                    .label("Customer")
                    .searchable(),
                TextColumn::new(Order::total).money("USD"),
            ))
            .searchable((Order::id, Order::shipping_country))
    }
}
# fn main() {}
```

The table's own `searchable((..))` adds model columns of any type, shown or not, here the key and the country an order ships to. `searchable()` on a column compiles only on a `String` or an `Option<String>`; on another type the compiler says "a search can't look in a column of type `Decimal`".

The search splits its input into words, and a record matches when every word, or every `"quoted phrase"`, is found in one of the searchable columns: `lena germany` finds Lena Fischer's orders to Germany. Each kind of column finds a word its own way:

- A text column matches text that contains the word.
- A relationship column matches the records whose related record contains it. The list first reads the keys of up to 1,000 matching related records (`MAX_RELATED_MATCHES`) and keeps the records whose foreign key is one of them, which the foreign key's index finds. Past that many, or through a relation whose key isn't on the record, it uses a subquery.
- Any other column matches a word that parses as its type and equals its value, so `10263` finds order 10263 through the key's own index.

The server reads at most the first 1,000 characters of a search (`MAX_SEARCH_LENGTH`), and takes more than 50 words (`MAX_SEARCH_TERMS`) as one piece.

## Search for the whole input

`split_search_terms(false)` searches for the input as one piece, for a list where people paste a phrase as it was written, such as a customer's note:

```rust,standalone_crate
# use app::*;
# use halogen::table::{Table, TextColumn};
# use crate::models::Order;
# fn table(table: Table<Order>) -> Table<Order> {
table
    .columns((TextColumn::new(Order::notes).searchable(),))
    .split_search_terms(false)
# }
# fn main() {}
```

## Word the box and pace the search

The box's placeholder names where it looks, as "Search Order or Customer". `search_placeholder` gives your own words, and takes a catalog key as well:

```rust,standalone_crate
# use app::*;
# use halogen::table::Table;
# use crate::models::Order;
use std::time::Duration;

# fn table(table: Table<Order>) -> Table<Order> {
table
    .search_placeholder("Search by order number or customer")
    .search_debounce(Duration::from_millis(250))
# }
# fn main() {}
```

The box searches 500 ms after the user stops typing, or after the time `search_debounce` sets. `search_on_blur()` searches only when the box loses focus or the user presses Enter, for a search that is costly for the database.

## Ignore case and accents

A search ignores case and accents: `zoe` and `ZOË` both find Zoë Martin. Each database gets there its own way:

- **PostgreSQL** uses the `unaccent` extension, which Shop's migration `0001_01_01_000002_create_unaccent_extension` creates:

```rust,standalone_crate {title="database/migrations/0001_01_01_000002_create_unaccent_extension.rs"}
use laravel::db::{Driver, Transaction};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    if tx.driver() == Driver::Postgres {
        tx.query("CREATE EXTENSION IF NOT EXISTS unaccent").statement().await?;
    }
    Ok(())
}
# fn main() {}
```

- **MySQL and MariaDB** use collations that ignore accents and case: `utf8mb4_0900_ai_ci` on MySQL and `utf8mb4_uca1400_ai_ci` on MariaDB.
- **SQLite** folds the case of ASCII letters alone, as its `LIKE` does, so `zoe` finds "Zoe" but not "Zoë". Laravel for Rust has no way to fold Unicode text on a SQLite connection. The `FullText` mode below ignores accents on SQLite too.

`without_search_folding()` makes a column match exactly, accents and case as typed, for codes such as a SKU:

```rust,standalone_crate
# use app::*;
# use halogen::table::{Table, TextColumn};
# use crate::models::Product;
# fn table(table: Table<Product>) -> Table<Product> { table.columns((
TextColumn::new(Product::sku).searchable().without_search_folding()
# ,)) }
# fn main() {}
```

## Give a column its own search box

`searchable_individually()` gives a column a box of its own, named after it, as "Search Email". It searches that column alone, and travels in the URL as `search_columns[email]=..`. The column stays in the list's search too, unless `without_global_search()` keeps it to its own box:

```rust,standalone_crate
# use app::*;
# use halogen::table::{Table, TextColumn};
# use crate::models::Customer;
# fn table(table: Table<Customer>) -> Table<Customer> { table.columns((
TextColumn::new(Customer::email)
    .searchable_individually()
    .without_global_search(),
TextColumn::new(Customer::phone).searchable_individually(),
# )) }
# fn main() {}
```

The server takes a column's search only for a column that the user sees and that searches this way. A column's box finds text that contains its input, through the trigram index in a `Trigram` table.

A computed column has no database column of its own, so `searchable_by([..])` names the model columns it's searched in. [Relationship and aggregate columns](relationship-columns.md#textcolumncomputed) shows it.

## Choose a search mode

`search_mode` sets how the search finds words in the text columns, and with it which index the database reads. Relationship columns and columns of other types match as above in every mode.

| `SearchMode` | A word matches | Suits |
|---|---|---|
| `Contains` | Text that contains it, through `LIKE`, which reads every row: the default | Up to some hundred thousand records |
| `Trigram` | Text that contains it, through a trigram index on PostgreSQL | Large tables searched by part of a word, such as an email address |
| `FullText` | A word of the text, through a full-text index, most relevant first | Long text searched by its words, such as descriptions |
| `Engine` | A record that the model's search engine finds | Models that a search engine indexes |

The panel refuses to boot when a [client-side table](client-side.md#sort-and-search-in-the-browser) or a table with a [search method](#search-through-a-method-of-yours) sets a mode other than `Contains`.

### `Trigram`

On PostgreSQL the search matches through `immutable_unaccent(column)`, `unaccent` marked immutable so that an index may call it, and a `gin_trgm_ops` index of the `pg_trgm` extension over the same expression finds the rows that contain a word without reading every row. MySQL, MariaDB and SQLite have no trigram index, and match as `Contains` does. A column `without_search_folding()` reads every row, since an index of folded text can't find exact text.

The customers list, at a million customers, finds one by part of their email address:

```rust,standalone_crate
# use app::*;
# use halogen::table::{Table, TextColumn};
# use crate::models::Customer;
use halogen::table::SearchMode;

# fn table(table: Table<Customer>) -> Table<Customer> {
table
    .columns((TextColumn::new(Customer::email).searchable(),))
    .search_mode(SearchMode::Trigram)
# }
# fn main() {}
```

Its index needs a migration. PostgreSQL builds an index with no schema on its search path, so the function names `unaccent`'s schema:

```rust,standalone_crate {title="database/migrations/2026_12_10_000001_index_customers_email_trigram.rs"}
use laravel::db::{Driver, Transaction};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    if tx.driver() != Driver::Postgres {
        return Ok(());
    }
    for statement in [
        "CREATE EXTENSION IF NOT EXISTS pg_trgm",
        "CREATE OR REPLACE FUNCTION immutable_unaccent(text) RETURNS text \
         LANGUAGE sql IMMUTABLE PARALLEL SAFE STRICT \
         AS $$ SELECT public.unaccent('public.unaccent'::regdictionary, $1) $$",
        "CREATE INDEX customers_email_trigram ON customers \
         USING gin (immutable_unaccent(email) gin_trgm_ops)",
    ] {
        tx.query(statement).statement().await?;
    }
    Ok(())
}
# fn main() {}
```

### `FullText`

Finds each word, or quoted phrase, in a full-text index of the table's searchable text columns, which also matches a word's other forms: `speakers` finds "Bookshelf speaker". Relationship and other columns match as usual, and a record matches when either finds it. While the user hasn't picked a sort, the most relevant records come first. A column's own box searches as `Contains` does. Each database reads its own index:

- **PostgreSQL** reads the search with `websearch_to_tsquery` in the text search configuration that `search_language` names, `english` unless set, against the index that `full_text([..]).language(..)` creates over the searchable text columns, in the order the table names them.
- **MySQL and MariaDB** read it with `MATCH .. AGAINST` in boolean mode against a `FULLTEXT` index over the same columns, in the same order. A stop word or a word under three characters isn't required. InnoDB's index holds committed rows alone, so a test inside a transaction that never commits finds nothing through it.
- **SQLite** reads it in an FTS5 table named after the model's table, as `products_fts`, kept in step by triggers, whose `unicode61` tokenizer with `remove_diacritics 2` ignores case and accents.

```rust,standalone_crate
# use app::*;
# use halogen::table::{SearchMode, Table};
# use crate::models::Product;
# fn table(table: Table<Product>) -> Table<Product> {
table
    .searchable((Product::name, Product::description))
    .search_mode(SearchMode::FullText)
    .search_language("english")
# }
# fn main() {}
```

Its index, on each database:

```rust,standalone_crate {title="database/migrations/2026_12_10_000002_index_products_full_text.rs"}
use laravel::db::{Driver, Transaction};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    let columns = ["name", "description"];
    match tx.driver() {
        Driver::Postgres => {
            tx.schema()
                .alter("products", |table| {
                    table.full_text(columns).language("english");
                })
                .await
        }
        Driver::MySql | Driver::MariaDb => {
            tx.schema()
                .alter("products", |table| {
                    table.full_text(columns);
                })
                .await
        }
        Driver::Sqlite => {
            for statement in [
                "CREATE VIRTUAL TABLE products_fts USING fts5(name, description, \
                 content = 'products', content_rowid = 'id', \
                 tokenize = 'unicode61 remove_diacritics 2')",
                "CREATE TRIGGER products_fts_insert AFTER INSERT ON products BEGIN \
                 INSERT INTO products_fts (rowid, name, description) \
                 VALUES (new.id, new.name, new.description); END",
                "CREATE TRIGGER products_fts_delete AFTER DELETE ON products BEGIN \
                 INSERT INTO products_fts (products_fts, rowid, name, description) \
                 VALUES ('delete', old.id, old.name, old.description); END",
                "CREATE TRIGGER products_fts_update AFTER UPDATE ON products BEGIN \
                 INSERT INTO products_fts (products_fts, rowid, name, description) \
                 VALUES ('delete', old.id, old.name, old.description); \
                 INSERT INTO products_fts (rowid, name, description) \
                 VALUES (new.id, new.name, new.description); END",
                "INSERT INTO products_fts (products_fts) VALUES ('rebuild')",
            ] {
                tx.query(statement).statement().await?;
            }
            Ok(())
        }
    }
}
# fn main() {}
```

Relevance is no column a cursor can hold, so a full-text table that pages by cursor or scrolls infinitely stops the panel's boot.

### `Engine`

Hands the search to the search engine of a model that Laravel for Rust's search sets up: a `#[model(searchable)]` model that implements `Searchable`. The list reads up to 1,000 of the keys the engine finds (`MAX_ENGINE_RESULTS`) and keeps those its own query keeps, within the resource's scope, the tab and the filters, in the list's sort, so the engine never shows a record the list wouldn't. When the engine finds more, the total reads as that many and more, and a line under the table asks the user to refine the search.

The mode needs Halogen's `search` feature beside Laravel for Rust's own:

```toml {title="Cargo.toml"}
[dependencies]
halogen = { version = "0.1", features = ["search"] }
laravel-rust = { version = "0.3", features = ["database-postgres", "search"] }
```

Without the feature, a `table` that names `SearchMode::Engine` doesn't compile. See [Cargo features](../reference/cargo-features.md).

## Search through a method of yours

`search_using("name")` hands the search to the resource's method marked `#[search("name")]`, for a search that no mode covers, such as one in a JSON column or through a database function of your own. The method gets the whole input and adds conditions to the list's query:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use laravel::db::{Builder, any};

use crate::models::{Order, OrderPolicy, User};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((TextInput::new(Order::number).required(),))
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table
            .columns((TextColumn::new(Order::number),))
            .search_using("number_or_notes")
    }

    /// Order numbers are typed whole; notes are searched by any part.
    #[search("number_or_notes")]
    fn number_or_notes(
        query: Builder<Order>,
        _user: &User,
        search: &str,
    ) -> Builder<Order> {
        query.filter(any([
            Order::number.eq(search),
            Order::notes.like(format!("%{search}%")),
        ]))
    }
}
# fn main() {}
```

The searchable columns play no part in it, and the placeholder names no column. The panel refuses to boot when the table names a method the resource doesn't mark, when the resource marks one the table doesn't name, and when the table sets a `search_mode` beside it.

## Test a search

```rust,no_run,test_harness {title="tests/orders.rs"}
use app::admin::resources::OrderResource;
use app::models::{Order, User};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn staff_find_an_order_by_its_number(app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let wanted = create!(Order::factory() { number: "10263" }).await?;
    let other = create!(Order::factory() { number: "20481" }).await?;

    app.halogen()
        .search("10263")
        .index::<OrderResource>()
        .acting_as(&staff)
        .await
        .assert_halogen()
        .resource::<OrderResource>()
        .assert_can_see_table_records([&wanted.number])
        .assert_can_not_see_table_records([&other.number]);
    Ok(())
}
```

[Test tables](../testing/tables.md) covers column searches, sorts and the other modes.

## Troubleshooting

### The search box doesn't show

No column is `searchable()`, the table's `searchable((..))` is empty, and it has no `search_using`. A column that `visible_when` hides from the user doesn't count for that user either.

### "pho" doesn't find "Phở" on SQLite

SQLite's `LIKE` folds ASCII case alone. Use `SearchMode::FullText`, whose FTS5 index ignores accents.

### A full-text search on MySQL finds nothing in a test

InnoDB's full-text index holds committed rows alone. A test that runs in a transaction that never commits can't find its records through it.

## See also

- Reference: [`TextColumn`](text-column.md)
- Guide: [Keep large tables fast](large-tables.md)
- Guide: [Make records findable from global search](../resources/global-search.md)
- Testing: [Test tables](../testing/tables.md)
