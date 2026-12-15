---
title: Search a table
description: Configure global and column searches, folding, indexed search modes and a search closure of your own.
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

Let staff find an order by number or customer name. Add other search targets to the [resource table](index.md) without giving each one a visible column.

## Make a column searchable

In `OrderResource::table`, `TextColumn::searchable` adds the order number and the related customer's name to the search box. `Table::searchable` also checks the order ID and shipping country. The dollar total stays out of the search.

::include[../../../rust/examples/shop/docs/tables/src/search.rs#tables/search/1]{meta='title="src/admin/resources/orders.rs" preview="A list of orders, each #number beside its customer and its total in dollars, under the list’s search box."'}

A searchable text column takes `String` or `Option<String>`. For other value types, the table compares a term for equality when it can parse that term as the target type.

The server splits up to 1,000 characters into words and quoted phrases. Every term must match somewhere. One can match the customer and another the order number. Above 50 terms the server treats the input as one piece.

## Search for the whole input

For a phrase that must occur together in the notes, use `Table::without_split_search_terms` in the orders table.

::include[../../../rust/examples/shop/docs/tables/src/search.rs#tables/search/2]

## Word the box and pace the search

The default placeholder names the search targets. `Table::search_placeholder` takes text or a catalog key. This `table` function names the two targets and uses `std::time::Duration` to shorten the pause after typing from 500 ms to 250 ms.

::include[../../../rust/examples/shop/docs/tables/src/search.rs#tables/search/3]{meta='preview="Orders 10263, 10264 and 10265 beside their customer names under a Search by order number or customer box."'}

Use `search_on_blur()` to wait until the user leaves the box or presses `Enter`.

## Ignore case and accents

PostgreSQL uses `unaccent`. MySQL uses `utf8mb4_0900_ai_ci` and MariaDB uses `utf8mb4_uca1400_ai_ci`. SQLite folds ASCII case for substring matches. Its FTS5 search can fold accents. A [browser table](client-side.md) ignores case and accents, so `ha noi` matches **Hà Nội**.

Install `unaccent` in a migration. The driver check skips the statement on other databases.

::include[../../../rust/examples/shop/docs/tables/src/search.rs#tables/search/4]{meta='title="database/migrations/0001_01_01_000002_create_unaccent_extension.rs"'}

For product codes, put `without_search_folding()` on the searchable SKU column to leave the spelling to the database comparison.

::include[../../../rust/examples/shop/docs/tables/src/search.rs#tables/search/5]

## Give a column its own search box

Add these columns to `Table<Customer>`. Both offer a separate search box. `without_global_search()` keeps email out of the shared box, while phone accepts both searches.

::include[../../../rust/examples/shop/docs/tables/src/search.rs#tables/search/6]{meta='preview="Customers’ emails and phones under the list’s search box and two boxes of their own, Search Email and Search Phone."'}

The URL carries individual terms under keys such as `search_columns[email]`. The user must receive the column and it must accept individual searches. For a computed column, use `searchable_by` to identify the stored values to query.

## Search a related record's column

Pass a relation and a column of its target as a pair in `Table::searchable`. This orders table shows only the order number. It also searches the ID and customer email.

::include[../../../rust/examples/shop/docs/tables/src/search.rs#tables/search/7]

Write `Order::customer` directly in the resource's `table` method. The macro uses the path to name the target **Customer email**. Without that name the builder panics with `a table can't search a related record's column without its relation's name`. Rust rejects a column on the wrong model.

A foreign-key lookup reads up to 1,000 related keys before switching to a subquery. Other relations use a subquery throughout.

## Choose a search mode

`Table::search_mode` defaults to `SearchMode::Contains` for substring matching. Other modes change how the model's text columns match. Related and non-text targets keep their own rules. Browser tables and a `search_with` closure require `Contains` at boot.

### Trigram matching [#trigram]

Select `SearchMode::Trigram` for indexed substring searches on PostgreSQL. This customer table searches email.

::include[../../../rust/examples/shop/docs/tables/src/search.rs#tables/search/8]

After installing `unaccent`, enable `pg_trgm` and index the expression the search uses. The migration defines `immutable_unaccent` and builds a GIN index on the folded email with `gin_trgm_ops`.

::include[../../../rust/examples/shop/docs/tables/src/search.rs#tables/search/9]{meta='title="database/migrations/2026_12_10_000001_index_customers_email_trigram.rs"'}

A column that opts out of folding can't use that folded index. Other databases use ordinary substring matching.

### Full-text matching [#fulltext]

For words and phrases in product names and descriptions, choose `SearchMode::FullText`. Results follow relevance unless the user chooses a sort. Individual column boxes keep substring matching. Boot rejects relevance ordering with cursor or infinite pagination.

::include[../../../rust/examples/shop/docs/tables/src/search.rs#tables/search/10]

Index the same columns in the same order. The migration selects the index by driver.

::include[../../../rust/examples/shop/docs/tables/src/search.rs#tables/search/11]{meta='title="database/migrations/2026_12_10_000002_index_products_full_text.rs"'}

PostgreSQL uses `websearch_to_tsquery` with the index language, `english` by default. MySQL and MariaDB use `MATCH ... AGAINST` in boolean mode with the index's stop words and minimum word length. SQLite uses `products_fts`. Its triggers maintain the index and the rebuild includes existing products.

If `visible_for` withholds an indexed column, the schema reports `Contains` for that user. Halogen searches only the remaining columns and restores the default order. This prevents a match in a hidden column from revealing its contents.

### Search-engine matching [#engine]

Enable search support in both dependencies and implement the framework's `Searchable` contract on the model. `SearchMode::Engine` requires Halogen's `search` feature.

```toml {title="Cargo.toml"}
[dependencies]
halogen = { version = "0.2", features = ["search"] }
laravel-rust = { version = "0.3", features = ["database-postgres", "search"] }
```

The engine supplies up to 1,000 keys. The server then applies the resource scope, tab, filters and sort. Above the cap, the list asks the user to narrow the search.

## Search through a closure of yours

`Table::search_with` replaces the searchable columns with a closure that takes the `Builder<Order>`, the panel's user and the whole search as `&str`. In this resource, it keeps the orders whose number equals the input or whose notes match the `LIKE` pattern.

::include[../../../rust/examples/shop/docs/tables/src/search.rs#tables/search/13]{meta='title="src/admin/resources/orders.rs"'}

The closure supplies the global search conditions, and the table shows its search box without a searchable column. Set `search_placeholder` to tell users what to enter, since the default can't name the closure's targets.

The panel refuses to boot when the closure's user isn't the panel's user type, and when the table also sets a search mode other than `Contains`. A guest's search runs no closure, so it finds a guest no record.

## Test a search

Use [the table test helpers](../testing/tables.md) to request the list as staff. The test imports `app::admin::resources::OrderResource` and searches for `40263`. It checks that the matching number appears and `40481` stays out.

::include[../../../rust/examples/shop/docs/tables/tests/samples/search.rs#tables/search/14]{meta='title="tests/orders.rs"'}

Order numbers are unique, and the seed numbers its orders `10001` through `10320`, so the test's numbers stay clear of them.

## Troubleshooting

### The search box doesn't show

Check what the user can see. The list needs a searchable column, a table search target or a `search_with` closure. A column hidden by policy can't supply a search target for that user.

### "pho" doesn't find "Phở" on SQLite

SQLite's substring search folds only ASCII case. For accent matching, use the FTS5 tokenizer settings in the [full-text migration](#fulltext).

### A full-text search on MySQL finds nothing in a test

Check when the test commits. InnoDB full-text indexes read committed rows. A fixture inside the test's open transaction won't appear in the index.

### A full-text search lists some users' results in the default sort

Check who can see each indexed column. Withholding one switches those users to substring matching. To keep relevance ordering, limit the index and search to columns all searchers may read.

## See also

- Reference: [TextColumn](text-column.md)
- How-to: [Search and sort loaded records in the browser](client-side.md)
- How-to: [Keep large tables fast](large-tables.md)
- Explanation: [Policies and record scopes](../concepts/authorization.md)
- Testing: [Test tables](../testing/tables.md)
