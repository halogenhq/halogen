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

Let staff find an order by its number or its customer's name, and search other columns of the [resource's table](index.md) without giving each one a visible column.

## Make a column searchable

In `OrderResource::table`, `TextColumn::searchable` adds the order's number and the related customer's name to the search box. `Table::searchable` adds the order's ID and shipping country, which no column shows. The dollar total stays out of the search.

::include[../../../rust/examples/shop/docs/tables/src/search.rs#tables/search/1]{meta='title="src/admin/resources/orders.rs" preview="A list of orders, each #number beside its customer and its total in dollars, under the list’s search box."'}

A searchable text column holds a `String` or an `Option<String>`, and `searchable` on any other type doesn't compile. `Table::searchable` takes columns of any type: one that isn't text, such as the ID, matches a term that decodes as its type and equals its value, so `263` finds order 263 and `abc` finds none.

The server cuts the input to 1,000 characters and splits it into words and quoted phrases. Every term must match somewhere: one may match the customer and another the order's number. Past 50 terms, the server searches for the input as one piece.

## Search for the whole input

For a phrase that must occur whole in the notes, `Table::without_split_search_terms` searches for the input as it is.

::include[../../../rust/examples/shop/docs/tables/src/search.rs#tables/search/2]

## Word the box and pace the search

The default placeholder names the search's columns, as **Search Number or Customer**. `Table::search_placeholder` takes words or a catalog's key. This `table` names its two columns in its own words, and `search_debounce` shortens the pause after the last keystroke from 500 ms to 250 ms. It takes a length of time, a `std::time::Duration` or a `Span`, and a negative one counts as zero.

::include[../../../rust/examples/shop/docs/tables/src/search.rs#tables/search/3]{meta='preview="Orders 10263, 10264 and 10265 beside their customer names under a Search by order number or customer box."'}

For a search that costs the database much, `search_on_blur()` waits until the user leaves the box or presses `Enter`.

## Ignore case and accents

A searchable text column ignores case and accents, so `pho` finds **Phở**:

| Database | Folds through |
|---|---|
| PostgreSQL | `unaccent` |
| MySQL | the `utf8mb4_0900_ai_ci` collation |
| MariaDB | the `utf8mb4_uca1400_ai_ci` collation |
| SQLite | `LIKE`, which folds the case of ASCII letters alone. Its FTS5 search may fold accents. |

A [browser table](client-side.md) folds case and accents itself, so `ha noi` matches **Hà Nội**.

Install `unaccent` in a migration, whose driver check skips the statement on other databases.

::include[../../../rust/examples/shop/docs/tables/src/search.rs#tables/search/4]{meta='title="database/migrations/0001_01_01_000002_create_unaccent_extension.rs"'}

For product codes, `without_search_folding()` on the searchable SKU column tells case and accents apart.

::include[../../../rust/examples/shop/docs/tables/src/search.rs#tables/search/5]

## Give a column its own search box

These columns of `Table<Customer>` each take `searchable_individually()`, which puts a search box under the column's header. `without_global_search()` keeps the email out of the shared box, while the phone takes both searches.

::include[../../../rust/examples/shop/docs/tables/src/search.rs#tables/search/6]{meta='preview="Customers’ emails and phones under the list’s search box and two boxes of their own, Search Email and Search Phone."'}

The URL carries each column's terms under a key such as `search_columns[email]`, for a column that the user sees and that has its own search. A computed column names the stored columns to search with `searchable_by`.

## Search a related record's column

`Table::searchable` takes a relation and a column of its target as a pair. This orders table shows the order's number alone, and also searches its ID and its customer's email.

::include[../../../rust/examples/shop/docs/tables/src/search.rs#tables/search/7]

Write the pair in the `table` method of a `#[halogen::resource]`, whose macro reads the relation's path to name the target **Customer email**. Elsewhere the builder has no name for it, and panics with `a table can't search a related record's column without its relation's name`. A column of another model doesn't compile.

Any relation to one model works: a polymorphic one, such as a `#[morph_many]`, keeps the related rows whose type column names the list's model, and a through one reads the intermediate model's table. A `#[morph_to]` relation relates records of several models, so a pair over one doesn't compile.

When the related model's resource [soft-deletes](../../resources/soft-deletes.md#keep-the-trash-out-of-related-data) its records, the search looks outside its trash, in the list, its exports and a run on every matching record. Through a `#[belongs_to]` relation it also finds a record in the trash, since the order still shows that customer.

Through a `#[belongs_to]` relation, a term reads up to 1,000 matching keys of the related records, in every mode, and the foreign key's index finds the orders. Past 1,000, a subquery finds them. Through any other relation, the term first looks for one matching related record, and a relation without one leaves the search. A relation with a match finds the orders through a subquery that relates each order to its records, which SQLite checks for each order.

## Choose a search mode

`Table::search_mode` takes a `SearchMode`, `Contains` by default, which matches substrings. The other modes change how the model's own text columns match. A related record's column keeps matching substrings, and a column of another type keeps matching its value.

A [browser table](client-side.md) and a [`search_with` closure](#search-through-a-closure-of-yours) search in `Contains` alone, and the panel refuses to boot with another mode.

### Trigram matching [#trigram]

`SearchMode::Trigram` matches substrings through an index on PostgreSQL. This customer table searches the email.

::include[../../../rust/examples/shop/docs/tables/src/search.rs#tables/search/8]

After `unaccent`, enable `pg_trgm` and index the expression that the search uses: the migration defines `immutable_unaccent` and builds a GIN index of the folded email with `gin_trgm_ops`.

::include[../../../rust/examples/shop/docs/tables/src/search.rs#tables/search/9]{meta='title="database/migrations/2026_12_10_000001_index_customers_email_trigram.rs"'}

A column with `without_search_folding()` can't use that folded index. Other databases match substrings as `Contains` does.

### Full-text matching [#fulltext]

For words and phrases in products' names and descriptions, `SearchMode::FullText` lists the most relevant records first, until the user chooses a sort. A record found only through a column outside the index, such as a related record's name, follows them in the table's default sort. Each column's own box keeps matching substrings.

::include[../../../rust/examples/shop/docs/tables/src/search.rs#tables/search/10]

Index the same columns in the same order, with the index that the migration chooses for its driver.

::include[../../../rust/examples/shop/docs/tables/src/search.rs#tables/search/11]{meta='title="database/migrations/2026_12_10_000002_index_products_full_text.rs"'}

| Database | Search |
|---|---|
| PostgreSQL | `websearch_to_tsquery` in the configuration that `search_language` names, `english` by default, which matches the index's |
| MySQL, MariaDB | `MATCH ... AGAINST` in boolean mode, over the words that InnoDB's index holds by default: three to 84 characters and no stop word |
| SQLite | The `products_fts` table, whose triggers keep it current and whose rebuild includes the existing products |

InnoDB's index leaves out `go`, and both halves of `1.92`. A term with no word in the index matches the records whose indexed columns contain its text, and the other terms still read the index. A stop word counts only when the search has nothing else.

Relevance can't page by a cursor. A full-text table with `cursor_paginate()` or `infinite_scroll()` fails the boot:

```text
ProductResource orders what its full-text search finds by relevance, which `cursor_paginate()` can't page by: remove `search_mode(SearchMode::FullText)` or `cursor_paginate()`
```

PostgreSQL's index finds the words, but ranking a record parses its text again, and a search with many matches in long text spends most of its time there. `Table::search_vector` reads the parsed words from the table's `search_vector` column instead, and changes nothing on other databases. Outside `SearchMode::FullText`, it fails the boot.

::include[../../../rust/examples/shop/docs/tables/src/search.rs#tables/search/stored-vector]

A migration adds that column in place of the full-text index. PostgreSQL rewrites the table once to fill it, and keeps it current on each save. Name every column that the list searches, in the search's language, and leave `search_vector` out of the model.

::include[../../../rust/examples/shop/docs/tables/src/search.rs#tables/search/stored-vector-migration]{meta='title="database/migrations/2026_12_16_000001_store_products_search_vector.rs"'}

When `visible_for` withholds an indexed column from a user, the schema reports `Contains` to that user. Their search matches substrings in the other columns, in the default sort, so a match in the hidden column tells nothing of its contents.

### Search-engine matching [#engine]

`Table::search_engine` hands the search to the model's search engine and sets `SearchMode::Engine`. It takes the query that `#[model(searchable)]` gives the model, as `search_engine(Product::search)`, and comes with Halogen's `search` feature, which enables laravel-rust's own.

```toml {title="Cargo.toml"}
[dependencies]
halogen = { version = "0.4", features = ["search"] }
laravel-rust = { version = "0.4", features = ["database-postgres"] }
```

Keep a searchable column on the table, which shows the box. The engine gives up to 1,000 keys, and the server applies the resource's scope, the tab, the filters and the sort to their records. Past 1,000, the list asks the user to narrow the search. The panel's [global search](../../resources/global-search.md) asks the engine too, when the user may search each text field of its index.

The engine matches a word in each field that the model marks as text, with `#[search]`, `#[search(prefix)]` or `#[search(full_text)]`, whether or not a searchable column shows it. What it finds could then tell the value of a column that the user doesn't see:

- When `visible_for` withholds such a column from a user, the schema reports `Contains` to them.
- Their search matches substrings in the searchable columns that they see, in the list, its exports and a run on every matching record.
- Everyone's search does when the column is `hidden`.
- A column that only a withheld computed column searches counts as withheld.

A marked field that the table never declares stays with the engine. Mark only text that every searcher of the list may learn, or declare the field as a column with its policy.

A table that sets `search_mode(SearchMode::Engine)` without `search_engine` names no engine, and fails the boot.

## Search through a closure of yours

`Table::search_with` replaces the searchable columns with a closure that takes the `Builder<Order>`, the panel's user and the whole search as `&str`. This one keeps the orders whose number equals the input or whose notes match it as a `LIKE` pattern.

::include[../../../rust/examples/shop/docs/tables/src/search.rs#tables/search/13]{meta='title="src/admin/resources/orders.rs"'}

The closure gives the search's conditions, and the table shows its search box without a searchable column. Set `search_placeholder` to tell users what to enter, since the default can't name the closure's targets.

The panel refuses to boot when the closure's user isn't the panel's user type, or when the table also sets a search mode other than `Contains`. A guest's search runs no closure and finds no record.

## Test a search

Request the list as staff with [the table test helpers](../testing/tables.md). The test imports `app::admin::resources::OrderResource`, searches for `40263`, and checks that the matching number shows and `40481` doesn't.

::include[../../../rust/examples/shop/docs/tables/tests/samples/search.rs#tables/search/14]{meta='title="tests/orders.rs"'}

Order numbers are unique, and the seed numbers its orders from `10001` to `10320`, so the test's numbers stay clear of them.

## Troubleshooting

### The search box doesn't show

Check what the user can see. The list needs a searchable column, a table's search column or a `search_with` closure, and a column that a policy withholds gives that user nothing to search.

### "pho" doesn't find "Phở" on SQLite

SQLite's substring search folds only the case of ASCII letters. For accents, use the FTS5 tokenizer of the [full-text migration](#fulltext).

### A full-text search on MySQL finds nothing in a test

Check when the test commits. InnoDB's full-text indexes read committed rows, so a fixture inside the test's open transaction stays out of the index.

### A full-text search lists some users' results in the default sort

Check who sees each indexed column. Withholding one makes those users' search match substrings. Keep the index and the search to the columns that every searcher may read, to keep the relevance order.

### An engine search misses a typo for some users

Check who sees the column of each marked field. A user from whom the table withholds one searches substrings in the columns that they see, without the engine's typo tolerance. To keep the engine for everyone, remove the field's text mark and rebuild the index with `search:delete-index`, `search:index` and `search:import`, since its documents hold the text until then.

## See also

- Reference: [TextColumn](text-column.md)
- How-to: [Keep large tables fast](large-tables.md)
- How-to: [Search and sort loaded records in the browser](client-side.md)
- Explanation: [Policies and record scopes](../../users-and-access/authorization.md#policies-and-scopes)
- Testing: [Test tables](../testing/tables.md)
