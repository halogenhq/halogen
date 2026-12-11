---
title: Search a table
description: Configure global and column searches, folding, indexed search modes and resource-defined search methods.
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

Give the team global and per-column search with matching rules and indexes suited to the list’s data.

Before you start: define a resource table as described in [Tables](index.md).

## Make a column searchable

`TextColumn::searchable()` enables the list's search box:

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

Column `searchable()` accepts `String` and `Option<String>`. A decimal column fails with "a search can't look in a column of type `Decimal`". `Table::searchable((..))` accepts other typed model columns too, including columns absent from the table.

The server splits input into words and quoted phrases. Each term must match a searchable column, and terms may match different columns. For example, `lena germany` can match a customer name and shipping country.

- Text values use substring matching.
- Relationship columns search related records. Foreign-key relations read up to 1,000 matching keys (`MAX_RELATED_MATCHES`) before filtering by those keys. Broader matches and other relation types use a subquery.
- Other values use equality when the term parses as their type.

Input is capped at 1,000 characters (`MAX_SEARCH_LENGTH`). Input with more than 50 terms (`MAX_SEARCH_TERMS`) is treated as one piece.

## Search for the whole input

Use `without_split_search_terms()` to match the input as a whole:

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

The default placeholder names searchable columns. `search_placeholder` accepts text or a catalog key; `search_debounce` sets the delay. Declare the columns that the placeholder tells users they can search:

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

The delay defaults to 500 ms. `search_on_blur()` waits for blur or Enter instead of a typing delay.

## Ignore case and accents

Server search folds case and accents according to the database:

- PostgreSQL uses `unaccent`. Shop's migration creates the extension:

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

- MySQL uses `utf8mb4_0900_ai_ci`; MariaDB uses `utf8mb4_uca1400_ai_ci`.
- SQLite `LIKE` folds ASCII case. Use FTS5-backed `FullText` search to fold accents on SQLite.

For identifiers requiring case-sensitive and accent-sensitive matches, declare `without_search_folding()`:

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

`searchable_individually()` adds an input for the column. Combine it with `without_global_search()` to exclude the column from global search:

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

The URL stores column input as `search_columns[email]=..`. Only visible columns declared for individual search accept it. Their searches use substring matching, or the trigram expression in `Trigram` mode.

For a computed value, `searchable_by` identifies the model columns to query. See [Relationship and aggregate columns](relationship-columns.md#textcolumncomputed).

## Choose a search mode

`search_mode` sets text matching and index use. Related and non-text columns keep their own rules.

| `SearchMode` | Matching | Suitable data |
|---|---|---|
| `Contains` | Substrings through `LIKE`, reading every row; the default | Up to some hundred thousand records |
| `Trigram` | Substrings through a PostgreSQL trigram index | Large lists searched by part of a word, such as an email address |
| `FullText` | Words through a full-text index, most relevant first | Descriptions and other long text |
| `Engine` | Records found by the model's search engine | Search-engine-indexed models |

Non-`Contains` modes fail at boot with a [client-side table](client-side.md#sort-and-search-in-the-browser) or a [custom search method](#search-through-a-method-of-yours).

### `Trigram`

PostgreSQL trigram search uses `immutable_unaccent(column)` and a `gin_trgm_ops` index from `pg_trgm`. Other databases use contains matching. Columns declaring `without_search_folding()` do not use the folded index.

Select the mode in the resource's `table`:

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

Index the same expression. Qualifying the `unaccent` schema lets index creation resolve the function:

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

Full-text search uses indexed words and phrases with database language rules. Results sort by relevance unless the user chooses a sort. Related and non-text matches can satisfy the search too; individual column inputs retain contains matching.

Declare the searchable columns, mode and language:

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

Create the matching index:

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

PostgreSQL uses `websearch_to_tsquery` with `search_language`, defaulting to `english`. The index must match the columns, their order and the language configuration. MySQL and MariaDB use boolean `MATCH .. AGAINST` with a matching `FULLTEXT` index; stop words and terms under three characters are not required. SQLite uses a trigger-maintained `{table}_fts` FTS5 table, with `unicode61` and `remove_diacritics 2` for folding.

Full-text relevance cannot combine with cursor or infinite pagination; the boot check rejects those combinations.

### `Engine`

Use the Laravel for Rust search engine of a `#[model(searchable)]` model implementing `Searchable`. Enable Halogen's `search` feature and the framework's search support:

```toml {title="Cargo.toml"}
[dependencies]
halogen = { version = "0.2", features = ["search"] }
laravel-rust = { version = "0.3", features = ["database-postgres", "search"] }
```

`SearchMode::Engine` fails to compile without the feature. See [Cargo features](../reference/cargo-features.md).

The list reads up to 1,000 engine keys (`MAX_ENGINE_RESULTS`), then applies resource scope, tab, filters and sort. When the engine finds more keys, the list reports a capped total and asks the user to refine the search.

## Search through a method of yours

Route the complete input to a `#[search]` resource method with `search_using`:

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

The method supplies conditions in place of declared searchable columns. Its default placeholder names no columns. Unpaired methods or declarations fail at boot, as does combining the method with a non-`Contains` mode.

## Test a search

Request a search and assert its returned records:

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

[Test tables](../testing/tables.md) covers individual column input and other modes.

## Troubleshooting

### The search box doesn't show

Declare a visible searchable column, add columns with `Table::searchable`, or supply `search_using`. Withheld columns cannot enable search for the requesting user.

### "pho" doesn't find "Phở" on SQLite

Contains matching folds ASCII case only. Choose `SearchMode::FullText` with an FTS5 index for accent folding.

### A full-text search on MySQL finds nothing in a test

InnoDB full-text indexes contain committed rows. Rows created inside an uncommitted test transaction are absent from that index.

## See also

- Reference: [`TextColumn`](text-column.md)
- Guide: [Keep large tables fast](large-tables.md)
- Guide: [Make records findable from global search](../resources/global-search.md)
- Testing: [Test tables](../testing/tables.md)
