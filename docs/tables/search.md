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

Let the team find records through global or per-column search, with a search mode suited to the data.

Before you start: declare a resource table as described in [Tables](index.md).

## Make a column searchable

Add `searchable()` to a text column to display the list search box:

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

Column `searchable()` requires `String` or `Option<String>`. Applying it to a decimal fails with "a search can't look in a column of type `Decimal`". `Table::searchable((..))` also accepts other typed model columns, including ones the table doesn't display.

The server splits input into words and quoted phrases. Each term must match at least one searchable column; different terms can match different columns. For example, `lena germany` can match a customer name and shipping country.

- Text columns use substring matching.
- Relationship columns search related records. For foreign-key relations, up to 1,000 matching keys (`MAX_RELATED_MATCHES`) are read before filtering by those keys. Broader matches and other relation types use a subquery.
- Other columns compare equality when the term parses as their value type.

Input is limited to 1,000 characters (`MAX_SEARCH_LENGTH`). More than 50 terms (`MAX_SEARCH_TERMS`) are treated as one piece.

## Search for the whole input

Set `split_search_terms(false)` to match the complete input:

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

The default placeholder names the searchable columns. Set `search_placeholder` with text or a catalog key, and `search_debounce` with a duration:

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

The default debounce is 500 ms. `search_on_blur()` waits for blur or Enter instead.

## Ignore case and accents

Default server search folds case and accents where the database supports it:

- PostgreSQL uses `unaccent`. Shop creates the extension in its migration:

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
- SQLite's `LIKE` folds ASCII case. For accent folding on SQLite, use the FTS5-backed `FullText` mode.

Use `without_search_folding()` on identifiers that need case-sensitive and accent-sensitive matching:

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

Use `searchable_individually()` for a separate column input. Add `without_global_search()` to exclude it from the global box:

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

The URL stores the input as `search_columns[email]=..`. Only visible columns declared for individual search accept it. Individual searches use substring matching, with the trigram expression in `Trigram` mode.

For computed values, `searchable_by` declares the underlying columns to query. See [Relationship and aggregate columns](relationship-columns.md#textcolumncomputed).

## Choose a search mode

`search_mode` chooses how searchable text columns match and which index they can use. Related and non-text columns retain their matching rules.

| `SearchMode` | A word matches | Suits |
|---|---|---|
| `Contains` | Text that contains it, through `LIKE`, which reads every row: the default | Up to some hundred thousand records |
| `Trigram` | Text that contains it, through a trigram index on PostgreSQL | Large tables searched by part of a word, such as an email address |
| `FullText` | A word of the text, through a full-text index, most relevant first | Long text searched by its words, such as descriptions |
| `Engine` | A record that the model's search engine finds | Models that a search engine indexes |

Non-`Contains` modes fail at boot on a [client-side table](client-side.md#sort-and-search-in-the-browser) or alongside a [custom search method](#search-through-a-method-of-yours).

### `Trigram`

On PostgreSQL, trigram search uses `immutable_unaccent(column)` with a `gin_trgm_ops` index from `pg_trgm`. Other databases fall back to contains matching. Columns with `without_search_folding()` do not use the folded index.

Set the mode in the resource's `table`:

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

Create an index over the same expression. The function qualifies the `unaccent` schema so index creation can resolve it:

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

Full-text search matches words and phrases through an index and uses database language rules. Without a user-selected sort, results order by relevance. Related and non-text matches can also satisfy the search. Individual column boxes retain contains matching.

Configure the searchable text columns and mode:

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

PostgreSQL uses `websearch_to_tsquery` with `search_language`, which defaults to `english`. Its index must use the same columns, order and language configuration. MySQL and MariaDB use boolean `MATCH .. AGAINST` with a matching `FULLTEXT` index; stop words and terms under three characters are not required. SQLite uses a `{table}_fts` FTS5 table maintained by triggers, with `unicode61` and `remove_diacritics 2` for folding.

Full-text relevance is incompatible with cursor and infinite pagination; those combinations fail at boot.

### `Engine`

Use the Laravel for Rust search engine configured for a `#[model(searchable)]` model implementing `Searchable`. Enable Halogen's `search` feature alongside the framework's search support:

```toml {title="Cargo.toml"}
[dependencies]
halogen = { version = "0.1", features = ["search"] }
laravel-rust = { version = "0.3", features = ["database-postgres", "search"] }
```

Without the feature, `SearchMode::Engine` does not compile. See [Cargo features](../reference/cargo-features.md).

The list reads at most 1,000 engine keys (`MAX_ENGINE_RESULTS`) and applies its resource scope, tab, filters and sort. If the engine finds more, the list reports a capped total and asks the user to refine the search.

## Search through a method of yours

Use `search_using` to route the complete input through a resource method marked `#[search]`:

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

The method supplies search conditions instead of the declared searchable columns. Its placeholder names no column. Unpaired declarations or methods fail the boot check, as does combining the method with a non-`Contains` mode.

## Test a search

Request the search and assert the returned records:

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

[Test tables](../testing/tables.md) covers column searches and other search modes.

## Troubleshooting

### The search box doesn't show

Declare a visible searchable column, add model columns through `Table::searchable`, or provide `search_using`. Withheld columns cannot enable search for that user.

### "pho" doesn't find "Phở" on SQLite

Contains search folds ASCII case only. Use `SearchMode::FullText` with its FTS5 index for accent folding.

### A full-text search on MySQL finds nothing in a test

InnoDB full-text indexes contain committed rows. Records created in an uncommitted test transaction do not appear in that index.

## See also

- Reference: [`TextColumn`](text-column.md)
- Guide: [Keep large tables fast](large-tables.md)
- Guide: [Make records findable from global search](../resources/global-search.md)
- Testing: [Test tables](../testing/tables.md)
