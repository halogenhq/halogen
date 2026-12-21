---
title: Lay out filters
description: Place and size table filters, arrange their controls and choose live or deferred application.
type: how-to
related:
  - tables
  - tables/filter-basics
  - tables/layout
  - layouts/grid-and-flex
prerequisites:
  - tables
filament: FiltersLayout
---

Keep occasional filters behind a button and put daily filters beside the records. Choose when edits to the [filters](filter-basics.md) should refresh the list.

## Keep the filters behind the Filters button

`Table::filters_layout` defaults to `FiltersLayout::Dropdown`. This products resource spells it out for a status select and a category relationship filter. The button's badge counts active filters.

::include[../../../rust/examples/shop/docs/tables-filters/src/filter_layout.rs#tables/filter-layout/1]{meta='title="src/admin/resources/products.rs"'}

The popover keeps controls out of the search and action row. Phones open a bottom sheet.

## Put the filters beside the list

In `OrderResource`, `BeforeContentCollapsible` opens an aside before the orders. Users can select several statuses, search customers, set placement dates and check shipment status.

::include[../../../rust/examples/shop/docs/tables-filters/src/filter_layout.rs#tables/filter-layout/2]{meta='title="src/admin/resources/orders.rs"'}

Use `AfterContent` for an aside on the other side. Both asides have a **Filters** landmark. `AboveContent` and `BelowContent` put controls inline. The two asides and the upper layout have collapsible variants. They start open and offer **Hide filters** and **Show filters**. Choose `Modal` for a dialog.

## Let the list's width decide

Inline layouts need a table container at least `48rem` wide. Asides need `56rem` and take `20rem`. Below those widths the list uses popups with indicators under the toolbar.

Below `28rem`, **View** places filters ahead of sorting, grouping and columns. The active count opens a sheet.

## Choose when the filters apply

Inline choices apply immediately. Typed input in a query builder or custom form waits for a 500 ms pause. Popovers, dialogs, sheets and narrow **View** controls hold a draft. **Apply** announces how many changes it will send in one visit.

In this `table` function, `Table::defer_filters` gives the inline order filters the same **Apply** step. Use `without_deferred_filters()` to apply even popup changes immediately.

::include[../../../rust/examples/shop/docs/tables-filters/src/filter_layout.rs#tables/filter-layout/3]

## Arrange the filters in columns

`Table::filters_form_columns` accepts a numeric maximum or responsive settings. This orders table starts with one column, switches to two at `Sm` and allows four at `Lg`.

::include[../../../rust/examples/shop/docs/tables-filters/src/filter_layout.rs#tables/filter-layout/4]

The automatic grid fits up to four `14rem` columns. Popovers, sheets and asides use one column and modals use two. Query builders span the grid. Labels sit above controls except on switches and checkboxes.

## Size the popover or the modal

`Table::filters_form_width` defaults to `Width::Small` for a popover and `Width::Large` for a modal, within the window. The orders table uses `Width::ThreeExtraLarge` and limits the scrolling area to `70vh`.

::include[../../../rust/examples/shop/docs/tables-filters/src/filter_layout.rs#tables/filter-layout/5]

`filters_form_max_height` requires a positive length in `px`, `rem`, `em`, `vh`, `dvh` or `svh`. Invalid lengths panic during construction.

## Group the filters into grids and sections

In `ProductResource`, `filters_form_schema` puts status, category and featured in a three-column `FiltersGrid`. A collapsible **Inventory** section holds the `low_stock` [query filter](query-filter.md), whose `query_with` keeps the products with fewer than ten units.

::include[../../../rust/examples/shop/docs/tables-filters/src/filter_layout.rs#tables/filter-layout/6]{meta='title="src/admin/resources/products.rs"'}

A tuple can mix up to eight parts. Use arrays or vectors for a single kind. `FiltersSection` accepts a heading, description and column count. Unplaced filters follow the layout. Empty parts disappear.

Use each declared name at most once. An unknown name or duplicate placement fails boot.

```text
ProductResource's filters form lays out a `stock` filter, which isn't among its table's filters
ProductResource's filters form lays the `status` filter out twice
```

## Keep the everyday filters in view

Call `always_visible()` on the filters people use most. Once one has that setting, the others appear when active or when a user chooses **Add filter**.

## Load only the filters a list uses

The list reserves space while controls load and disables popup triggers until they're ready. Calendars, searchable choices, query builders, custom forms and **Add filter** load with the first list that needs them.

## See also

- Reference: [Column basics](column-basics.md)
- How-to: [Search a table](search.md)
- Explanation: [Policies and record scopes](../../users-and-access/authorization.md#policies-and-scopes)
- Testing: [Test tables](../testing/tables.md)
