---
title: Introduction
description: Choose the columns, filters and actions that help people find and work on records.
type: explanation
related:
  - tables/column-basics
  - tables/filters
  - tables/search
  - resources/pages
filament: Table
api:
  rust: halogen::table::Table
  go: halogenhq.dev/halogen/table.Table
---

A resource’s table decides which records people can find on the list page and what they can do with each row.

::include[../../rust/examples/shop/docs/tables/src/index.rs#tables/index/2]{meta='title="src/admin/resources/products.rs" preview="Products under a search box and Filters and View buttons, each with its SKU under the name, Headphones, a dollar price and a green Active badge."'}

::include[../../go/examples/shop/docs/tables/index/admin/products.go#tables/index/2]{meta='title="admin/products.go"'}

## Start with a question

Which products are ready to sell, and what do they cost? Shop puts the SKU under the name so staff can tell two similar products apart. A status filter narrows the list to active products. Sorting by price puts the cheapest first.

Keep the values people compare in [columns](column-basics.md). Use [text](text-column.md) for a price or status, [images and icons](icon-column.md) for visual cues and [relationship columns](relationship-columns.md) for a category or an order count. If someone needs to change stock while checking the shelves, give them an [editable cell](editable-cells.md).

## Query and access

The server starts with the resource’s scope. It checks the user’s access to the list and its columns before applying the query. A user can hide a column to save space. Use a policy to keep a value private.

Like Filament, Halogen lets you declare columns and filters beside the resource’s form. The declaration also tells the server which operations to accept. The browser can ask to sort by price because the table offers that sort. Changing the displayed price to dollars leaves the sort on the stored number.

:::rust
Bind a column to a model column such as `Product::price`. The compiler checks that the formatter accepts its type.
:::

:::go
Pass a pointer such as `&p.Price` from the table’s probe. Panel registration resolves the field and checks that the formatter accepts its type.
:::

## Choose how people work

- Give occasional searches a [search box](search.md) and repeatable conditions a [filter](filters.md).
- Put a queue the team uses every day on a [tab](saved-views.md#tabs). Let each person save a view for their own work.
- [Group orders and total their values](grouping.md) when the question is about a day or a customer.
- [Arrange cards](layout.md) for a visual catalog or [save a manual order](reordering.md) for a menu.
- For rows from an API, give a page a [table source](custom-data.md). For a small, bounded collection, the browser can search and sort locally.
