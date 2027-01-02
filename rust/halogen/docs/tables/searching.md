# Searching

Choose what the search box looks through and keep it fast on large tables.

## Introduction

To add a search box to your [table](index.md), call `searchable` on the columns you want to search. Here, your team can find an order by its number or its customer's name:

```rs title="src/admin/resources/orders.rs" preview="A Search by Number or Customer box above orders 10263, 10264 and 10265 with their customers and totals."
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Customer, Order, OrderPolicy};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl halogen::ResourceHooks for OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((TextInput::new(Order::number).required(),))
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns((
            TextColumn::new(Order::number).searchable(),
            TextColumn::relationship(Order::customer, Customer::name)
                .label("Customer")
                .searchable(),
            TextColumn::new(Order::total).money("USD"),
        ))
    }
}
```

The search looks for text anywhere in a value, so "264" finds order 10264. It ignores capital letters and, on most databases, [accents](#accents-and-capital-letters).

Your team may press `/` to go to the search box and `Esc` to empty it.

Only a column that holds text can be searchable. To search a number or a date, [pass its field to the table](#searching-fields-without-a-column). Your team must then type the whole value.

## Searching several words

By default, Halogen looks for each word on its own, and every word must match somewhere. For example, "carter 10263" finds order 10263 when its customer is Ethan Carter. To keep some words together, your team may put them in double quotes.

To always look for the whole phrase, use `without_split_search_terms`:

```rs title="src/admin/resources/orders.rs"
table
    .columns([TextColumn::new(Order::notes).searchable()])
    .without_split_search_terms()
```

Halogen reads the first 1,000 characters of a search. If it holds more than 50 words, Halogen looks for the whole phrase.

## Searching fields without a column

You may search a field that your table doesn't show. Pass the fields to `searchable` on the table itself:

```rs title="src/admin/resources/orders.rs"
table
    .columns([TextColumn::new(Order::number).searchable()])
    .searchable((Order::id, Order::shipping_country))
```

The table still searches its own searchable columns.

### Searching a related record's column

You may also search a field of a related record by passing the relationship and the field together. In this example, your team can find an order by its customer's email address:

```rs title="src/admin/resources/orders.rs"
table
    .columns([TextColumn::new(Order::number).searchable()])
    .searchable((Order::id, (Order::customer, Customer::email)))
```

A tuple may hold up to 32 fields and relationships.

If the table shows the related field, make its [relationship column](relationship-columns.md) searchable instead.

## Giving a column its own search box

If one search box finds too much, you may give a column its own using `searchable_individually`:

```rs title="src/admin/resources/customers.rs" preview="A Search by Phone box above two more, Search by Email and Search by Phone, over two customers’ emails and phones."
TextColumn::new(Customer::email)
    .searchable_individually()
    .without_global_search(),
TextColumn::new(Customer::phone).searchable_individually(),
```

By default, the main search box still searches the column. To keep a column out of the main box, add `without_global_search`, as the email column does.

## Customizing the search box

If the box searches one or two columns, its placeholder names them. You may write your own using `search_placeholder`:

```rs title="src/admin/resources/orders.rs" preview="A Search by order number or note box above orders 10263, 10264 and 10265 with their notes."
table
    .columns((
        TextColumn::new(Order::number).searchable(),
        TextColumn::new(Order::notes).searchable(),
    ))
    .search_placeholder("Search by order number or note")
```

### Choosing when the search runs

By default, the table searches 500 milliseconds after the last key. You may change this delay using `search_debounce`:

```rs title="src/admin/resources/orders.rs"
table
    .columns([TextColumn::new(Order::number).searchable()])
    .search_debounce(Duration::from_millis(250))
```

If a search takes a while, you may wait until the user has finished typing. With `search_on_blur`, the table searches when the user presses `Enter` or leaves the box:

```rs title="src/admin/resources/orders.rs"
table
    .columns([TextColumn::new(Order::number).searchable()])
    .search_on_blur()
```

## Accents and capital letters

Your team doesn't need to type accents, so "pho" finds "Phở". How this works depends on your database:

- MySQL and MariaDB do this on their own. They compare one letter with one letter, so "strasse" doesn't find "Straße".
- PostgreSQL needs its `unaccent` extension.
- SQLite ignores the case of the letters A to Z only, and tells accents apart.

You may enable the PostgreSQL extension in a migration:

```rs title="database/migrations/0001_01_01_000002_create_unaccent_extension.rs"
use laravel::db::{Driver, Transaction};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    if tx.driver() == Driver::Postgres {
        tx.query("CREATE EXTENSION IF NOT EXISTS unaccent")
            .statement()
            .await?;
    }
    Ok(())
}
```

If capital letters and accents matter in a column, such as one that holds codes, use `without_search_folding`:

```rs title="src/admin/resources/products.rs"
TextColumn::new(Product::sku)
    .searchable()
    .without_search_folding(),
```

## Searching large tables

By default, the database reads every row to answer a search. If your searches become slow, you may choose a search mode that uses an index:

| To search for | Use |
|---|---|
| Part of a name, an email address or a code | [Trigram](#trigram), on PostgreSQL |
| Words in longer text | [Full text](#fulltext) |
| Anything, when you already run a search engine | [Your engine](#engine) |

Pass the mode to `search_mode`. The default is `SearchMode::Contains`.

### Trigram search

A trigram index helps PostgreSQL find part of a value without reading the whole table. The results are the same as in the default mode:

```rs title="src/admin/resources/customers.rs"
table
    .columns([TextColumn::new(Customer::email).searchable()])
    .search_mode(SearchMode::Trigram)
```

Then, create the index in a migration. The `immutable_unaccent` function lets the index ignore accents, as the search does:

```rs title="database/migrations/2026_12_10_000001_index_customers_email_trigram.rs"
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
        "ANALYZE customers",
    ] {
        tx.query(statement).statement().await?;
    }
    Ok(())
}
```

Create an index like this for each column you search. `ANALYZE` tells PostgreSQL what the index holds, and until it runs, the database may not use the index. On other databases, this mode works like the default one.

The command palette and a [relationship select](../forms/relationship-select.md) use the same indexes when they search these columns.

### Full-text search

Full-text search looks for words and puts the best matches first, until the user sorts the table. It finds a word by its start, so "head" finds "headphones" and "phones" doesn't. A quoted phrase, such as "head phones", matches whole words. On PostgreSQL the search also knows the language, so "running" finds "run". You may set the language using `search_language`:

```rs title="src/admin/resources/products.rs"
table
    .searchable((Product::name, Product::description))
    .search_mode(SearchMode::FullText)
    .search_language("english")
```

The default language is `english`, and only PostgreSQL uses it. It compares the roots of words, and "plan" is the root of "planning". A search for "planning" therefore finds "planet" too, and the unfinished "plannin" finds neither. To compare words as your team types them, set the language to `simple`, here and in the index below.

Next, create one index over all the text columns you search. Leave out any that use `without_search_folding`:

```rs title="database/migrations/2026_12_10_000002_index_products_full_text.rs"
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
```

On PostgreSQL, the index and the table must use the same language. If they differ, the database can't use the index. On SQLite, the search reads an FTS5 table named after yours with `_fts` at the end.

A few searches still look for part of a value, without the index:

- A related record's column always does, and so does a column outside the index.
- MySQL and MariaDB do for short words. They skip common words, such as "the", when you search for others too.
- The whole table does when a policy hides one of the indexed columns from the user.

Full-text search needs numbered or simple pages. The panel won't start if you combine it with [cursor pagination or infinite scroll](sorting-and-pagination.md#skipping-the-count).

### Storing the search vector

To rank the matches, PostgreSQL reads the text of each one again. If the text is long, you may store the result in a column of its own using `search_vector`:

```rs title="src/admin/resources/products.rs"
table
    .searchable((Product::name, Product::description))
    .search_mode(SearchMode::FullText)
    .search_language("english")
    .search_vector()
```

The column must be named `search_vector`. Create it in a migration with its own index:

```rs title="database/migrations/2026_12_10_000003_store_products_search_vector.rs"
use laravel::db::{Driver, Transaction};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    if tx.driver() != Driver::Postgres {
        return Ok(());
    }
    for statement in [
        "ALTER TABLE products ADD COLUMN search_vector tsvector GENERATED ALWAYS AS (\
         to_tsvector('english', coalesce(name, '')) \
         || to_tsvector('english', coalesce(description, ''))) STORED",
        "CREATE INDEX products_search_vector ON products USING gin (search_vector)",
    ] {
        tx.query(statement).statement().await?;
    }
    Ok(())
}
```

This method only works with full-text search, and other databases ignore it.

### Using a search engine

If Laravel already indexes your model in a search engine, your table may use the same index.

Turn on Halogen's `search` feature. Then pass your model's search function to the table, as in `search_engine(Product::search)`. This also chooses `SearchMode::Engine` for you.

The table reads the first 1,000 matches from the engine. If there are more, a message asks the user to refine the search. If a policy hides an indexed column from the user, the table searches the database instead.

## Writing your own search

If you need full control, use `search_with`. It gives you the query, the user and the text they typed. In this example, an order number must match exactly, while a note may match in part:

```rs title="src/admin/resources/orders.rs"
table
    .columns([TextColumn::new(Order::number)])
    .search_placeholder("Search by order number or note")
    .search_with(|query: Builder<Order>, _user: &User, search: &str| {
        query.filter(any([
            Order::number.eq(search),
            Order::notes.like(format!("%{search}%")),
        ]))
    })
```

Your function replaces the search over columns, so say in the placeholder what the box finds. Always narrow the query you receive and return it, so the resource's scope still applies. To accept either of two conditions, group them with `any`, as above.

If the panel has guests, their searches find nothing, since the function needs a user.

Your own search only works with the default search mode.

## Testing the search

You may check that a search finds one order and leaves out another:

```rs title="tests/orders.rs"
use app::admin::resources::OrderResource;
use app::models::{Order, User};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn staff_find_an_order_by_its_number(app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let wanted = create!(Order::factory() { number: "40263" }).await?;
    let other = create!(Order::factory() { number: "40481" }).await?;

    app.halogen()
        .search("40263")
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

## Available methods

These methods go on the table:

| Option | Method | Does |
|---|---|---|
| Extra fields | `searchable` | Search fields without a column, or a related record's fields. |
| Whole phrase | `without_split_search_terms` | Look for the typed text as one phrase. |
| Placeholder | `search_placeholder` | Change the text inside the search box. |
| Timing | `search_debounce`, `search_on_blur` | Change the delay, or wait for `Enter` or for the user to leave the box. |
| Mode | `search_mode` | Choose how the database finds matches. |
| Full text | `search_language`, `search_vector` | Set the PostgreSQL language or read a stored search vector. |
| Engine | `search_engine` | Search through Laravel's search engine. |
| Your own search | `search_with` | Write the query yourself. |

These methods go on a column:

| Option | Method | Does |
|---|---|---|
| Search | `searchable` | Include the column in the table's search box. |
| Own box | `searchable_individually` | Give the column a search box of its own. |
| Main box | `without_global_search` | Keep the column out of the main search box. |
| Exact text | `without_search_folding` | Tell capital letters and accents apart. |
