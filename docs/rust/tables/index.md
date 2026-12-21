---
title: Tables, queries and filters
description: Choose typed columns and server queries for lists that staff can search, sort, filter and paginate.
type: explanation
related:
  - tables/column-basics
  - tables/text-column
  - tables/search
  - resources/pages
prerequisites:
  - users-and-access/authorization
filament: Table
---

Start with the question your list should answer. To find active headphones by price, let users search product names, filter by status and sort by price. Each of those choices belongs in the resource's `table` method.

```mermaid
flowchart LR
    Declaration["Resource table in Rust"] --> Schema["Authorized schema and records"]
    Query["URL query"] --> Schema
    Schema --> List["Rendered list"]
```

## A table in a resource

`ProductResource` takes a `Table<Product>` and returns it with four columns and a filter. The name column shows the SKU underneath. The category column follows `Product::category` to `Category::name`.

::include[../../../rust/examples/shop/docs/tables/src/index.rs#tables/index/2]{meta='title="src/admin/resources/products.rs" preview="Products under a search box and Filters and View buttons, each with its SKU under the name, Headphones, a dollar price and a green Active badge."'}

Import `HasOptions` to use the same status labels in the badges and the filter. `HasColor` supplies the badge colors. The form edits the name independently of which columns the list displays.

Use a tuple for up to 32 mixed column types. An array or vector holds one type. Calling `columns` or `filters` again adds to the list.

## Query and access

Share `?search=headphones&sort=-price&filter[status]=active` to open those results with the highest price first. The server checks [list access and record scope](../../users-and-access/authorization.md#policies-and-scopes) for whoever opens the link. Denied list access returns `403`. The scope also limits counts and badges.

Only declared filters with usable values narrow the query. Each accepts up to 1,000 values and 16 levels of nested keys. Remove an indicator to drop its condition. Clearing all indicators suppresses defaults. **Reset** restores defaults and clears searches.

The server sorts and pages the matching records. For a small set of loaded records, you can move search and sorting to the browser. Use `TableSource` for rows supplied by another service.

## Why it works this way

Halogen uses Filament's names for columns and filters. Rust checks their value types against the model. The server removes columns denied by policy along with their values and query operations. Sending the schema separately lets an Inertia partial reload replace the records while keeping the list controls.

## Guides

- [Search a table](search.md)
- [Sort a table](sort.md)
- [Paginate and count](pagination.md)
- [Add tabs to a list](tabs.md)
- [Group rows](grouping.md)
- [Summarize columns](summaries.md)
- [Edit records in the table](editable-cells.md)
- [Let users reorder records](reordering.md)
- [Lay out a table on every screen](layout.md)
- [Design the empty state](empty-state.md)
- [Save and share views](saved-views.md)
- [Build a table over another data source](custom-data.md)
- [Search and sort loaded records in the browser](client-side.md)
- [Keep large tables fast](large-tables.md)
- [Lay out filters](filter-layout.md)

## Reference

- [Column basics](column-basics.md)
- [TextColumn](text-column.md)
- [TextColumn formatting](text-formatting.md)
- [Relationship and aggregate columns](relationship-columns.md)
- [IconColumn](icon-column.md)
- [ProgressColumn](progress-column.md)
- [ImageColumn](image-column.md)
- [ColorColumn](color-column.md)
- [ToggleColumn](toggle-column.md)
- [CheckboxColumn](checkbox-column.md)
- [SelectColumn](select-column.md)
- [TextInputColumn](text-input-column.md)
- [Filter basics](filter-basics.md)
- [TernaryFilter](ternary-filter.md)
- [SelectFilter](select-filter.md)
- [DateFilter](date-filter.md)
- [TrashedFilter](../../resources/soft-deletes.md)
- [QueryFilter](query-filter.md)
- [QueryBuilder](query-builder.md)

## See also

- Explanation: [Policies and record scopes](../../users-and-access/authorization.md#policies-and-scopes)
- How-to: [Customize the List page](../../resources/pages.md)
- Testing: [Test tables](../testing/tables.md)
