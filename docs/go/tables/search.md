---
title: Search a table
description: Configure global and column searches, folding, indexed search modes, a model's search engine and a search function of your own.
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

In the orders' table, `Searchable` on a column adds the order's number and the related customer's name to the search box. `Searchable` on the table adds the order's ID and shipping country, which no column shows. The dollar total stays out of the search.

::include[../../../go/examples/shop/docs/tables/search/admin/orders.go#tables/search/1]{meta='title="admin/orders.go"'}

A text column matches without regard to case and accents. A column of another type, such as the ID, matches any part of its value written as text, so `26` finds order 263.

The server cuts the input to 1,000 characters and splits it into words and quoted phrases. Every term must match somewhere: one may match the customer and another the order's number. Past 50 terms, the server searches for the input as one piece.

## Search for the whole input

For a phrase that must occur whole in the notes, `WithoutSplitSearchTerms` on the table searches for the input as it is.

::include[../../../go/examples/shop/docs/tables/search/admin/orders.go#tables/search/2]{meta='title="admin/orders.go"'}

## Word the box and pace the search

The default placeholder names the search's columns, as **Search Number or Customer**. `SearchPlaceholder` takes words or a catalog's label. This table names its two columns in its own words, and `SearchDebounce` shortens the pause after the last keystroke from 500 ms to 250 ms. It takes a `time.Duration`, and a negative one fails the boot.

::include[../../../go/examples/shop/docs/tables/search/admin/worded.go#tables/search/3]{meta='title="admin/orders.go"'}

For a search that costs the database much, `SearchOnBlur` waits until the user leaves the box or presses `Enter`.

## Ignore case and accents

A searchable text column ignores case and accents, so `pho` finds **Phở**:

| Database | Folds through |
|---|---|
| PostgreSQL | `unaccent` |
| MySQL | the `utf8mb4_0900_ai_ci` collation |
| MariaDB | the `utf8mb4_uca1400_ai_ci` collation |
| SQLite | `LIKE`, which folds the case of ASCII letters alone. Its FTS5 search may fold accents. |

A [browser table](client-side.md) folds case and accents itself, so `ha noi` matches **Hà Nội**.

Install `unaccent` in a migration, whose dialect check skips the statement on other databases.

::include[../../../go/examples/shop/database/migrations/migrations.go#tables/search/4]{meta='title="database/migrations/create_unaccent_extension.go"'}

For product codes, `WithoutSearchFolding` on the searchable SKU column tells case and accents apart. On a column that isn't text, it fails the boot.

::include[../../../go/examples/shop/docs/tables/search/admin/products.go#tables/search/5]{meta='title="admin/products.go"'}

## Give a column its own search box

These columns of the customers' table each take `SearchableIndividually`, which puts a search box under the column's header. `WithoutGlobalSearch` keeps the email out of the shared box, while the phone takes both searches.

::include[../../../go/examples/shop/docs/tables/search/admin/customers.go#tables/search/6]{meta='title="admin/customers.go"'}

The URL carries each column's terms under a key such as `search_columns[email]`, for a column that the user sees and that has its own search. A computed column names the stored fields to search with `SearchableBy`.

## Search a related record's column

The table's `Searchable` takes a `table.NewRelatedSearch` beside its field pointers, which names a relationship and a column of its related model. This orders table shows the order's number alone, and also searches its ID and its customer's email.

::include[../../../go/examples/shop/docs/tables/search/admin/orders.go#tables/search/7]{meta='title="admin/orders.go"'}

The default placeholder names the target **Customer email**, after the relationship and the column. The panel looks the column up on the related model when it boots, and a name that the model lacks fails the boot. Any relationship to one model works: a polymorphic one keeps the related rows whose type column names the list's model, and a through one reads the intermediate model's table, as Laravel Go reads them. A `morph_to` relates records of several models and fails the boot with `which relates records of several models: search a relationship to one`.

When the related model's resource [soft-deletes](../../resources/soft-deletes.md#keep-the-trash-out-of-related-data) its records, the search looks outside its trash, in the list, its exports and a run on every matching record. Through a `belongs_to` it also finds a record in the trash, since the order still shows that customer.

A term reads up to 1,000 matching related rows first, in every mode, and the index of the list's column finds the orders by what they hold: through a `belongs_to` relationship, the customers' keys, and through any other relationship, the orders' own keys, which the related rows or the join table hold. A relationship without a match leaves the search. Past 1,000, a subquery that relates no order finds them, which every engine reads once.

## Choose a search mode

`SearchMode` takes a `schema.SearchMode`, `schema.SearchModeContains` by default, which matches substrings. The other modes change how the model's own text columns match. A related record's column keeps matching substrings.

A [browser table](client-side.md) and a [`SearchFunc`](#search-through-a-closure-of-yours) search in `SearchModeContains` alone, and the panel refuses to boot with another mode. A browser table takes no `SearchFunc` either.

### Trigram matching [#trigram]

`schema.SearchModeTrigram` matches substrings through an index on PostgreSQL. This customer table searches the email.

::include[../../../go/examples/shop/docs/tables/search/admin/customers.go#tables/search/8]{meta='title="admin/customers.go"'}

After `unaccent`, enable `pg_trgm` and index the expression that the search uses: the migration defines `immutable_unaccent` and builds a GIN index of the folded email with `gin_trgm_ops`.

::include[../../../go/examples/shop/docs/tables/search/migrations/index_customers_email_trigram.go#tables/search/9]{meta='title="database/migrations/index_customers_email_trigram.go"'}

A column with `WithoutSearchFolding` can't use that folded index. Other databases match substrings as `SearchModeContains` does.

### Full-text matching [#fulltext]

For words and phrases in products' names and descriptions, `schema.SearchModeFullText` lists the most relevant records first, until the user chooses a sort. A record found only through a column outside the index, such as a related record's name, follows them in the table's default sort. A number or a boolean outside the index matches a term equal to its value. Each column's own box keeps matching substrings.

::include[../../../go/examples/shop/docs/tables/search/admin/products.go#tables/search/10]{meta='title="admin/products.go"'}

Index the same columns in the same order, with the index that the migration chooses for its dialect.

::include[../../../go/examples/shop/docs/tables/search/migrations/index_products_full_text.go#tables/search/11]{meta='title="database/migrations/index_products_full_text.go"'}

| Database | Search |
|---|---|
| PostgreSQL | `websearch_to_tsquery` in the configuration that `SearchLanguage` names, `english` by default, which matches the index's |
| MySQL, MariaDB | `MATCH ... AGAINST` in boolean mode, over the words that InnoDB's index holds by default: three to 84 characters and no stop word |
| SQLite | The `products_fts` table, whose triggers keep it current and whose rebuild includes the existing products |

InnoDB's index leaves out `go`, and both halves of `1.92`. A term with no word in the index matches the records whose indexed columns contain its text, and the other terms still read the index. A stop word counts only when the search has nothing else.

Relevance can't page by a cursor. A full-text table with `CursorPaginate` or `InfiniteScroll` fails the boot:

```text
the table orders what its full-text search finds by relevance, which CursorPaginate() can't page by: remove SearchMode(schema.SearchModeFullText) or CursorPaginate()
```

PostgreSQL's index finds the words, but ranking a record parses its text again, and a search with many matches in long text spends most of its time there. `SearchVector` reads the parsed words from the table's `search_vector` column instead, and changes nothing on other databases. Outside `SearchModeFullText`, it fails the boot.

::include[../../../go/examples/shop/docs/tables/search/admin/products.go#tables/search/stored-vector]{meta='title="admin/products.go"'}

A migration adds that column in place of the full-text index. PostgreSQL rewrites the table once to fill it, and keeps it current on each save. Name every column that the list searches, in the search's language, and leave `search_vector` out of the model.

::include[../../../go/examples/shop/docs/tables/search/migrations/store_products_search_vector.go#tables/search/stored-vector-migration]{meta='title="database/migrations/store_products_search_vector.go"'}

When `VisibleFor` withholds an indexed column from a user, their search matches substrings in the other columns, in the default sort, so a match in the hidden column tells nothing of its contents.

### Search-engine matching [#engine]

`schema.SearchModeEngine` hands the search to the model's search engine, in Laravel Go's [search package](https://pkg.go.dev/go.laravel.com/search). Tag the fields that it reads, such as `search:"text"` on the product's name, and list `models.Product{}` in the `Searchable` option of `bootstrap/app.go`. `SEARCH_ENGINE` selects the service, and the default `database` engine needs none.

Keep a searchable column on the table, which shows the box. The engine gives up to 1,000 keys, and the server applies the resource's scope, the tab, the filters and the sort to their records. Past 1,000, the list asks the user to narrow the search. The panel's [global search](../../resources/global-search.md) asks the engine too, when the resource searches the same columns there as in its list and the user sees every column.

The engine matches a word in each field tagged `text`, `prefix` or `fulltext`, whether or not a searchable column shows it. What it finds could then tell the value of a column that the user doesn't see:

- When `VisibleFor` withholds such a column from a user, the schema reports `SearchModeContains` to them.
- Their search matches substrings in the searchable columns that they see, in the list, its exports and a run on every matching record.
- Everyone's search does when the column is `Hidden`.
- A column that only a withheld computed column searches counts as withheld.

A tagged field that the table never declares stays with the engine. Tag only text that every searcher of the list may learn, or declare the field as a column with its policy.

A model that tags no field as text fails the boot. The boot can't see the `Searchable` option, so a panel over a model that the option leaves out boots, and the list's first search answers a `500`:

```text
search: models.Product isn't searchable: list models.Product{} in laravel.Options.Searchable
```

## Search through a function of yours [#search-through-a-closure-of-yours]

`SearchFunc` replaces the searchable columns with a function that takes the request's context, the list's `*model.Builder`, the panel's user and the whole search. This one keeps the orders whose number equals the input or whose notes match it as a `LIKE` pattern.

::include[../../../go/examples/shop/docs/tables/search/admin/number_or_notes.go#tables/search/13]{meta='title="admin/orders.go"'}

The function gives the search's conditions, which stay grouped within the list's own, and the table shows its search box without a searchable column. Set `SearchPlaceholder` to tell users what to enter, since the default can't name the function's targets.

The panel refuses to boot when the function's model isn't the resource's, its user isn't the panel's, or the table also sets a search mode other than `SearchModeContains`. On a list open to guests, the function receives a `nil` user.

## Test a search

Request the list as staff with [the table test helpers](../testing/tables.md). The test searches for `40263`, and checks that the matching number shows and `40481` doesn't.

::include[../../../go/examples/shop/docs/tables/search/tests/orders_test.go#tables/search/14]{meta='title="tests/orders_test.go"'}

Order numbers are unique, and the seed numbers its orders from `10001` to `10320`, so the test's numbers stay clear of them.

## Troubleshooting

### The search box doesn't show

Check what the user can see. The list needs a searchable column, a table's search column or a `SearchFunc`, and a column that a policy withholds gives that user nothing to search.

### "pho" doesn't find "Phở" on SQLite

SQLite's substring search folds only the case of ASCII letters. For accents, use the FTS5 tokenizer of the [full-text migration](#fulltext).

### A full-text search on MySQL finds nothing in a test

Check when the test commits. InnoDB's full-text indexes read committed rows, so a fixture inside the test's open transaction stays out of the index.

### A full-text search lists some users' results in the default sort

Check who sees each indexed column. Withholding one makes those users' search match substrings. Keep the index and the search to the columns that every searcher may read, to keep the relevance order.

### An engine search misses a typo for some users

Check who sees the column of each tagged field. A user from whom the table withholds one searches substrings in the columns that they see, without the engine's typo tolerance. To keep the engine for everyone, remove the field's tag and rebuild the index with `search:delete-index`, `search:index` and `search:import`, since its documents hold the text until then.

## See also

- Reference: [TextColumn](text-column.md)
- How-to: [Keep large tables fast](large-tables.md)
- How-to: [Search and sort loaded records in the browser](client-side.md)
- Explanation: [Policies and record scopes](../../users-and-access/authorization.md#policies-and-scopes)
- Testing: [Test tables](../testing/tables.md)
