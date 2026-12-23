---
title: Custom Data
description: Show rows from another service in a table, or let the browser search and sort a short list.
type: how-to
related:
  - panels/custom-pages
  - resources/custom-data-sources
  - tables/searching
  - tables/filters
---

## Introduction

A table normally reads its rows from one of your models. Your rows may also come from another service, such as the shipping rates of a carrier. You may show them on a [page](../panels/custom-pages.md) without storing them first.

You write three things: a type for one row, a source that reads the rows and a page with the table.

:::rust
If you also want to view, edit or delete such records, use a [resource with its own data source](../resources/custom-data-sources.md) instead.
:::

:::go
If you also want to view, edit or delete such records, use a [resource with its own data source](../resources/custom-data-sources.md) instead.
:::

## Describing a row

Start with a :rust[type]:go[type]:php[model] that holds one row. Each :rust[field]:go[field]:php[attribute] may become a column:

::include[../../rust/examples/shop/docs/tables/src/custom_data/mod.rs#tables/custom-data/1]{meta='title="src/admin/pages/shipping_rates.rs"'}

::include[../../go/examples/shop/docs/tables/custom-data/admin/shipping_rates.go#tables/custom-data/1]{meta='title="admin/shipping_rates.go"'}

::include[../../php/examples/shop/docs/app/Tables/Rates/ShippingRate.php#tables/custom-data/1]{meta='title="app/Models/ShippingRate.php"'}

:::rust
Mark one field with `#[row(key)]`. Its value must be different in each row, because Halogen uses it to tell the rows apart.
:::

:::go
Give every field a JSON name. One field must have a different value in each row, because Halogen uses it to tell the rows apart. You choose that field when you build the table.
:::

:::php
The model needs no table in your database. Its key must be different in each row, because Halogen uses it to tell the rows apart.
:::

## Reading the rows

The source returns one page of rows. Halogen passes it the state of the table:rust[ and the signed-in user]:go[ and the signed-in user]:

::include[../../rust/examples/shop/docs/tables/src/custom_data/mod.rs#tables/custom-data/2]{meta='title="src/admin/pages/shipping_rates.rs"'}

::include[../../go/examples/shop/docs/tables/custom-data/admin/carrier.go#tables/custom-data/2]{meta='title="admin/carrier.go"'}

::include[../../php/examples/shop/docs/app/Tables/Rates/CarrierRates.php#tables/custom-data/2]{meta='title="app/Admin/CarrierRates.php"'}

The carrier returns all of its rates at once. The source sorts them, counts them and keeps the page that the user asked for. If your service can sort and page for you, pass the values on to it.

The order of these steps matters:

1. Remove the rows that the user may not see.
2. Search and filter the rest.
3. Count the rows that are left.
4. Sort them by every field in the query.
5. Skip :rust[`offset`]:go[`Offset`]:php[`offset`] rows and return one page.

### Reading the query

The query has these values:

| Value | Rust | Go | PHP | Holds |
|---|---|---|---|---|
| Search | `search` | `Search` | `search` | The text in the search box. |
| Sort | `sort` | `Sort` | `sort` | The fields to sort by, in order. |
| Filters | `filters` | `Filters` | `filters` | The chosen filters by name. |
| Page | `page`, `per_page` | `Page`, `PerPage` | `page`, `perPage` | The page number and its size. |
| Offset | `offset` | `Offset` | `offset` | How many rows to skip. |

:::php
The query also has `searched`, the names of the columns that this user may search. Look for the text in those alone.
:::

On a table with pages, Halogen adds the key to the end of the sort unless it's there already. Two rows with the same price then keep their order, so no row appears on two pages.

### Saying what the source can do

A service may not be able to sort by every field. List the fields it can sort by in :rust[`SORTABLE`]:go[`Sortable`]:php[the `sortable` method], including the key. The table may only make those columns sortable.

By default, a source doesn't search or filter. :rust[Set `SEARCHABLE` to `true`]:go[Set `Searchable` to `true`]:php[Return `true` from `isSearchable`] once yours looks at the search text. :rust[List the names of the filters it applies in `FILTERABLE`]:go[List the names of the filters it applies in `Filterable`]:php[Return the names of the filters it applies from `filterable`].

Halogen compares the table with this list when the panel starts. If the table offers something the source can't do, the panel doesn't start.

### Leaving out the total

If your service doesn't say how many rows it has, :rust[return `None` as the total]:go[leave out the total]:php[leave out the total]. The table then shows **Previous** and **Next** without page numbers.

:::rust
Halogen offers **Next** whenever a page is full. If the last page happens to be full, the user reaches one empty page after it.
:::

:::go
Return up to `query.Limit()` rows, which is one more than the page holds. If the extra row is there, Halogen offers **Next**. It doesn't show that row.
:::

:::php
Return up to `$query->limit()` rows, which is one more than the page holds. If the extra row is there, Halogen offers **Next**. It doesn't show that row.
:::

## Adding the table to a page

:rust[You build the table with the same columns as any other. Pass it to your page together with the source]:go[You build the table with the same columns as any other. Pass it to your page together with the source]:php[The source builds the table with the same columns as any other. Name the source in the `table` method of your page]:

::include[../../rust/examples/shop/docs/tables/src/custom_data/mod.rs#tables/custom-data/page]{meta='title="src/admin/pages/shipping_rates.rs"'}

::include[../../go/examples/shop/docs/tables/custom-data/admin/page.go#tables/custom-data/page]{meta='title="admin/page.go"'}

::include[../../php/examples/shop/docs/app/Tables/Rates/ShippingRatesPage.php#tables/custom-data/page]{meta='title="app/Admin/ShippingRatesPage.php"'}

:::go
The second argument of `NewSourceTable` chooses the key.
:::

Anyone who may open the page sees the table. Its rows have no pages or actions of their own. A source table can't use tabs, groups, reordering, cursor pagination, expanded rows or a summary you wrote yourself.

A [built-in summary](summaries.md) adds up only the rows it has. It covers the whole list if one page holds every row.

## Searching and sorting in the browser [#client-side]

For a short list, such as a store's categories, you may send every record to the browser at once. Searching and sorting then happen without a request to the server. Use the :rust[`client_side`]:go[`ClientSide`]:php[`clientSide`] method on the table of a resource:

::include[../../rust/examples/shop/docs/tables/src/custom_data/client_side.rs#tables/custom-data/client-side-1]{meta='title="src/admin/resources/categories.rs" preview="Three categories and their product counts under a search box."'}

::include[../../go/examples/shop/docs/tables/custom-data/client-side/admin/categories.go#tables/custom-data/client-side-1]{meta='title="admin/categories.go"'}

::include[../../php/examples/shop/docs/app/Tables/ClientSide/CategoryResource.php#tables/custom-data/client-side-1]{meta='title="app/Admin/CategoryResource.php"'}

The table shows its records on one page. [Filters](filters.md) and [tabs](tabs-and-saved-views.md) still ask the server for their records.

Use this for a list of up to 1,000 records. If you raise the table's [selection limit](../actions/bulk-actions.md#limiting-the-selection) above that, the panel doesn't start.

The browser only searches the text it has, so these features need a normal table:

- groups and summaries you wrote yourself
- a search through your own query, :go[in a related record's column ]:php[in a related record's column ]or in a field that the table doesn't show
- a [search mode](searching.md) other than the default
- a sort by another column or through your own query

## Available methods

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Row | `halogen::Row`, `#[row(key)]` | An exported struct | `Model` | Describe one row and its key. |
| Source | `TableSource`, `records` | `TableSource`, `Records` | `TableSource`, `records` | Read a page of rows. |
| Abilities | `SORTABLE`, `SEARCHABLE`, `FILTERABLE` | `Capabilities`, `SourceCapabilities` | `sortable`, `isSearchable`, `filterable` | Say what the source can sort, search and filter. |
| Result | `SourcePage` | `SourcePage` | `SourcePage` | Return the rows and their total. |
| Page | `offset` | `Offset`, `Limit` | `offset`, `limit` | Work out which rows to return. |
| Table | `PageTable::source` | `NewSourceTable`, `Page.Table` | `Page::table` | Show the source on a page. |
| Browser | `client_side` | `ClientSide` | `clientSide` | Search and sort in the browser. |
