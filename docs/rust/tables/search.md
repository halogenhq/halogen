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

Expose search inputs that match the store's identifiers, names and descriptions with the database strategy each needs.

Before you start, declare a resource and its typed table as described in [Tables, queries and filters](index.md).

## Make a column searchable

Call `searchable()` on a visible text column to enable table search. It accepts `String` and `Option<String>`. `Table::searchable((..))` also accepts typed columns absent from the table, non-text values, which use equality when a term parses as their type, and [a related record's columns](#search-a-related-records-column).

The server splits input into words and quoted phrases. Every term must match at least one searchable column; different terms can match different columns. Input is limited to 1,000 characters. More than 50 terms are treated as one piece. Related foreign-key matches use up to 1,000 keys before falling back to a subquery; other relation kinds use a subquery.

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

Call `without_split_search_terms()` in the resource's `table` when the entire input is one identifier or phrase. It then becomes one match rather than independent word conditions.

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

Set `search_placeholder` to describe searchable data, using literal text or a catalog key. The default names searchable columns. `search_debounce` sets the typing delay, which defaults to 500ms. `search_on_blur()` instead submits on blur or Enter.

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

Server search folds text according to the database. PostgreSQL uses `unaccent`; MySQL uses `utf8mb4_0900_ai_ci`; MariaDB uses `utf8mb4_uca1400_ai_ci`. SQLite contains matching folds ASCII case only. SQLite full-text search uses FTS5 for accent folding.

Create the PostgreSQL extension in a migration. For codes whose exact spelling matters, apply `without_search_folding()` to that column.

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

Use `searchable_individually()` for an input tied to one displayed column. Add `without_global_search()` if it should stay out of the shared input. The URL carries `search_columns[email]`, for example. Only visible declarations accepting individual search participate.

Computed values use `searchable_by` to identify stored columns to query. Their displayed value is not itself a database column.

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

Write a related record's column in `Table::searchable` as the pair of its relation and the related model's column, beside the model's own columns. The search matches it through the relation, as a searchable relationship column does, whether or not the table shows it: staff find an order by its customer's email while the list shows the customer's name.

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

Write the relation as a path in the resource's `table`, as above: `#[halogen::resource]` names the column from it, as it names a relationship column, and the search box's default placeholder names it after both, "Customer email". A table built elsewhere panics with ``a table can't search a related record's column without its relation's name``. A column of another model than the relation's fails to compile.

## Choose a search mode

Set `search_mode` for text matching. `Contains` uses substring matching and is the default. `Trigram` uses a PostgreSQL substring index. `FullText` uses indexed words and relevance. `Engine` delegates to the model's search engine. Related and non-text columns retain their own matching rules. A custom search method or browser table rejects non-Contains modes at boot.

### Trigram matching [#trigram]

Select `SearchMode::Trigram` for substring lookups on large PostgreSQL tables. Index `immutable_unaccent(column)` with `gin_trgm_ops` from `pg_trgm`; the expression must match the query. Other databases fall back to contains matching. Columns with search folding disabled do not use the folded index.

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

Select `SearchMode::FullText` for words and phrases. With no explicit user sort, results use relevance. Individual column searches retain contains matching. Cursor and infinite pagination reject relevance ordering at boot.

PostgreSQL uses `websearch_to_tsquery`; the default language is `english`. Its index must match the declared columns, order and language. MySQL and MariaDB use boolean `MATCH .. AGAINST` with a matching FULLTEXT index; stop words and short terms follow engine rules. SQLite uses a trigger-maintained `{table}_fts` table with `unicode61` and `remove_diacritics 2`.

The index covers the searchable text columns of a user who sees every column. When `visible_for` withholds one of them from a user, that user's search matches the columns left to them as Contains does, in the table's default sort: MySQL and MariaDB read an index only over its whole column list, and a match in the withheld column would tell its value. The list's schema then reports Contains for that user.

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

Select `SearchMode::Engine` for a model implementing the framework's `Searchable` contract. Enable Halogen's `search` Cargo feature and framework search support. Without the feature, the variant does not compile.

The table reads at most 1,000 engine keys, then applies resource scope, filters, tab and sort. More matches produce a capped result and a request to refine the search.

```toml {title="Cargo.toml"}
[dependencies]
halogen = { version = "0.2", features = ["search"] }
laravel-rust = { version = "0.3", features = ["database-postgres", "search"] }
```

## Search through a method of yours

Pair `search_by` with a resource method marked `#[search]`. It receives the complete input and supplies conditions instead of the declared searchable columns. Unpaired declarations and methods fail boot. The default placeholder names no columns, so choose wording for the method's actual behavior.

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

Send a search through the typed list helper and assert returned record keys as well as nonmatches. Include the user's policy scope in the fixture. [Test tables](../testing/tables.md) covers individual inputs and search modes.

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

Check whether the requesting user receives a searchable column, a `Table::searchable` declaration or a custom search method. Withheld columns cannot enable a query operation.

### "pho" doesn't find "Phở" on SQLite

Contains matching on SQLite folds ASCII case. Use FTS5-backed FullText search when the list must fold accents.

### A full-text search on MySQL finds nothing in a test

InnoDB full-text indexes read committed rows. Records inside an uncommitted test transaction are absent from the full-text index.

### A full-text search lists some users' results in the default sort

The table withholds a column of its index from those users, so their search matches as Contains does. Show the column to everyone who searches the list, or leave it out of the search.

## See also

- Reference: [TextColumn](text-column.md)
- How-to: [Keep large tables fast](large-tables.md)
- Explanation: [Policies and record scopes](../concepts/authorization.md)
- Testing: [Test tables](../testing/tables.md)
