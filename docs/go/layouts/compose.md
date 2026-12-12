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

Shop puts the product name, price and photos in a wide column. Status and category sit beside it on a wide page and below it in a narrow modal. Start with the [fields](../forms/index.md) your team edits together.

## Group related fields in sections

Give each set of controls a heading with `form.NewSection`. Stack several sections inside `form.NewGroup` to keep them together without drawing another frame.

::include[../../../go/examples/shop/docs/layouts/compose/admin/products.go#layouts/compose/1]{meta='title="admin/products.go"'}

Pass children to `Schema` in reading order. Keep the field pointers on the product that `Form` supplies, including inside nested groups. Register Categories alongside Products so the [category tree](../forms/tree-selects.md) has a resource to query.

## Put a main column beside an aside

In the product form, `form.NewFlex().From(schema.ContainerSize3XL)` arranges the two groups in a row once the container reaches 48rem. The group with `WithoutGrow` takes a 20rem aside. The main group uses the rest of the row.

Below 48rem the groups stack in declaration order. The [panel's width](../panels/layout.md) limits the space available to the form.

## Set the form’s columns

By default a form has up to two columns and its fields span the row. To show three short inputs side by side, set `Columns(3)` on the form and `ColumnSpan(1)` on each input. Give the packer's notes a full row.

::include[../../../go/examples/shop/docs/layouts/compose/admin/products.go#layouts/compose/2]{meta='title="admin/orders.go"'}

A layout that declares its own columns gives each child a single column by default.

## Fit the layout to its container [#container-sizes]

Choose `ResponsiveColumns` to specify where the grid changes. The contact form uses one column below 24rem, two from 24rem and four from 36rem.

::include[../../../go/examples/shop/docs/layouts/compose/admin/products.go#layouts/compose/3]{meta='title="admin/customers.go"'}

A number passed to `Columns` uses the [standard fitting steps](grid-and-flex.md#container-sizes). A modal and a full page can show different column counts on the same screen.

## Group fields in tabs

Use tabs when staff can complete the groups in any order. Keep the order number and customer together, then give the warehouse team a Shipping tab.

::include[../../../go/examples/shop/docs/layouts/compose/admin/products.go#layouts/compose/4]{meta='title="admin/orders.go"'}

The tab label determines its key in `?tab=`. Each tab shows its error count, and a failed save reveals the tab with the invalid field. Choose a wizard when each step needs validation before the user can continue.

## Place labels beside controls [#set-labels-beside-their-inputs]

Use `InlineLabel` on the section to apply it to every field inside. A field with at least 24rem of space places its label beside the control. Narrower fields keep the label above it.

::include[../../../go/examples/shop/docs/layouts/compose/admin/products.go#layouts/compose/5]{meta='title="admin/customers.go"'}

## Bound the form’s width [#bound-the-forms-width]

A short contact form can use a smaller width than the surrounding page. Set `MaxWidth` on the form. This also works on a schema page.

::include[../../../go/examples/shop/docs/layouts/compose/admin/products.go#layouts/compose/6]{meta='title="admin/customers.go"'}

## List sections above the form

Use distinct section headings and call `TableOfContents`. The links lead to visible sections and highlight the section in view as the user scrolls.

::include[../../../go/examples/shop/docs/layouts/compose/admin/products.go#layouts/compose/7]{meta='title="admin/products.go"'}

## Apply visibility to a group

Choose `HiddenOn` for an operation, `VisibleWhen` or `HiddenWhen` for an [expression](../forms/expressions.md), and [VisibleFor](../forms/field-authorization.md) for a policy ability. The restrictions apply to the group's children. Halogen hides a layout when it has no visible children. Collapsing a section preserves its inputs.

## See also

- Reference: [Grid and Flex](grid-and-flex.md)
- Reference: [Field basics](../forms/field-basics.md)
- Testing: [Test forms](../testing/forms.md)
