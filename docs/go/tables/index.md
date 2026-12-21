---
title: Tables, queries and filters
description: Choose columns for a resource and decide how staff can search, sort and filter its records.
type: explanation
related:
  - tables/text-column
  - tables/filter-basics
  - tables/pagination
  - testing/tables
prerequisites:
  - users-and-access/authorization
filament: Table
---

Start with the question that the list answers. To find active headphones by price, staff search the products' names, filter them by status and sort them by price. Each of those choices belongs in the [resource's](../../resources/index.md) `Table` function, and the URL keeps the choices that the user makes.

## A table in a resource

The products resource's `Table` takes `ProductsTable`, which the panel calls at boot with a probe product: each field pointer names a column. The name column shows the SKU under the name, and the category column reads the category's name through the product's relationship.

::include[../../../go/examples/shop/docs/tables/index/admin/products.go#tables/index/2]{meta='title="admin/products.go"'}

The badge and the filter share the labels of `models.ProductStatuses`, and the badge takes each status's color too. `table.New` takes columns of any type, and each call of `Columns` or `Filters` appends to its list.

## Query and access

Share `/admin/products?search=headphones&sort=-price&filter[status]=active` to open those results with the highest price first. The minus sign asks for descending order. The server checks [list access and the record scope](../../users-and-access/authorization.md#policies-and-scopes) for whoever opens the link: a denied `ViewAny` answers `403`, and the scope limits counts and tab badges too. A column that `VisibleFor` withholds sends that user neither its values nor its search, sort or filter.

Only a declared [filter](filter-basics.md) with a usable value narrows the query, and each shows an indicator that removes it. A filter takes up to 1,000 values and 16 levels of nested keys, and the list ignores undeclared ones. Removing the last indicator keeps the defaults off, and **Reset** clears the searches and restores the defaults.

The server [searches](search.md), [sorts](sort.md) and pages the matching records. For a small set that the user loads whole, the [browser](client-side.md) can search and sort instead. A `TableSource` [pages rows from another service](custom-data.md), such as a carrier's quotes.

## Why it works this way

Halogen takes Filament's names for columns and filters. The panel checks at boot that each field pointer belongs to the model and that each setter fits the field's type. The server removes the columns that a policy denies, with their values and their query operations. The [schema](../concepts/schema-and-renderers.md) describes the controls apart from the records, so an Inertia partial reload replaces the records and keeps the list's controls.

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
- Reference: [Query strings and saved-view state](../../shared/query.md)
- Testing: [Test tables](../testing/tables.md)
