---
title: Lay out filters
description: Position a list's filters, size the controls and choose whether each change applies immediately or waits for Apply.
type: how-to
related:
  - tables/filter-basics
  - tables/query-builder
  - tables/query-filter
  - tables/saved-views
prerequisites:
  - tables
filament: FiltersLayout
---

Keep occasional filters behind a button and put the everyday ones beside the records. Choose when a change to the [filters](filter-basics.md) refreshes the list.

## Keep the filters behind the Filters button

`FiltersLayout` takes `schema.FiltersLayoutDropdown` by default, which opens a popover. This products table spells it out for a status select and a category relationship filter. The **Filters** button's badge counts the active filters.

::include[../../../go/examples/shop/docs/tables/filter-layout/admin/products.go#tables/filter-layout/1]{meta='title="admin/products.go"'}

The popover keeps the controls out of the search and action row. A phone opens them in a bottom sheet.

## Put the filters beside the list

In the orders table, `schema.FiltersLayoutBeforeContentCollapsible` opens an aside before the orders. Staff select several statuses, search the customers, set placement dates and check the shipment.

::include[../../../go/examples/shop/docs/tables/filter-layout/admin/orders.go#tables/filter-layout/2]{meta='title="admin/orders.go"'}

Each placement is a constant of package `schema`:

| Placement | `FiltersLayout` argument |
|---|---|
| Popover or modal | `FiltersLayoutDropdown` or `FiltersLayoutModal` |
| Above the rows | `FiltersLayoutAboveContent` or `FiltersLayoutAboveContentCollapsible` |
| Below the rows | `FiltersLayoutBelowContent` |
| Before the list | `FiltersLayoutBeforeContent` or `FiltersLayoutBeforeContentCollapsible` |
| After the list | `FiltersLayoutAfterContent` or `FiltersLayoutAfterContentCollapsible` |

Both asides have a **Filters** landmark. A collapsible layout starts open, and **Hide filters** and **Show filters** change the space that the controls take without clearing the query.

## Let the list's width decide

The layout follows the table's container. Filters above or below the rows need a container at least `48rem` wide. An aside needs `56rem` and takes `20rem` of it. Below those widths, the controls move to a popup and the active filters show under the toolbar.

Below `28rem`, **View** places the filters ahead of the sort, group and column controls. The active count opens a sheet.

## Choose when the filters apply

Inline filters apply as they change. Typed input in a [query builder](query-builder.md) or a [query filter's form](query-filter.md) waits for a 500 ms pause. A popover, a modal, a sheet and the narrow **View** controls hold a draft until **Apply**, which announces how many changes it sends in one visit.

`DeferFilters` gives inline filters the same **Apply** step, as this version of the orders table does above the rows. `WithoutDeferredFilters` applies each change at once, in a popup too.

::include[../../../go/examples/shop/docs/tables/filter-layout/admin/orders.go#tables/filter-layout/3]{meta='title="admin/orders.go"'}

## Arrange the filters in columns

`FiltersFormColumns` sets the most columns that fit, and `ResponsiveFiltersFormColumns` a count at each container size. This deferred orders table starts with one column, takes two at `schema.ContainerSizeSM` and four at `schema.ContainerSizeLG`.

::include[../../../go/examples/shop/docs/tables/filter-layout/admin/orders.go#tables/filter-layout/4]{meta='title="admin/orders.go"'}

The automatic grid fits up to four columns of `14rem`. A popover, a sheet and an aside start with one column and a modal with two. A query builder spans the grid.

## Size the popover or the modal

`FiltersFormWidth` takes a `schema.Width`, within the window. A popover is `schema.WidthSM` wide, or as wide as its columns need when `FiltersFormColumns` sets them, and a modal `schema.WidthLG`. This modal is `schema.Width3XL` wide, and its contents scroll past `70vh`.

::include[../../../go/examples/shop/docs/tables/filter-layout/admin/orders.go#tables/filter-layout/5]{meta='title="admin/orders.go"'}

`FiltersFormMaxHeight` takes a positive length in `px`, `rem`, `em`, `vh`, `dvh` or `svh`, and any other text fails the boot.

## Group the filters into grids and sections

`FiltersFormSchema` places the filters by their query names. This products table adds a featured filter and a `low_stock` [query filter](query-filter.md) that keeps the products with fewer than ten units. A `table.NewFiltersGrid(3)` holds the status, category and featured filters, and a collapsible **Inventory** section from `table.NewFiltersSection` holds the stock check.

::include[../../../go/examples/shop/docs/tables/filter-layout/admin/products.go#tables/filter-layout/6]{meta='title="admin/products.go"'}

A grid takes its own column count. A section takes a description, columns and a collapsible heading. The filters that no part names follow the parts, and an empty part disappears.

Name each filter once. Placing `status` twice and naming an undeclared `stock` filter fail the boot with both errors:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's products resource: its table: the table's filters form lays the status filter out twice
the table's filters form lays out a stock filter, which isn't among its table's filters
```

## Keep the everyday filters in view

Call [`AlwaysVisible`](filter-basics.md#always_visible) on the filters that staff use most. Once one filter has it, the others show while active or when a user chooses them from **Add filter**.

## Load only the filters a list uses

The browser loads calendars, searchable choices, query builders, custom forms and **Add filter** with the first list that needs them. The list reserves their space while they load, and keeps the popup buttons disabled until they're ready.

## See also

- Reference: [DateFilter](date-filter.md)
- How-to: [Search a table](search.md)
- How-to: [Save and share views](saved-views.md)
- Explanation: [Policies and record scopes](../../users-and-access/authorization.md#policies-and-scopes)
- Testing: [Test tables](../testing/tables.md)
