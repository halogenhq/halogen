---
title: Search, sort and pagination
description: Search across columns, choose an order and page through matching records.
type: how-to
related:
  - tables/filters
  - tables/saved-views
  - tables/relationship-columns
  - tables/column-basics
---

## Searching

To add a search box to your table, call the :rust[`searchable`]:go[`Searchable`] method on the columns you want to search:

::include[../../rust/examples/shop/docs/tables/src/search.rs#tables/search/1]{meta='title="src/admin/resources/orders.rs" preview="A list of orders, each #number beside its customer and its total in dollars, under the list’s search box."'}

::include[../../go/examples/shop/docs/tables/search/admin/orders.go#tables/search/1]{meta='title="admin/orders.go"'}

You may also call :rust[`searchable`]:go[`Searchable`] on the table itself, as the last line does, to search fields that have no column.

By default, each word is searched for on its own. Searching for "carter 10263" finds order 10263 if its customer is Ethan Carter. To search for the whole phrase instead, use the :rust[`without_split_search_terms`]:go[`WithoutSplitSearchTerms`] method:

::include[../../rust/examples/shop/docs/tables/src/search.rs#tables/search/2]

::include[../../go/examples/shop/docs/tables/search/admin/orders.go#tables/search/2]{meta='title="admin/orders.go"'}

### Customizing the search box

You may change the placeholder with :rust[`search_placeholder`]:go[`SearchPlaceholder`], and how long the table waits after the last key with :rust[`search_debounce`]:go[`SearchDebounce`]. The default is 500 milliseconds:

::include[../../rust/examples/shop/docs/tables/src/search.rs#tables/search/3]{meta='preview="Orders 10263, 10264 and 10265 beside their customer names under a Search by order number or customer box."'}

::include[../../go/examples/shop/docs/tables/search/admin/worded.go#tables/search/3]{meta='title="admin/orders.go"'}

### Searching relationships

You may search a field of a related record by passing the relationship and the field. In this example, users can find an order by its customer's email address:

::include[../../rust/examples/shop/docs/tables/src/search.rs#tables/search/7]

::include[../../go/examples/shop/docs/tables/search/admin/orders.go#tables/search/7]{meta='title="admin/orders.go"'}

### Searching individual columns

If one search box finds too much, you may give a column its own using the :rust[`searchable_individually`]:go[`SearchableIndividually`] method:

::include[../../rust/examples/shop/docs/tables/src/search.rs#tables/search/6]{meta='preview="Customers’ emails and phones under the list’s search box and two boxes of their own, Search Email and Search Phone."'}

::include[../../go/examples/shop/docs/tables/search/admin/customers.go#tables/search/6]{meta='title="admin/customers.go"'}

The main search box still searches the column. To stop that, add :rust[`without_global_search`]:go[`WithoutGlobalSearch`], as the email column does.

### Accents and capital letters

The search ignores accents and capital letters, so "pho" finds "Phở".

On PostgreSQL, this needs the `unaccent` extension. You may enable it in a migration:

::include[../../rust/examples/shop/docs/tables/src/search.rs#tables/search/4]{meta='title="database/migrations/0001_01_01_000002_create_unaccent_extension.rs"'}

::include[../../go/examples/shop/database/migrations/migrations.go#tables/search/4]{meta='title="database/migrations/create_unaccent_extension.go"'}

SQLite only ignores the case of the letters A to Z, and tells accents apart.

If a column holds codes that must match exactly, use the :rust[`without_search_folding`]:go[`WithoutSearchFolding`] method:

::include[../../rust/examples/shop/docs/tables/src/search.rs#tables/search/5]

::include[../../go/examples/shop/docs/tables/search/admin/products.go#tables/search/5]{meta='title="admin/products.go"'}

## Searching large tables

By default, the database reads every row to answer a search. That is fine for thousands of records. If your table has hundreds of thousands, you may choose a search mode that uses an index:

| To search for | Use |
|---|---|
| Part of a name, an email or a code | [Trigram](#trigram), on PostgreSQL |
| Words in longer text | [Full text](#fulltext) |
| Anything, and you already run a search engine | [Your engine](#engine) |

### Trigram search [#trigram]

On PostgreSQL, a trigram index makes the default search fast. First, choose the mode using the :rust[`search_mode`]:go[`SearchMode`] method:

::include[../../rust/examples/shop/docs/tables/src/search.rs#tables/search/8]

::include[../../go/examples/shop/docs/tables/search/admin/customers.go#tables/search/8]{meta='title="admin/customers.go"'}

Then, create the index in a migration. The function lets the index ignore accents, as the search does:

::include[../../rust/examples/shop/docs/tables/src/search.rs#tables/search/9]{meta='title="database/migrations/2026_12_10_000001_index_customers_email_trigram.rs"'}

::include[../../go/examples/shop/docs/tables/search/migrations/index_customers_email_trigram.go#tables/search/9]{meta='title="database/migrations/index_customers_email_trigram.go"'}

### Full-text search [#fulltext]

Full-text search looks for words, and shows the best matches first. On PostgreSQL, it also knows the language, so "running" finds "run":

::include[../../rust/examples/shop/docs/tables/src/search.rs#tables/search/10]

::include[../../go/examples/shop/docs/tables/search/admin/products.go#tables/search/10]{meta='title="admin/products.go"'}

Next, create one index over all the columns you search:

::include[../../rust/examples/shop/docs/tables/src/search.rs#tables/search/11]{meta='title="database/migrations/2026_12_10_000002_index_products_full_text.rs"'}

::include[../../go/examples/shop/docs/tables/search/migrations/index_products_full_text.go#tables/search/11]{meta='title="database/migrations/index_products_full_text.go"'}

On PostgreSQL, use the same language on the table and on the index. If they differ, the database can't use the index.

### Search engines [#engine]

If Laravel already indexes your model in a search engine, your table may use it.

:::rust
Turn on Halogen's `search` feature, choose `SearchMode::Engine`, and pass your model's search function to `search_engine`.
:::

:::go
Register the model as searchable with Laravel, then choose `schema.SearchModeEngine`.
:::

The table takes the first 1,000 matches from the engine.

## Custom search queries

If you need full control, the :rust[`search_with`]:go[`SearchFunc`] method gives you the query, the user and what they typed. In this example, an order number must match exactly, while notes may match in part:

::include[../../rust/examples/shop/docs/tables/src/search.rs#tables/search/13]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/tables/search/admin/number_or_notes.go#tables/search/13]{meta='title="admin/orders.go"'}

:::warning
Keep your conditions in one group, as above. An "or" outside a group could return records that the user isn't allowed to see.
:::

## Sorting

Use the :rust[`sortable`]:go[`Sortable`] method to let users sort a column by clicking its header. The :rust[`default_sort`]:go[`DefaultSort`] method sets the order they see first:

::include[../../rust/examples/shop/docs/tables/src/search/sort.rs#tables/search/sort-1]{meta='title="src/admin/resources/orders.rs" preview="Orders sorted by Placed at, newest first, with a down arrow on its header: #10265 for Hugo Fontaine, #10264 for Poppy Turner and #10263 for Ethan Carter."'}

::include[../../go/examples/shop/docs/tables/search/sort/admin/sorts.go#tables/search/sort-1]{meta='title="admin/orders.go"'}

To sort by more than one column, use :rust[`default_sort_by`]:go[`DefaultSortBy`]:

::include[../../rust/examples/shop/docs/tables/src/search/sort.rs#tables/search/sort-2]{meta='preview="Customers sorted by country and then name, with United Kingdom and Poppy Turner before United States and Ethan Carter."'}

::include[../../go/examples/shop/docs/tables/search/sort/admin/sorts.go#tables/search/sort-2]{meta='title="admin/customers.go"'}

### Custom sorting

You may also sort by something that isn't a column. In this example, orders that haven't shipped come first:

::include[../../rust/examples/shop/docs/tables/src/search/sort.rs#tables/search/sort-3]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/tables/search/sort/admin/named.go#tables/search/sort-3]{meta='title="admin/orders.go"'}

## Pagination

By default, a table shows 10 records per page, and users may switch to 25, 50 or 100. To change these, use the :rust[`paginated`]:go[`Paginated`] method:

::include[../../rust/examples/shop/docs/tables/src/search/pagination.rs#tables/search/pagination-1]{meta='title="src/admin/resources/orders.rs" preview="Orders 10263 to 10265 with their totals in dollars, over a pager with a page-size select on 50 and first, previous, next and last buttons."'}

::include[../../go/examples/shop/docs/tables/search/pagination/admin/tables.go#tables/search/pagination-1]{meta='title="admin/orders.go"'}

### Paginating large tables

To show the total, the database counts every matching record, which can be slow on a large table. The :rust[`count_limit`]:go[`CountLimit`] method stops counting at a limit and shows "10,000+":

::include[../../rust/examples/shop/docs/tables/src/search/pagination.rs#tables/search/pagination-2]

::include[../../go/examples/shop/docs/tables/search/pagination/admin/tables.go#tables/search/pagination-2]{meta='title="admin/customers.go"'}

If you don't need the total, use :rust[`simple_paginate`]:go[`SimplePaginate`]. The table then has only previous and next buttons:

::include[../../rust/examples/shop/docs/tables/src/search/pagination.rs#tables/search/pagination-3]

::include[../../go/examples/shop/docs/tables/search/pagination/admin/tables.go#tables/search/pagination-3]{meta='title="admin/orders.go"'}

### Infinite scroll

The :rust[`infinite_scroll`]:go[`InfiniteScroll`] method loads more records as the user scrolls:

::include[../../rust/examples/shop/docs/tables/src/search/pagination.rs#tables/search/pagination-5]

::include[../../go/examples/shop/docs/tables/search/pagination/admin/tables.go#tables/search/pagination-5]{meta='title="admin/orders.go"'}

Sort the table by a column that is never empty, since Halogen continues from the last value it showed.
