---
title: Sorting & Pagination
description: Choose the order of your records and how many appear on each page.
type: how-to
related:
  - tables/searching
  - tables/grouping
  - tables/columns
  - production/performance
---

## Introduction

To let your team sort a table by a column, use :rust[`sortable`]:go[`Sortable`]:php[`sortable`]. Clicking the heading sorts the records, and clicking it again reverses the order:

::include[../../rust/examples/shop/docs/tables/src/search/sort.rs#tables/search/sort-1]{meta='title="src/admin/resources/orders.rs" preview="Orders 10263, 10264 and 10265 with an arrow beside Total, running from $378.00 down to $64.50."'}

::include[../../go/examples/shop/docs/tables/search/sort/admin/resource.go#tables/search/sort-1]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Tables/Sorting/OrderResource.php#tables/search/sort-1]{meta='title="app/Admin/OrderResource.php"'}

If several records share a value, your team may hold `Shift` and click another heading to break the tie. They may sort by up to five columns at once.

Below the table, your team can move between pages and choose how many records each one shows.

## Setting the default order

You may choose the order your team sees first using :rust[`default_sort`]:go[`DefaultSort`]:php[`defaultSort`]. In this example, the latest orders come first:

::include[../../rust/examples/shop/docs/tables/src/search/sort.rs#tables/sorting-and-pagination/default-sort]{meta='title="src/admin/resources/orders.rs" preview="Orders with an arrow beside Placed at, from November 21 for order 10265 down to November 14 for order 10263."'}

::include[../../go/examples/shop/docs/tables/search/sort/admin/sorts.go#tables/sorting-and-pagination/default-sort]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/sorting-and-pagination.php#tables/sorting-and-pagination/default-sort]{meta='title="app/Admin/OrderResource.php"'}

You may use any of the model's columns, even one that the table doesn't show.

To sort by more than one column, pass a list to :rust[`default_sort_by`]:go[`DefaultSortBy`]:php[`defaultSortBy`]. Here, customers are sorted by country, then by name:

::include[../../rust/examples/shop/docs/tables/src/search/sort.rs#tables/search/sort-2]{meta='title="src/admin/resources/customers.rs" preview="Customers sorted by country, with Poppy Turner in the United Kingdom above Ethan Carter in the United States."'}

::include[../../go/examples/shop/docs/tables/search/sort/admin/sorts.go#tables/search/sort-2]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/tables/sorting-and-pagination.php#tables/search/sort-2]{meta='title="app/Admin/CustomerResource.php"'}

:::rust
Use `Sort::asc` for A to Z or oldest first, and `Sort::desc` for the reverse.
:::

:::go
Pass `table.SortDirectionAsc` to `table.NewSort` for A to Z or oldest first, and `table.SortDirectionDesc` for the reverse.
:::

:::php
Use `Sort::ascending` for A to Z or oldest first, and `Sort::descending` for the reverse.
:::

### Indexing the default order [#index-the-default-order]

Most visits to the table use its default order, so give it an index in your database. List the columns in the order that they sort, then add the primary key. Halogen always sorts by the key last, so records with equal values stay in the same place on every page.

A column that may be empty needs an index of its own shape, which depends on your database. [This table](../reference/databases.md#adding-an-index-for-a-column-that-may-be-empty) shows each one.

## Sorting by something that isn't a column [#sort-by-an-order-that-no-column-holds]

You may also write the order yourself. :rust[Give it a name using `Sort::named`, then sort the query in the `order_with` method.]:go[Give it a name using `table.NewNamedSort`, then sort the query in the `OrderFunc` method.]:php[Pass a name to `Sort::using` with a function that sorts the query.] In this example, orders that haven't shipped come first:

::include[../../rust/examples/shop/docs/tables/src/search/sort.rs#tables/search/sort-3]{meta='title="src/admin/resources/orders.rs" preview="Orders 10265 and 10264 with no shipping date above order 10263, which shipped on November 15."'}

::include[../../go/examples/shop/docs/tables/search/sort/admin/named.go#tables/search/sort-3]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/sorting-and-pagination.php#tables/search/sort-3]{meta='title="app/Admin/OrderResource.php"'}

The function receives the direction, so it can reverse the order when asked. :rust[The panel won't start if you leave the function out. ]:go[The panel won't start if you leave the function out. ]A link to the table may use the name too, as in `?sort=waiting_first` or `?sort=-waiting_first`.

## Placing empty values

By default, records without a value come last in both directions. To put them first, use :rust[`sort_nulls`]:go[`SortNulls`]:php[`sortNulls`] on the column:

::include[../../rust/examples/shop/docs/tables/src/search/sort.rs#tables/search/sort-4]{meta='title="src/admin/resources/orders.rs" preview="Shipped at sorted upwards, with two empty dates above November 15, 2026."'}

::include[../../go/examples/shop/docs/tables/search/sort/admin/sorts.go#tables/search/sort-4]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/sorting-and-pagination.php#tables/search/sort-4]{meta='title="app/Admin/OrderResource.php"'}

## Sorting codes

By default, text sorts alphabetically, and most databases keep capital and small letters together. If a column holds codes, you may tell the two apart using :rust[`sort_collation`]:go[`SortCollation`]:php[`sortCollation`]:

::include[../../rust/examples/shop/docs/tables/src/search/sort.rs#tables/search/sort-5]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/tables/search/sort/admin/sorts.go#tables/search/sort-5]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/sorting-and-pagination.php#tables/search/sort-5]{meta='title="app/Admin/ProductResource.php"'}

## Choosing the page sizes

By default, a table shows 10 records per page, and your team may switch to 25, 50 or 100. To offer other sizes, use :rust[`paginated`]:go[`Paginated`]:php[`paginated`]:

::include[../../rust/examples/shop/docs/tables/src/search/pagination.rs#tables/search/pagination-1]{meta='title="src/admin/resources/orders.rs" preview="The last three of 103 orders above a page size select set to 50."'}

::include[../../go/examples/shop/docs/tables/search/pagination/admin/tables.go#tables/search/pagination-1]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/sorting-and-pagination.php#tables/search/pagination-1]{meta='title="app/Admin/OrderResource.php"'}

The table starts with the first size. You may start with another using :rust[`default_pagination_page_option`]:go[`DefaultPaginationPageOption`]:php[`defaultPaginationPageOption`], as above. A size that isn't in your list joins it. If a link asks for a size that you don't offer, the table uses the default.

Each size must be at least 1 and no more than the [selection limit](#limiting-bulk-selection).

If every size would show the whole list, there's no page size select. A narrow table hides it too, to make room for the buttons.

### Offering all records

If your team sometimes needs the whole list, you may add **All** to the page sizes using :rust[`all_pagination_page_option`]:go[`AllPaginationPageOption`]:php[`allPaginationPageOption`]:

::include[../../rust/examples/shop/docs/tables/src/search/pagination.rs#tables/sorting-and-pagination/all-records]{meta='title="src/admin/resources/orders.rs" preview="The last three of 1,003 orders above a page size select set to All."'}

::include[../../go/examples/shop/docs/tables/search/pagination/admin/tables.go#tables/sorting-and-pagination/all-records]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/sorting-and-pagination.php#tables/sorting-and-pagination/all-records]{meta='title="app/Admin/OrderResource.php"'}

**All** shows as many records as the selection limit allows, which is 1,000 by default.

### Showing everything on one page

For a short list, such as your categories, you may remove the page sizes using :rust[`without_pagination`]:go[`WithoutPagination`]:php[`withoutPagination`]:

::include[../../rust/examples/shop/docs/tables/src/search/pagination.rs#tables/search/pagination-6]{meta='title="src/admin/resources/categories.rs" preview="A list holding the Headphones category, with no page size select below it."'}

::include[../../go/examples/shop/docs/tables/search/pagination/admin/tables.go#tables/search/pagination-6]{meta='title="admin/categories.go"'}

::include[../../php/examples/shop/docs/tables/sorting-and-pagination.php#tables/search/pagination-6]{meta='title="app/Admin/CategoryResource.php"'}

If the list ever grows past the selection limit, the previous and next buttons come back.

## Adding first and last buttons

You may let your team jump to either end of the list using :rust[`extreme_pagination_links`]:go[`ExtremePaginationLinks`]:php[`extremePaginationLinks`]:

::include[../../rust/examples/shop/docs/tables/src/search/pagination.rs#tables/sorting-and-pagination/extreme-links]{meta='title="src/admin/resources/orders.rs" preview="Page 1 of 14 between the Previous and Next buttons, with arrow buttons for the first and last page on either side."'}

::include[../../go/examples/shop/docs/tables/search/pagination/admin/tables.go#tables/sorting-and-pagination/extreme-links]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/sorting-and-pagination.php#tables/sorting-and-pagination/extreme-links]{meta='title="app/Admin/OrderResource.php"'}

If the table doesn't count its records, only the first button appears.

## Paginating large tables

To show the total and the last page, the database counts every matching record. This can be slow on a large table, so you may limit or skip the count.

### Limiting the count

You may stop the count at a number you choose using :rust[`count_limit`]:go[`CountLimit`]:php[`countLimit`]. A longer list shows that number with a plus sign, and a shorter one shows its exact total:

::include[../../rust/examples/shop/docs/tables/src/search/pagination.rs#tables/search/pagination-2]{meta='title="src/admin/resources/customers.rs" preview="Two customers above the text 1 to 2 of 10000+ and the Previous and Next buttons."'}

::include[../../go/examples/shop/docs/tables/search/pagination/admin/tables.go#tables/search/pagination-2]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/tables/sorting-and-pagination.php#tables/search/pagination-2]{meta='title="app/Admin/CustomerResource.php"'}

The badges on your [tabs](tabs-and-saved-views.md) stop at the same limit. The options below show no total, and the limit still counts for the badges.

### Skipping the count

If your team doesn't need the total, use :rust[`simple_paginate`]:go[`SimplePaginate`]:php[`simplePaginate`]. The table keeps its previous and next buttons but has no total or last page:

::include[../../rust/examples/shop/docs/tables/src/search/pagination.rs#tables/search/pagination-3]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/tables/search/pagination/admin/tables.go#tables/search/pagination-3]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/sorting-and-pagination.php#tables/search/pagination-3]{meta='title="app/Admin/OrderResource.php"'}

To reach a page, the database still reads every record before it. If people go hundreds of pages deep, use :rust[`cursor_paginate`]:go[`CursorPaginate`]:php[`cursorPaginate`], which continues from the last record shown:

::include[../../rust/examples/shop/docs/tables/src/search/pagination.rs#tables/search/pagination-4]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/tables/search/pagination/admin/tables.go#tables/search/pagination-4]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/sorting-and-pagination.php#tables/search/pagination-4]{meta='title="app/Admin/OrderResource.php"'}

### Loading more records while scrolling

You may replace the page buttons with a list that grows using :rust[`infinite_scroll`]:go[`InfiniteScroll`]:php[`infiniteScroll`]. When the user reaches the end, the table loads the next records:

::include[../../rust/examples/shop/docs/tables/src/search/pagination.rs#tables/search/pagination-5]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/tables/search/pagination/admin/tables.go#tables/search/pagination-5]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/sorting-and-pagination.php#tables/search/pagination-5]{meta='title="app/Admin/OrderResource.php"'}

A table inside another page, such as one that [manages a relationship](../resources/managing-relationships.md), shows previous and next buttons instead.

### Keeping a cursor stable [#keep-a-cursor-stable]

Cursor pagination and infinite scroll both continue from the values of the last record. For this to work:

:::rust
- Only sort and group by columns that can't be `null`.
- Don't use an order you wrote yourself, since it has no column to continue from.
- Don't use [custom group titles](grouping.md#naming-each-group), which sort by their position in your list.
- Don't sort by a [total of related records](relationship-columns.md#sorting-by-a-total), such as a count or a sum.

Text sorts in the column's own order here, so `sort_collation` has no effect.

Neither works with full-text search or with `without_pagination`. If your table combines options that can't work together, Halogen tells you when the panel starts.
:::

:::go
- Only sort and group by columns that can't be `null`.
- Don't use an order you wrote yourself, since it has no column to continue from.
- Don't use [custom group titles](grouping.md#naming-each-group), which sort by their position in your list.
- Don't sort by a [total of related records](relationship-columns.md#sorting-by-a-total), such as a count or a sum.
- Don't group by a related record.

Text sorts in the column's own order here, so `SortCollation` has no effect.

Neither works with full-text search or with `WithoutPagination`. If your table combines options that can't work together, Halogen tells you when the panel starts.
:::

:::php
- Only sort and group by columns that can't be `null`. This includes the foreign key when you sort by a related record's column.
- Only sort by the table's own columns, or by those of a record that each row belongs to.
- Don't use an order you wrote yourself, since it has no column to continue from.
- Don't use [custom group titles](grouping.md#naming-each-group), which sort by their position in your list.
- Don't sort by a [total of related records](relationship-columns.md#sorting-by-a-total), such as a count or a sum.
- Don't sort by a related record's column if a global scope or a tenant may hide that record.
- Don't group by a related record.

Text sorts in the column's own order here, so your database decides whether capital and small letters stay together.

Neither works with full-text search or with `withoutPagination`. If your table combines options that can't work together, Halogen tells you when the panel starts.
:::

## Limiting bulk selection

By default, a bulk action runs on up to 1,000 records. You may change this limit using :rust[`max_selectable_records`]:go[`MaxSelectableRecords`]:php[`maxSelectableRecords`]:

::include[../../rust/examples/shop/docs/tables/src/search/pagination.rs#tables/sorting-and-pagination/selection-limit]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/tables/search/pagination/admin/tables.go#tables/sorting-and-pagination/selection-limit]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/sorting-and-pagination.php#tables/sorting-and-pagination/selection-limit]{meta='title="app/Admin/OrderResource.php"'}

No page size can be larger than the limit. If you go below 100, set your own page sizes too.

When your team selects a whole page, the table offers to select every record that matches the search and filters. The offer needs a total, and one within the limit. To remove it, use :rust[`select_current_page_only`]:go[`SelectCurrentPageOnly`]:php[`selectCurrentPageOnly`]:

::include[../../rust/examples/shop/docs/tables/src/search/pagination.rs#tables/sorting-and-pagination/current-page-only]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/tables/search/pagination/admin/tables.go#tables/sorting-and-pagination/current-page-only]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/sorting-and-pagination.php#tables/sorting-and-pagination/current-page-only]{meta='title="app/Admin/OrderResource.php"'}

Your team may still select records on several pages by hand. You may read more about selection under [bulk actions](../actions/bulk-actions.md).

## Loading a slow table

If the query takes a while, you may show the page before its records using :rust[`lazy_loaded`]:go[`LazyLoaded`]:php[`lazyLoaded`]. The table's outline appears first, and the records follow:

::include[../../rust/examples/shop/docs/tables/src/search/pagination.rs#tables/sorting-and-pagination/lazy-loaded]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/tables/search/pagination/admin/tables.go#tables/sorting-and-pagination/lazy-loaded]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/sorting-and-pagination.php#tables/sorting-and-pagination/lazy-loaded]{meta='title="app/Admin/OrderResource.php"'}

A list with infinite scroll still loads its first records with the page. You can't use this on a table that manages a relationship.

## Available methods

These methods go on the table:

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Default order | `default_sort`, `default_sort_by` | `DefaultSort`, `DefaultSortBy` | `defaultSort`, `defaultSortBy` | Sort by one column, or by several in turn. |
| Direction | `Sort::asc`, `Sort::desc` | `NewSort` | `Sort::ascending`, `Sort::descending` | Choose a direction for each column. |
| Your own order | `Sort::named`, `order_with` | `NewNamedSort`, `OrderFunc` | `Sort::using` | Name an order and sort the query yourself. |
| Page sizes | `paginated`, `default_pagination_page_option` | `Paginated`, `DefaultPaginationPageOption` | `paginated`, `defaultPaginationPageOption` | Offer page sizes and choose the first one. |
| All records | `all_pagination_page_option`, `without_pagination` | `AllPaginationPageOption`, `WithoutPagination` | `allPaginationPageOption`, `withoutPagination` | Add **All** to the sizes, or show one page without sizes. |
| Ends | `extreme_pagination_links` | `ExtremePaginationLinks` | `extremePaginationLinks` | Add buttons for the first and last page. |
| Count | `count_limit`, `simple_paginate` | `CountLimit`, `SimplePaginate` | `countLimit`, `simplePaginate` | Stop counting at a limit, or don't count. |
| Deep pages | `cursor_paginate` | `CursorPaginate` | `cursorPaginate` | Continue from the last record shown. |
| Scrolling | `infinite_scroll` | `InfiniteScroll` | `infiniteScroll` | Load more records at the end of the list. |
| Selection | `max_selectable_records`, `select_current_page_only` | `MaxSelectableRecords`, `SelectCurrentPageOnly` | `maxSelectableRecords`, `selectCurrentPageOnly` | Limit bulk selection, or remove the offer to select every match. |
| Loading | `lazy_loaded` | `LazyLoaded` | `lazyLoaded` | Show the page before its records. |

These methods go on a column:

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Sorting | `sortable` | `Sortable` | `sortable` | Let your team sort by the column. |
| Empty values | `sort_nulls` | `SortNulls` | `sortNulls` | Place empty values first or last. |
| Letters | `sort_collation` | `SortCollation` | `sortCollation` | Choose how the database compares text. |
