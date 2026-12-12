---
title: Search a table
description: Configure global and column searches, folding, indexed search modes and resource-defined search methods.
type: how-to
related:
  - tables/column-basics
  - tables/large-tables
  - tables/custom-data
  - testing/tables
  - reference/databases
prerequisites:
  - tables
filament: searchable
---

Give staff a search box that finds records by their identifiers, names and descriptions, matched the way each column needs.

Before you start, declare a resource and its typed table as described in [Tables, queries and filters](index.md).

## Make a column searchable

Call `searchable()` on a visible text column, a `String` or an `Option<String>`, to give the table its search box. `Table::searchable((..))` adds columns that the table doesn't show, values other than text, which match by equality when a term parses as their type, and [a related record's columns](#search-a-related-records-column).

The server splits the input into words and quoted phrases. Every term must match at least one searchable column, and different terms may match different columns. The input is capped at 1,000 characters, and more than 50 terms are read as one piece. A match through a related record's foreign key reads up to 1,000 keys before it falls back to a subquery; other kinds of relation always use a subquery.

```rust,standalone_crate {title="src/admin/resources/orders.rs" preview="A list of orders, each #number beside its customer and its total in dollars, under the list's search box."}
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

## Search for the whole input

When staff type one identifier or phrase, call `without_split_search_terms()` in the resource's `table`. The whole input then makes one match rather than a condition per word.

```rust,standalone_crate
# use app::*;
# use halogen::table::{Table, TextColumn};
# use crate::models::Order;
# fn table(table: Table<Order>) -> Table<Order> {
table
    .columns((TextColumn::new(Order::notes).searchable(),))
    .without_split_search_terms()
# }
# fn main() {}
```

## Word the box and pace the search

`search_placeholder` says what the box searches, as literal text or a catalog key; by default it names the searchable columns. `search_debounce` sets how long the list waits after typing, 500 ms unless set. `search_on_blur()` searches when the box loses focus or on Enter instead.

```rust,standalone_crate {preview="Orders 10263, 10264 and 10265 beside their customer names under a Search by order number or customer box."}
# use app::*;
use halogen::table::{Table, TextColumn};
use crate::models::*;
use std::time::Duration;

fn table(table: Table<Order>) -> Table<Order> {
    table
        .columns((
            TextColumn::new(Order::number).searchable(),
            TextColumn::relationship(Order::customer, Customer::name)
                .label("Customer")
                .searchable(),
        ))
        .search_placeholder("Search by order number or customer")
        .search_debounce(Duration::from_millis(250))
}
# fn main() {}
```

## Ignore case and accents

The server folds case and accents as the database does: PostgreSQL through `unaccent`, MySQL through `utf8mb4_0900_ai_ci` and MariaDB through `utf8mb4_uca1400_ai_ci`. SQLite's contains matching folds ASCII case alone, and its full-text search folds accents through FTS5. A [client-side table](client-side.md) folds case and accents in the browser the same way, so "ha noi" finds **Hà Nội** there too.

On PostgreSQL, create the extension in a migration. For a code whose exact spelling matters, call `without_search_folding()` on its column.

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

`searchable_individually()` gives a shown column a box of its own, and `without_global_search()` keeps it out of the shared box. The URL carries each one, as `search_columns[email]`. Only a column that the user sees and that accepts its own search takes part.

A computed column names the stored columns that its box queries with `searchable_by`, since the value it shows is no column of the database.

```rust,standalone_crate {preview="Customers' emails and phones under the list's search box and two boxes of their own, Search Email and Search Phone."}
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

## Search a related record's column

In `Table::searchable`, a related record's column is the pair of its relation and the related model's column, written beside the model's own columns. The search matches it through the relation, as a searchable relationship column does, whether the table shows it or not: staff find an order by its customer's email while the list shows the customer's name.

```rust,standalone_crate
# use app::*;
# use halogen::table::{Table, TextColumn};
# use crate::models::{Customer, Order};
# fn table(table: Table<Order>) -> Table<Order> {
table
    .columns((TextColumn::new(Order::number).searchable(),))
    .searchable((Order::id, (Order::customer, Customer::email)))
# }
# fn main() {}
```

Write the relation as a path in the resource's `table`, as above. `#[halogen::resource]` names the column from it, as it names a relationship column, and the box's default placeholder calls it by both, "Customer email". A table built elsewhere panics with ``a table can't search a related record's column without its relation's name``, and a column of a model other than the relation's fails to compile.

## Choose a search mode

`search_mode` chooses how text matches. `Contains`, the default, matches a substring. `Trigram` matches a substring through a PostgreSQL index, `FullText` matches indexed words and ranks them, and `Engine` asks the model's search engine. Related and non-text columns keep their own matching. Boot refuses any mode but `Contains` beside a custom search method or on a client-side table.

### Trigram matching [#trigram]

`SearchMode::Trigram` serves substring lookups on a large PostgreSQL table. Index `immutable_unaccent(column)` with `gin_trgm_ops` from `pg_trgm`, the same expression the query uses. The other databases match as `Contains` does, and a column without search folding doesn't use the folded index.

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

### Full-text matching [#fulltext]

`SearchMode::FullText` matches words and phrases. Without a sort that the user chose, the most relevant records come first. A column's own box keeps matching as `Contains` does, and boot refuses relevance with cursor or infinite pagination.

PostgreSQL reads the input with `websearch_to_tsquery`, in `english` unless set, over an index of the same columns, in the same order and language. MySQL and MariaDB use `MATCH .. AGAINST` in boolean mode over a FULLTEXT index of those columns, with the engine's stop words and minimum word length. SQLite reads a `{table}_fts` table that triggers keep, tokenized by `unicode61` with `remove_diacritics 2`.

The index covers the searchable text columns that a user who sees every column searches. When `visible_for` withholds one of them from a user, that user's search matches the columns left to them as `Contains` does, in the table's default sort, and the list's schema reports `Contains` for them: MySQL and MariaDB read an index only over its whole column list, and a match in the withheld column would tell its value.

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

### Search-engine matching [#engine]

`SearchMode::Engine` searches a model that implements the framework's `Searchable` contract. It needs Halogen's `search` Cargo feature and the framework's search support; without the feature, the variant doesn't compile.

The table reads at most 1,000 keys from the engine, then applies the resource's scope, the filters, the tab and the sort. More matches than that show a capped result that asks the user to refine the search.

```toml {title="Cargo.toml"}
[dependencies]
halogen = { version = "0.2", features = ["search"] }
laravel-rust = { version = "0.3", features = ["database-postgres", "search"] }
```

## Search through a method of yours

`search_by` names a resource method marked `#[search]`, which receives the whole input and gives the conditions in place of the searchable columns. A name with no method, or a method that no table names, fails boot. The default placeholder names no columns here, so word it for what the method searches.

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
            .search_by("number_or_notes")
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

## Test a search

Search through the typed list helper, and assert the records it finds and those it leaves out, with the user's policy scope in the fixture. [Test tables](../testing/tables.md) covers a column's own box and the search modes.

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

## Troubleshooting

### The search box doesn't show

The user receives no searchable column, no `Table::searchable` declaration and no custom search method. A column withheld from the user gives them no search over it.

### "pho" doesn't find "Phở" on SQLite

SQLite's contains matching folds ASCII case alone. Use `SearchMode::FullText`, which folds accents through FTS5, when the list must find them.

### A full-text search on MySQL finds nothing in a test

InnoDB's full-text indexes hold committed rows, and a test's records stay inside its uncommitted transaction.

### A full-text search lists some users' results in the default sort

The table withholds a column of its index from those users, so their search matches as `Contains` does. Show the column to everyone who searches the list, or leave it out of the search.

## See also

- Reference: [TextColumn](text-column.md)
- How-to: [Search and sort loaded records in the browser](client-side.md)
- How-to: [Keep large tables fast](large-tables.md)
- Explanation: [Policies and record scopes](../concepts/authorization.md)
- Testing: [Test tables](../testing/tables.md)
