---
title: Search a table
description: Configure global and column searches, folding, indexed search modes, a model's search engine and a search closure of your own.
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

Let staff find an order by its number or its customer's name, and search other targets of the [resource's table](index.md) without giving each one a visible column.

## Make a column searchable

In `OrderResource::table`, `TextColumn::searchable` adds the order's number and the related customer's name to the search box, and `Table::searchable` adds the order's ID and shipping country. The dollar total stays out of the search.

::include[../../../rust/examples/shop/docs/tables/src/search.rs#tables/search/1]{meta='title="src/admin/resources/orders.rs" preview="A list of orders, each #number beside its customer and its total in dollars, under the list’s search box."'}

A searchable text column holds a `String` or an `Option<String>`. Any other type matches a term that parses as that type and equals the value.

The server splits up to 1,000 characters into words and quoted phrases, and every term must match somewhere: one may match the customer and another the order's number. Past 50 terms, the server searches for the input as one piece.

## Search for the whole input

For a phrase that must occur whole in the notes, `Table::without_split_search_terms` searches for the input as it is.

::include[../../../rust/examples/shop/docs/tables/src/search.rs#tables/search/2]

## Word the box and pace the search

The default placeholder names the search's targets. `Table::search_placeholder` takes words or a catalog's key, and this `table` names the two targets and shortens the pause after typing from 500 ms to 250 ms with `std::time::Duration`.

::include[../../../rust/examples/shop/docs/tables/src/search.rs#tables/search/3]{meta='preview="Orders 10263, 10264 and 10265 beside their customer names under a Search by order number or customer box."'}

`search_on_blur()` waits until the user leaves the box or presses `Enter`.

## Ignore case and accents

PostgreSQL folds through `unaccent`, MySQL through `utf8mb4_0900_ai_ci` and MariaDB through `utf8mb4_uca1400_ai_ci`. SQLite folds the case of ASCII letters in a substring match, and its FTS5 search may fold accents. A [browser table](client-side.md) ignores case and accents, so `ha noi` matches **Hà Nội**.

Install `unaccent` in a migration, whose driver check skips the statement on other databases.

::include[../../../rust/examples/shop/docs/tables/src/search.rs#tables/search/4]{meta='title="database/migrations/0001_01_01_000002_create_unaccent_extension.rs"'}

For product codes, `without_search_folding()` on the searchable SKU column leaves the spelling to the database's comparison.

::include[../../../rust/examples/shop/docs/tables/src/search.rs#tables/search/5]

## Give a column its own search box

These columns of `Table<Customer>` each offer a search box of their own. `without_global_search()` keeps the email out of the shared box, while the phone takes both searches.

::include[../../../rust/examples/shop/docs/tables/src/search.rs#tables/search/6]{meta='preview="Customers’ emails and phones under the list’s search box and two boxes of their own, Search Email and Search Phone."'}

The URL carries each column's terms under a key such as `search_columns[email]`, for a column that the user receives and that takes its own search. A computed column names the stored values to search with `searchable_by`.

## Search a related record's column

`Table::searchable` takes a relation and a column of its target as a pair. This orders table shows the order's number alone, and also searches its ID and its customer's email.

::include[../../../rust/examples/shop/docs/tables/src/search.rs#tables/search/7]

Write `Order::customer` itself in the resource's `table` method, whose path the macro reads to name the target **Customer email**. Without that name, the builder panics with `a table can't search a related record's column without its relation's name`, and a column of the wrong model doesn't compile.

A foreign key's search reads up to 1,000 related keys before it filters through a subquery instead, and other relations filter through a subquery from the start.

## Choose a search mode

`Table::search_mode` matches substrings in `SearchMode::Contains` by default. The other modes change how the model's text columns match, while related and non-text targets keep their own rules. A browser table and a `search_with` closure need `Contains`, which the boot checks.

### Trigram matching [#trigram]

`SearchMode::Trigram` searches substrings through an index on PostgreSQL. This customer table searches the email.

::include[../../../rust/examples/shop/docs/tables/src/search.rs#tables/search/8]

After `unaccent`, enable `pg_trgm` and index the expression that the search uses: the migration defines `immutable_unaccent` and builds a GIN index of the folded email with `gin_trgm_ops`.

::include[../../../rust/examples/shop/docs/tables/src/search.rs#tables/search/9]{meta='title="database/migrations/2026_12_10_000001_index_customers_email_trigram.rs"'}

A column that opts out of folding can't use that folded index, and other databases match substrings as `Contains` does.

### Full-text matching [#fulltext]

For words and phrases in products' names and descriptions, `SearchMode::FullText` lists the most relevant records first, unless the user chooses a sort. A record found only through a target outside the index, such as a related record's name, follows them in the table's default sort. Each column's own box keeps matching substrings, and the boot refuses relevance with cursor or infinite paging.

::include[../../../rust/examples/shop/docs/tables/src/search.rs#tables/search/10]

Index the same columns in the same order, with the index that the migration chooses for its driver.

::include[../../../rust/examples/shop/docs/tables/src/search.rs#tables/search/11]{meta='title="database/migrations/2026_12_10_000002_index_products_full_text.rs"'}

PostgreSQL searches with `websearch_to_tsquery` in the index's language, `english` by default. MySQL and MariaDB match `MATCH ... AGAINST` in boolean mode, with the index's stop words and shortest word. SQLite searches `products_fts`, whose triggers keep it current and whose rebuild includes the existing products.

PostgreSQL's index finds the words, but ranking a record parses its text again, which a search with many matches in long text spends most of its time on. `Table::search_vector` reads the parsed words from the table's `search_vector` column instead, and changes nothing on other databases.

::include[../../../rust/examples/shop/docs/tables/src/search.rs#tables/search/stored-vector]

A migration adds that column in place of the full-text index. PostgreSQL rewrites the table once to fill it and keeps it current on each save. Name every column that the list searches in full, in the search's language, and leave `search_vector` out of the model.

::include[../../../rust/examples/shop/docs/tables/src/search.rs#tables/search/stored-vector-migration]{meta='title="database/migrations/2026_12_16_000001_store_products_search_vector.rs"'}

When `visible_for` withholds an indexed column, the schema reports `Contains` to that user, whose search looks in the other columns in the default order, so that a match in the hidden column tells nothing of its contents.

### Search-engine matching [#engine]

`Table::search_engine` hands the search to the model's search engine: it takes the query that `#[model(searchable)]` gives the model, as `search_engine(Product::search)`, and sets `SearchMode::Engine`. It comes with Halogen's `search` feature, which enables laravel-rust's own.

```toml {title="Cargo.toml"}
[dependencies]
halogen = { version = "0.4", features = ["search"] }
laravel-rust = { version = "0.4", features = ["database-postgres"] }
```

Keep a searchable column on the table, which shows the box.

The engine gives up to 1,000 keys, and the server applies the resource's scope, the tab, the filters and the sort to their records. Past that, the list asks the user to narrow the search. The panel's global search asks the engine too, when the user may search each text field of its index.

The engine matches a word in each field that the model marks for its text, as `#[search]` does, whether or not it's a searchable column, so what it finds could tell the value of a column that the user doesn't see. When `visible_for` withholds such a column from a user, the schema reports `Contains` and their search matches substrings in the searchable columns that they see, in the list, its exports and a run on every matching record. So does everyone's when the column is `hidden`. A column that only a withheld computed column searches counts as withheld too.

A marked field that the table never declares stays with the engine: mark only text that every searcher of the list may learn, or declare the field as a column with its policy.

A table that sets `search_mode(SearchMode::Engine)` without `search_engine` names no engine, which the boot refuses.

## Search through a closure of yours

`Table::search_with` replaces the searchable columns with a closure that takes the `Builder<Order>`, the panel's user and the whole search as `&str`. This one keeps the orders whose number equals the input or whose notes match it as a `LIKE` pattern.

::include[../../../rust/examples/shop/docs/tables/src/search.rs#tables/search/13]{meta='title="src/admin/resources/orders.rs"'}

The closure gives the search's conditions, and the table shows its search box without a searchable column. `search_placeholder` tells users what to enter, since the default can't name the closure's targets.

The panel refuses to boot when the closure's user isn't the panel's user type, or when the table also sets a search mode other than `Contains`. A guest's search runs no closure, and finds a guest no record.

## Test a search

Request the list as staff with [the table test helpers](../testing/tables.md). The test imports `app::admin::resources::OrderResource`, searches for `40263`, and checks that the matching number shows and `40481` doesn't.

::include[../../../rust/examples/shop/docs/tables/tests/samples/search.rs#tables/search/14]{meta='title="tests/orders.rs"'}

Order numbers are unique, and the seed numbers its orders from `10001` to `10320`, so the test's numbers stay clear of them.

## Troubleshooting

### The search box doesn't show

Check what the user can see: the list needs a searchable column, a table's search target or a `search_with` closure, and a column that a policy hides gives that user no target.

### "pho" doesn't find "Phở" on SQLite

SQLite's substring search folds only the case of ASCII letters. For accents, use the FTS5 tokenizer of the [full-text migration](#fulltext).

### A full-text search on MySQL finds nothing in a test

Check when the test commits: InnoDB's full-text indexes read committed rows, so a fixture inside the test's open transaction stays out of the index.

### A full-text search lists some users' results in the default sort

Check who sees each indexed column. Withholding one makes those users' search match substrings, so keep the index and the search to the columns that every searcher may read to keep the relevance order.

### An engine search misses a typo for some users

Check who sees the column of each marked field. Those from whom the table withholds one search substrings in the columns that they see, without the engine's typo tolerance. To keep the engine for everyone, remove the field's `#[search]` and rebuild the index with `search:delete-index`, `search:index` and `search:import`, since its documents hold the text until then.

## See also

- Reference: [TextColumn](text-column.md)
- How-to: [Search and sort loaded records in the browser](client-side.md)
- How-to: [Keep large tables fast](large-tables.md)
- Explanation: [Policies and record scopes](../concepts/authorization.md)
- Testing: [Test tables](../testing/tables.md)
