---
title: Tables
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

A table shows the records on a resource's list page, one in each row. You choose which values your team can compare and which actions they can take.

Which headphones are available, and what do they cost? To answer both questions, the shop lists each product's name, category, price and status:

::include[../../rust/examples/shop/docs/tables/src/index.rs#tables/index/2]{meta='title="src/admin/resources/products.rs" preview="Products under a search box and Filters and Display buttons, each with its SKU under the name, Headphones, a dollar price and a green Active badge."'}

::include[../../go/examples/shop/docs/tables/index/admin/products.go#tables/index/2]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/Pages/Catalog/ProductResource.php#tables/index/2]{meta='title="app/Admin/ProductResource.php"'}

The SKU appears under the name, so your team can tell similar products apart. They can choose **Active** in the status filter and click **Price** to see the cheapest products first.

## Choosing the columns

:::rust
The resource's `table` method receives a `Table` for your model. Pass your columns to `columns` in the order you want them to appear. You may mix up to 32 columns in a tuple. For a single column, or several of one type, pass an array, such as `[TextColumn::new(Product::name)]`.

Each column names the model column it reads. For example, the compiler checks that `Product::price` holds a number before you can call `money`.
:::

:::go
Pass `ProductsTable` to the resource's `Table` method. Halogen calls it with a pointer to an empty product, called a probe. Pass your columns to `table.New` in the order you want them to appear.

Each column takes a pointer to the field it reads, such as `&p.Price`. Halogen checks each field when the panel registers, so a mistake such as a date format on a name stops the panel from starting.
:::

:::php
The resource's `table` method receives the columns of your model. Pass the ones you want to show to `Table::make`, in the order they should appear.

Each column takes a property such as `$product->price`. If you misspell one in local development, the resource's pages show an error with the name you probably meant.
:::

Choose a column by what your team needs to see:

- A [text column](text-column.md) shows text, a price in dollars or a status as a badge.
- A [relationship column](relationship-columns.md) shows the category's name or counts a customer's orders. It can also open a [card with more of the related record](relationship-columns.md#peeking-at-the-related-record), called a peek.
- There are also columns for [photos](image-column.md), [icons](icon-column.md), [color swatches](color-column.md), [progress bars](progress-column.md) and [lines of change over time](sparkline-column.md).
- An [editable column](editable-columns.md) lets your team change a value in place, for example while they count stock in the warehouse.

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

Your team can only search, filter and sort in the ways you allow. You may add a [search box](searching.md) for a name, or a [filter](filters.md) for a condition your team uses often. The :rust[`filters`]:go[`Filters`]:php[`filters`] method in the first example adds a choice of product statuses.

A user only sees the records that the [resource's scope](../resources/index.md) gives them. To keep a value from some users, use a [policy](columns.md#restricting-access-to-a-column). Hiding a column in the browser only saves space.

## Where to go next

- If your team checks the same queue every day, give it a [tab](tabs-and-saved-views.md). Each person can also save a view.
- [Group orders by customer](grouping.md) and total their values.
- Show orders on a [board](board.md) by their status, or sales on a [calendar](calendar.md).
- [Arrange products as cards](layout.md) or let your team [reorder records](reordering.md) by hand.
- [Show categories under their parents](tree.md), and move them from one to another.
- [Build a table from an API](custom-data.md). If the whole collection is small, the browser can search and sort it by itself.

## Available methods

These methods define the table in the examples above. See [columns](columns.md) for the options on each column.

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Table | `Table::new` | `table.New` | `Table::make` | Start a table for a model. |
| Columns | `columns` | `Columns` | `Table::make` | Add columns in the order they should appear. |
| Filters | `filters` | `Filters` | `filters` | Offer ways to narrow the list. |
