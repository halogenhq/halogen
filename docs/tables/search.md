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

Give staff a single search box for an order number, a customer or a shipping country.

::include[../../rust/examples/shop/docs/tables/src/search.rs#tables/search/1]{meta='title="src/admin/resources/orders.rs" preview="A list of orders, each #number beside its customer and its total in dollars, under the list’s search box."'}

::include[../../go/examples/shop/docs/tables/search/admin/orders.go#tables/search/1]{meta='title="admin/orders.go"'}

## Search

| Option | Rust | Go | Does |
|---|---|---|---|
| Extra fields | `searchable` | `Searchable` | Search fields that have no displayed column. |
| Whole input | `without_split_search_terms` | `WithoutSplitSearchTerms` | Match the phrase together. By default every word must match somewhere. |
| Box | `search_placeholder`, `search_debounce`, `search_on_blur` | `SearchPlaceholder`, `SearchDebounce`, `SearchOnBlur` | Set the prompt and delay (500 ms by default), or search on blur and `Enter`. |
| Index | `search_mode`, `search_language`, `search_vector` | `SearchMode`, `SearchLanguage`, `SearchVector` | Choose the matching strategy and PostgreSQL full-text configuration. |
| Custom query | `search_with` | `SearchFunc` | Pass the query, user and search to your own matching logic. |

::include[../../rust/examples/shop/docs/tables/src/search.rs#tables/search/2]

::include[../../go/examples/shop/docs/tables/search/admin/orders.go#tables/search/2]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/tables/src/search.rs#tables/search/3]{meta='preview="Orders 10263, 10264 and 10265 beside their customer names under a Search by order number or customer box."'}

::include[../../go/examples/shop/docs/tables/search/admin/worded.go#tables/search/3]{meta='title="admin/orders.go"'}

### Match names and codes

To keep SKUs distinct, use the [text column’s search options](text-column.md#options). Give a field its own search box when a match in another column would be misleading.

For accent folding on PostgreSQL, install `unaccent`. MySQL and MariaDB use an accent-insensitive collation. SQLite folds ASCII case alone.

::include[../../rust/examples/shop/docs/tables/src/search.rs#tables/search/4]{meta='title="database/migrations/0001_01_01_000002_create_unaccent_extension.rs"'}

::include[../../go/examples/shop/database/migrations/migrations.go#tables/search/4]{meta='title="database/migrations/create_unaccent_extension.go"'}

::include[../../rust/examples/shop/docs/tables/src/search.rs#tables/search/5]

::include[../../go/examples/shop/docs/tables/search/admin/products.go#tables/search/5]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/tables/src/search.rs#tables/search/6]{meta='preview="Customers’ emails and phones under the list’s search box and two boxes of their own, Search Email and Search Phone."'}

::include[../../go/examples/shop/docs/tables/search/admin/customers.go#tables/search/6]{meta='title="admin/customers.go"'}

### Search a related record’s column [#search-a-related-records-column]

To find orders by customer email, supply the relationship and the customer field. A related field uses a contains match even when the main table uses an index for words.

::include[../../rust/examples/shop/docs/tables/src/search.rs#tables/search/7]

::include[../../go/examples/shop/docs/tables/search/admin/orders.go#tables/search/7]{meta='title="admin/orders.go"'}

### Choose a search mode

Set :rust[`SearchMode::Contains`]:go[`schema.SearchModeContains`] for the default substring match. Choose an index that matches the search you offer.

### Trigram matching [#trigram]

With :rust[`SearchMode::Trigram`]:go[`schema.SearchModeTrigram`] on PostgreSQL, index the same folded text the query reads with `pg_trgm` and `immutable_unaccent`.

::include[../../rust/examples/shop/docs/tables/src/search.rs#tables/search/8]

::include[../../go/examples/shop/docs/tables/search/admin/customers.go#tables/search/8]{meta='title="admin/customers.go"'}

::include[../../rust/examples/shop/docs/tables/src/search.rs#tables/search/9]{meta='title="database/migrations/2026_12_10_000001_index_customers_email_trigram.rs"'}

::include[../../go/examples/shop/docs/tables/search/migrations/index_customers_email_trigram.go#tables/search/9]{meta='title="database/migrations/index_customers_email_trigram.go"'}

### Full-text matching [#fulltext]

With :rust[`SearchMode::FullText`]:go[`schema.SearchModeFullText`], index the searchable text columns together. PostgreSQL uses `english` by default. Match the language to your index. On SQLite provide an FTS5 table named after the table with `_fts` appended.

::include[../../rust/examples/shop/docs/tables/src/search.rs#tables/search/10]

::include[../../go/examples/shop/docs/tables/search/admin/products.go#tables/search/10]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/tables/src/search.rs#tables/search/11]{meta='title="database/migrations/2026_12_10_000002_index_products_full_text.rs"'}

::include[../../go/examples/shop/docs/tables/search/migrations/index_products_full_text.go#tables/search/11]{meta='title="database/migrations/index_products_full_text.go"'}

To avoid parsing the same text again for ranking on PostgreSQL, store a generated `search_vector` and index it with GIN.

::include[../../rust/examples/shop/docs/tables/src/search.rs#tables/search/stored-vector]

::include[../../go/examples/shop/docs/tables/search/admin/products.go#tables/search/stored-vector]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/tables/src/search.rs#tables/search/stored-vector-migration]{meta='title="database/migrations/2026_12_16_000001_store_products_search_vector.rs"'}

::include[../../go/examples/shop/docs/tables/search/migrations/store_products_search_vector.go#tables/search/stored-vector-migration]{meta='title="database/migrations/store_products_search_vector.go"'}

With no requested sort, full-text results rank by relevance. If access checks remove an indexed text field, the list falls back to contains matching on the remaining columns.

### Search through an engine [#engine]

:::rust
Enable Halogen’s `search` feature and pass the searchable model’s search function to `search_engine` in `SearchMode::Engine`.
:::

:::go
Register the searchable model with Laravel Go and set `SearchMode(schema.SearchModeEngine)`.
:::

The table takes up to 1,000 keys from the engine. Withholding an indexed text field also forces a contains search here.

### Write a search condition

Group alternatives together so that either match still respects the resource’s scope.

::include[../../rust/examples/shop/docs/tables/src/search.rs#tables/search/13]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/tables/search/admin/number_or_notes.go#tables/search/13]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/tables/tests/samples/search.rs#tables/search/14]{meta='title="tests/orders.rs"'}

::include[../../go/examples/shop/docs/tables/search/tests/orders_test.go#tables/search/14]{meta='title="tests/orders_test.go"'}

## Sort

Click a header to sort by it. Hold `Shift` and click another header to break ties. The server accepts up to five sort levels.

| Option | Rust | Go | Does |
|---|---|---|---|
| Initial order | `default_sort`, `default_sort_by` | `DefaultSort`, `DefaultSortBy` | Start with one field or break ties with successive levels. |
| Levels | `Sort::asc`, `Sort::desc` | `NewSort` | Choose a direction per field. |
| Named order | `Sort::named`, `query_with` | `NewNamedSort`, `QueryFunc` | Order by an expression and give that order a name. |

::include[../../rust/examples/shop/docs/tables/src/search/sort.rs#tables/search/sort-1]{meta='title="src/admin/resources/orders.rs" preview="Orders sorted by Placed at, newest first, with a down arrow on its header: #10265 for Hugo Fontaine, #10264 for Poppy Turner and #10263 for Ethan Carter."'}

::include[../../go/examples/shop/docs/tables/search/sort/admin/sorts.go#tables/search/sort-1]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/tables/src/search/sort.rs#tables/search/sort-2]{meta='preview="Customers sorted by country and then name, with United Kingdom and Poppy Turner before United States and Ethan Carter."'}

::include[../../go/examples/shop/docs/tables/search/sort/admin/sorts.go#tables/search/sort-2]{meta='title="admin/customers.go"'}

### Index the default order

Index the columns in sort order. Include the key that breaks ties so equal dates stay in a stable order across pages.

### Put waiting orders first [#sort-by-an-order-that-no-column-holds]

Give the order a name and supply the query that sorts it. The callback receives the direction the user chose.

::include[../../rust/examples/shop/docs/tables/src/search/sort.rs#tables/search/sort-3]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/tables/search/sort/admin/named.go#tables/search/sort-3]{meta='title="admin/orders.go"'}

### Put missing dates first

Use the [column’s null order](column-basics.md#options) to put unshipped orders first in either direction. For codes, use a [text collation](text-column.md#options) to control how the database compares characters.

::include[../../rust/examples/shop/docs/tables/src/search/sort.rs#tables/search/sort-4]{meta='preview="A Shipped at column sorted from its header, the two orders not yet shipped first as dashes, then Nov 15, 2026, 4:05 PM."'}

::include[../../go/examples/shop/docs/tables/search/sort/admin/sorts.go#tables/search/sort-4]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/tables/src/search/sort.rs#tables/search/sort-5]

::include[../../go/examples/shop/docs/tables/search/sort/admin/sorts.go#tables/search/sort-5]{meta='title="admin/products.go"'}

## Pagination

| Option | Rust | Go | Does |
|---|---|---|---|
| Sizes | `paginated`, `default_pagination_page_option` | `Paginated`, `DefaultPaginationPageOption` | Offer positive sizes. The first is the default unless you choose another offered size. |
| Ends | `extreme_pagination_links` | `ExtremePaginationLinks` | Link to the first page and, when known, the last. |
| Limited count | `count_limit` | `CountLimit` | Show a lower bound past the limit. Keep numbered pagination for this option. |
| Skip the count | `simple_paginate` | `SimplePaginate` | Show previous and next with page numbers in the query. |
| Deep pages | `cursor_paginate` | `CursorPaginate` | Continue from the last sort values without counting or skipping earlier rows. |
| Continuous list | `infinite_scroll` | `InfiniteScroll` | Append cursor pages as the end comes into view. |
| One page | `without_pagination`, `all_pagination_page_option` | `WithoutPagination`, `AllPaginationPageOption` | Hide the size selector or add **All** to it. Both respect the selection limit. |
| Selection | `max_selectable_records`, `select_current_page_only` | `MaxSelectableRecords`, `SelectCurrentPageOnly` | Cap bulk selection and page size, or remove the offer to select all matches. |

The default sizes are 10, 25, 50 and 100. Each must fit the selection limit, 1,000 by default. An unrecognized size falls back to the default.

::include[../../rust/examples/shop/docs/tables/src/search/pagination.rs#tables/search/pagination-1]{meta='title="src/admin/resources/orders.rs" preview="Orders 10263 to 10265 with their totals in dollars, over a pager with a page-size select on 50 and first, previous, next and last buttons."'}

::include[../../go/examples/shop/docs/tables/search/pagination/admin/tables.go#tables/search/pagination-1]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/tables/src/search/pagination.rs#tables/search/pagination-2]

::include[../../go/examples/shop/docs/tables/search/pagination/admin/tables.go#tables/search/pagination-2]{meta='title="admin/customers.go"'}

::include[../../rust/examples/shop/docs/tables/src/search/pagination.rs#tables/search/pagination-3]

::include[../../go/examples/shop/docs/tables/search/pagination/admin/tables.go#tables/search/pagination-3]{meta='title="admin/orders.go"'}

### Keep a cursor stable

Use non-null sort and group keys. Embedded lists show previous and next in place of continuous scrolling. For a slow first page, :rust[`lazy_loaded`]:go[`LazyLoaded`] loads the records after the frame appears. Keep that option off an infinite list.

::include[../../rust/examples/shop/docs/tables/src/search/pagination.rs#tables/search/pagination-4]

::include[../../go/examples/shop/docs/tables/search/pagination/admin/tables.go#tables/search/pagination-4]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/tables/src/search/pagination.rs#tables/search/pagination-5]

::include[../../go/examples/shop/docs/tables/search/pagination/admin/tables.go#tables/search/pagination-5]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/tables/src/search/pagination.rs#tables/search/pagination-6]{meta='preview="The Headphones category on a list with no page-size selector."'}

::include[../../go/examples/shop/docs/tables/search/pagination/admin/tables.go#tables/search/pagination-6]{meta='title="admin/categories.go"'}
