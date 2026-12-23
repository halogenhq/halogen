---
title: Introduction
description: Build a table your team can search, sort and filter on a resource's list page.
type: explanation
related:
  - tables/columns
  - tables/searching
  - tables/relationship-columns
  - tables/filters
filament: Table
api:
  rust: halogen::table::Table
  go: halogenhq.dev/halogen/table.Table
  php: Halogen\Table\Table
---

## Introduction

A table shows the records on a resource's list page. Each row represents one record. You choose which values your team can compare and which actions they can take.

Which headphones are available, and what do they cost? To answer both questions, the shop lists each product's name, category, price and status. As in Filament, you may define the table alongside the resource's form:

::include[../../rust/examples/shop/docs/tables/src/index.rs#tables/index/2]{meta='title="src/admin/resources/products.rs" preview="Products under a search box and Filters and Display buttons, each with its SKU under the name, Headphones, a dollar price and a green Active badge."'}

::include[../../go/examples/shop/docs/tables/index/admin/products.go#tables/index/2]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/Pages/Catalog/ProductResource.php#tables/index/2]{meta='title="app/Admin/ProductResource.php"'}

The SKU appears under the name so your team can tell similar products apart. They can choose **Active** in the status filter and click **Price** to see the cheapest products first.

## Choosing the columns

:::rust
The resource's `table` method receives a `Table` for your model. Pass your columns to `columns` in the order you want them to appear. You may mix up to 32 columns in a tuple or pass an array or vector of one type.

Each column names the model column it reads. For example, the compiler checks that `Product::price` holds a number before you can call `money`.
:::

:::go
Pass `ProductsTable` to the resource's `Table` method. Halogen calls it with a pointer to an empty product, called a probe. Pass your columns to `table.New` in the order you want them to appear.

A pointer such as `&p.Price` tells Halogen which field to read on each product. Halogen checks each field when the panel registers, so a mistake such as a date format on a name stops the panel from starting.
:::

:::php
The resource's `table` method receives the columns of your model. Pass the ones you want to show to `Table::make`, in the order they should appear.

A property such as `$product->price` tells Halogen which column to read. Halogen checks each column when the panel starts, so a misspelled name stops it from starting.
:::

A [text column](text-column.md) can show a price in dollars or a status as a badge. A [relationship column](relationship-columns.md) can show the category's name or count a customer's orders.:rust[ It can also open a [card with more of the related record](relationship-columns.md#peeking-at-the-related-record), called a peek.]:go[ It can also open a [card with more of the related record](relationship-columns.md#peeking-at-the-related-record), called a peek.]:php[ It can also open a [card with more of the related record](relationship-columns.md#peeking-at-the-related-record), called a peek.]

:::rust
You may also show [photos](image-column.md), [icons](icon-column.md), [color swatches](color-column.md), [progress bars](progress-column.md) and [lines of change over time](sparkline-column.md). If your team counts stock as they walk the shelves, an [editable column](editable-columns.md) lets them update it in place.
:::

:::go
You may also show [photos](image-column.md), [icons](icon-column.md), [color swatches](color-column.md), [progress bars](progress-column.md) and [lines of change over time](sparkline-column.md). If your team counts stock as they walk the shelves, an [editable column](editable-columns.md) lets them update it in place.
:::

:::php
You may also show [photos](image-column.md) and [icons](icon-column.md).
:::

### Adding columns to an existing table

:::rust
You may use `Table::new` to build a table that several pages share. The `columns` method adds columns after the ones the table already has. For example, the warehouse team needs the catalog with one more column for stock:
:::

:::go
You may use `table.New` to build a table that several pages share. The `Columns` method adds columns after the ones the table already has. For example, the warehouse team needs the catalog with one more column for stock:
:::

:::php
You may keep the columns that several pages share in an array. To add others after them, spread the array into `Table::make`. For example, the warehouse team needs the catalog with one more column for stock:
:::

::include[../../rust/examples/shop/docs/tables/src/index.rs#tables/index/stock]{meta='preview="A catalog with Name and Price followed by Stock, showing 25 headphones and 64 earbuds."'}

::include[../../go/examples/shop/docs/tables/index/admin/products.go#tables/index/stock]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/index.php#tables/index/stock]{meta='title="app/Admin/ProductResource.php"'}

:::rust
A table that starts with `Table::new` can't hold relationship columns. Add those in the resource's `table` method.
:::

## Finding records

The server starts with the resource's query scope and checks access to the list and its columns. The table tells Halogen which searches, filters and sorts to accept. For example, the price column allows sorting, so Halogen can order products by the stored amount even though the cell includes a dollar sign.

Use a [policy](columns.md#restricting-access-to-a-column) to keep a value private. Hiding a column in the browser only saves space.

You may add a [search box](searching.md) for a name or a [filter](filters.md) for a condition your team uses often. The :rust[`filters`]:go[`Filters`]:php[`filters`] method in the example adds a choice of product statuses.

## Where to go next

- If your team checks the same queue every day, give it a [tab](tabs-and-saved-views.md). Each person can also save a view.
- [Group orders by customer](grouping.md) and total their values.
- Show orders on a [board](board.md) by their status, or sales on a [calendar](calendar.md).
- [Arrange products as cards](layout.md) or let your team [reorder records](reordering.md) by hand.
- [Build a table from an API](custom-data.md). If the whole collection is small, the browser can search and sort it locally.

## Available methods

These methods define the table in the examples above. See [columns](columns.md) for the options on each column.

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Table | `Table::new` | `table.New` | `Table::make` | Start a table for a model. |
| Columns | `columns` | `Columns` | `Table::make` | Add columns in the order they should appear. |
| Filters | `filters` | `Filters` | `filters` | Offer ways to narrow the list. |
