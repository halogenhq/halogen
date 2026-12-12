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
  - concepts/authorization
filament: Table
---

A buyer looking for active headphones can search by name, filter by status and put the highest prices first. The [resource](../resources/index.md) defines those choices. The URL keeps the buyer's selection.

## A table in a resource

Pass `ProductsTable` to the products resource's `Table` method. Halogen calls it with a product whose field pointers identify the columns. The table shows the SKU below the name and reads the category name through the product's relationship.

::include[../../../go/examples/shop/docs/tables/index/admin/products.go#tables/index/2]{meta='title="admin/products.go"'}

The badge and filter share the labels from `models.ProductStatuses`. The badge also uses each status's color. You can mix column types in `table.New`. Further calls to `Columns` and `Filters` append to their respective lists.

## Query and access

Open `/admin/products?search=headphones&sort=-price&filter[status]=active`. The minus sign requests descending order. Sharing this URL gives a colleague the same choices. The records they see depend on their [policy and query scope](../concepts/authorization.md).

The server checks `ViewAny` and returns `403` on denial. The resource's scope also limits counts and tab badges. A column withheld by `VisibleFor` contributes neither its values nor its search, sort or filter controls to the user's list.

Each [filter](filter-basics.md) narrows the query and shows a removable indicator. Halogen reads up to 1,000 values per filter and 16 levels of nested keys. It ignores undeclared filters. Removing the last indicator keeps defaults off. **Reset** clears searches and restores the defaults.

## Why it works this way

The [schema](../concepts/schema-and-renderers.md) describes the available controls separately from the records. At boot, the panel checks that each field belongs to the model. On a visit, the server applies the user's choices to the records they can read. A partial reload can replace the results while keeping the surrounding page.

Use the resource's database query for a catalog that spans many pages. A `TableSource` can page through a carrier's quotes. For a small collection the user can load in full, the browser can search and sort locally.

## Guides

- [Paginate and count](pagination.md)
- [Add tabs to a list](tabs.md)
- [Group rows](grouping.md)
- [Summarize columns](summaries.md)
- [Edit records in the table](editable-cells.md)
- [Save and share views](saved-views.md)
- [Build a table over another data source](custom-data.md)
- [Search and sort loaded records in the browser](client-side.md)
- [Lay out filters](filter-layout.md)

## Reference

- [TextColumn](text-column.md), [ImageColumn](image-column.md) and [ColorColumn](color-column.md)
- [ToggleColumn](toggle-column.md), [CheckboxColumn](checkbox-column.md) and [SelectColumn](select-column.md)
- [Filter basics](filter-basics.md), [TernaryFilter](ternary-filter.md), [DateFilter](date-filter.md) and [TrashedFilter](trashed-filter.md)
- [QueryFilter](query-filter.md) and [QueryBuilder](query-builder.md)

## See also

- Explanation · [Types, boot checks and request checks](../concepts/type-safety.md)
- Reference · [Query strings and saved-view state](../../shared/query.md)
- Testing · [Test tables](../testing/tables.md)
