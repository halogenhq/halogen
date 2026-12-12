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

Keep occasional filters behind a button and put the controls the team uses on every order beside the list. Start with the resource's [filter declarations](filter-basics.md#tablefilters).

## Keep the filters behind the Filters button

The default `schema.FiltersLayoutDropdown` opens a popover. The **Filters** badge counts the active filters. On a phone the controls open in a bottom sheet. Pass this function to the products resource's `Table` method.

::include[../../../go/examples/shop/docs/tables/filter-layout/admin/products.go#tables/filter-layout/1]{meta='title="admin/products.go"'}

## Put the filters beside the list

For orders, keep the status, customer, placement date and shipment filters in a collapsible aside. The team can hide the controls to make room for more columns.

::include[../../../go/examples/shop/docs/tables/filter-layout/admin/orders.go#tables/filter-layout/2]{meta='title="admin/orders.go"'}

Choose the constant from package `schema` that fits the task.

| Placement | `FiltersLayout` argument |
|---|---|
| Popover or modal | `FiltersLayoutDropdown` or `FiltersLayoutModal` |
| Above the rows | `FiltersLayoutAboveContent` or `FiltersLayoutAboveContentCollapsible` |
| Below the rows | `FiltersLayoutBelowContent` |
| Before the list | `FiltersLayoutBeforeContent` or `FiltersLayoutBeforeContentCollapsible` |
| After the list | `FiltersLayoutAfterContent` or `FiltersLayoutAfterContentCollapsible` |

Collapsible layouts start open. **Hide filters** and **Show filters** change the space the controls occupy without clearing the query.

## Let the list's width decide

Halogen measures the table's container. Filters above or below the rows appear from 48rem. An aside needs 56rem and takes 20rem of that width. Below those thresholds, the controls move to a popup and the active filters appear below the toolbar.

Below 28rem, open **View** to reach filters before the sort, group and column controls. The active-filter count opens a sheet.

## Choose when the filters apply

Inline filters apply as you change them. Typed input in a [query builder](query-builder.md) or a [custom filter](query-filter.md) waits for a 500ms pause. A popover, modal or sheet collects changes until you choose **Apply**.

Call `DeferFilters` to apply several inline choices in one visit. `WithoutDeferredFilters` applies each change immediately, even in a popup.

::include[../../../go/examples/shop/docs/tables/filter-layout/admin/orders.go#tables/filter-layout/3]{meta='title="admin/orders.go"'}

## Arrange the filters in columns

The automatic grid fits up to four columns of 14rem each. A popover, sheet or aside starts with one column and a modal with two. The query builder takes the full width.

Set a maximum with `FiltersFormColumns` or choose the count at each container size with `ResponsiveFiltersFormColumns`. This version of the deferred layout grows from one column to two, then four.

::include[../../../go/examples/shop/docs/tables/filter-layout/admin/orders.go#tables/filter-layout/4]{meta='title="admin/orders.go"'}

## Size the popover or the modal

`FiltersFormWidth` sets the width within the available window. A modal defaults to `schema.WidthLG`. A popover defaults to `schema.WidthSM` and can grow to fit an explicit column layout.

`FiltersFormMaxHeight` sets the height at which the contents scroll. The panel checks for a positive length in px, rem, em, vh, dvh or svh at boot.

::include[../../../go/examples/shop/docs/tables/filter-layout/admin/orders.go#tables/filter-layout/5]{meta='title="admin/orders.go"'}

## Group the filters into grids and sections

Use `FiltersFormSchema` to place filters by their query names. This variation of `ProductsTable` adds a featured filter and a stock check. It puts the stock check in a section of its own.

::include[../../../go/examples/shop/docs/tables/filter-layout/admin/products.go#tables/filter-layout/6]{meta='title="admin/products.go"'}

A grid takes its own column count. A section can also take a description, columns and a collapsible heading. Filters you leave out follow the named parts. Empty parts disappear.

Use each name once. Placing `status` twice and naming an undeclared `stock` filter gives both errors at boot.

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's products resource: its table: the table's filters form lays the status filter out twice
the table's filters form lays out a stock filter, which isn't among its table's filters
```

## Keep the everyday filters in view

Mark a frequent filter with [AlwaysVisible](filter-basics.md#always_visible). Once one filter has that setting, the others appear while active or when the user chooses them from **Add filter**.

## Load only the filters a list uses

The browser loads calendars, searchable choices, custom forms and rule editors when it needs to draw them. Placeholders reserve their space. Popup buttons stay disabled while their controls load.

## See also

- Reference: [DateFilter](date-filter.md)
- Reference: [TernaryFilter](ternary-filter.md)
- How-to: [Save and share views](saved-views.md)
