---
title: "Compose sections, columns and tabs"
description: Arrange a product form in sections, adapt its columns to the available width and split an order into tabs.
type: how-to
related:
  - layouts/section-and-fieldset
  - layouts/grid-and-flex
  - layouts/tabs
  - layouts/wizard
  - forms/field-basics
prerequisites:
  - forms
filament: Layout
---

Shop puts a product's name, price and photos in a wide column. Status and category sit beside it on a wide page and below it in a narrow modal. Start with the [fields](../forms/index.md) your team edits together.

## Group related fields in sections

Give each set of controls a heading with `form.NewSection`. Stack several sections inside `form.NewGroup` to keep them together without drawing another frame.

::include[../../../go/examples/shop/docs/layouts/compose/admin/products.go#layouts/compose/1]{meta='title="admin/products.go"'}

Pass the children to `Schema` in reading order. Keep the field pointers on the product that `Form` supplies, inside nested groups too. Register Categories beside Products so that the [category tree](../forms/tree-selects.md) has a resource to query.

## Put a main column beside an aside

`form.NewFlex().From(schema.ContainerSize3XL)` puts the two groups in a row once the container reaches 48rem. The group with `WithoutGrow` takes a 20rem aside, and the main group takes the rest of the row.

Below 48rem the groups stack in declaration order. The [panel's width](../../panels/branding.md#layout) caps the space available to the form.

## Set the form’s columns

A form has up to two columns by default, and its fields span the row. To show three short inputs side by side, set `Columns(3)` on the form and `ColumnSpan(1)` on each input. `ColumnSpanFull` gives the packer's notes a row of their own.

::include[../../../go/examples/shop/docs/layouts/compose/admin/products.go#layouts/compose/2]{meta='title="admin/orders.go"'}

Inside a layout that declares its own columns, each child starts with a span of one.

## Fit the layout to its container [#container-sizes]

`ResponsiveColumns` takes a `schema.Responsive[int]` that names where the grid changes. The contact form uses one column below 24rem, two from 24rem and four from 36rem.

::include[../../../go/examples/shop/docs/layouts/compose/admin/products.go#layouts/compose/3]{meta='title="admin/customers.go"'}

Start from `schema.NewResponsive(1)` and chain `From` for each size where the count changes. A number passed to `Columns` uses the [standard fitting steps](grid-and-flex.md#container-sizes), so a modal and a full page can show different counts on the same screen.

## Group fields in tabs

Use [tabs](tabs.md) when staff can fill in the groups in any order. This order form keeps the number and the customer together on **Order** and gives the warehouse team a **Shipping** tab.

::include[../../../go/examples/shop/docs/layouts/compose/admin/products.go#layouts/compose/4]{meta='title="admin/orders.go"'}

Each tab's label gives its key in `?tab=`. A tab shows the count of its errors, and a failed save opens the tab with the first invalid field. For a sequence with a check between steps, use a [wizard](wizard.md).

## Place labels beside controls [#set-labels-beside-their-inputs]

Call `InlineLabel` once on the **Contact** section, and both inputs inherit it.

::include[../../../go/examples/shop/docs/layouts/compose/admin/products.go#layouts/compose/5]{meta='title="admin/customers.go"'}

A field with at least 24rem of space puts its label beside the control. A narrower field keeps the label above it, even on a wide page.

## Bound the form’s width [#bound-the-forms-width]

`MaxWidth` keeps a short form together on a wide page. This customer form caps the space for the name and the email at `schema.Width4XL`.

::include[../../../go/examples/shop/docs/layouts/compose/admin/products.go#layouts/compose/6]{meta='title="admin/customers.go"'}

The same limit works on a schema page. The panel's content area still sets the upper bound.

## List sections above the form

`TableOfContents` puts links to the form's sections above it. In this product form, **Details** leads to the name and **Inventory** to the SKU.

::include[../../../go/examples/shop/docs/layouts/compose/admin/products.go#layouts/compose/7]{meta='title="admin/products.go"'}

Give each section a distinct heading. The links follow the visible sections and highlight the one in view as the user scrolls.

## Apply visibility to a group

`HiddenOn` takes an operation, `VisibleWhen` and `HiddenWhen` an [expression](../forms/expressions.md) over the form's values, and [`VisibleFor`](../../users-and-access/authorization.md#field-authorization) a policy ability. The restriction reaches every child. A layout with no visible child disappears, and collapsing a section keeps its values.

## See also

- Reference: [Grid and Flex](grid-and-flex.md)
- Reference: [Tabs](tabs.md)
- Explanation: [Layout components](index.md)
- Testing: [Test forms](../testing/forms.md)
