---
title: "Compose sections, columns and tabs"
description: Combine sections, grids, tabs and width limits into forms that fit their containing page or modal.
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

Give product details most of the space on a wide page. In a narrow modal, put the same controls in one stack. Start with the [fields](../forms/index.md) your resource needs and group them by task.

## Group related fields in sections

In `ProductResource::form`, put **Details**, **Pricing & inventory** and **Media** in one `Group`. Put **Status** and **Organization** in a second group. Each `Section` has a heading. The groups themselves add no frame.

::include[../../../rust/examples/shop/src/docs/layouts/compose.rs#layouts/compose/1]{meta='title="src/admin/resources/products.rs" preview="A product form with Details, Pricing & inventory and Media sections, and Status and Organization sections showing Active, Featured on and the Headphones category."'}

The resource uses `ProductPolicy` and identifies products by name. Its `table` makes the name searchable. In the form, `ProductStatus` supplies the options, colors and icons for the status buttons.

`Form::components` and each layout's `schema` append children. Use a tuple for up to 32 mixed components or an array or vector for one type. Each field still belongs to `Product`. The category selector uses `Category` to supply labels and the tree structure.

## Put a main column beside an aside

The outer `Flex` measures its own container. At `ContainerSize::Xl3` (48rem), the groups sit side by side. `Group::without_grow` keeps the second group at 20rem and leaves the rest for product details. Below 48rem the status controls follow the media section.

## Set the form’s columns

The form's grid fits up to two columns by default. Fields fill the row unless you give them a span. In this `Form<Order>`, request three columns and give each of the first three fields one.

::include[../../../rust/examples/shop/src/docs/layouts/compose.rs#layouts/compose/2]{meta='title="src/admin/resources/orders.rs" preview="Number 10263, Total $378.00 and Shipping country United States share three columns above full-width Notes."'}

`Textarea::column_span_full` keeps **Notes** on its own row. Inside a layout with its own columns, each field starts with a span of one.

## Fit the layout to its container [#container-sizes]

Use `Responsive` to choose the widths at which the column count changes. This customer form puts four inputs in a single `Grid`.

::include[../../../rust/examples/shop/src/docs/layouts/compose.rs#layouts/compose/3]{meta='title="src/admin/resources/customers.rs" preview="A grid of Ethan Carter’s Name, Email, Phone and Country inputs, four side by side in one row."'}

The grid starts with one column. `Responsive::at` switches it to two at 24rem and four at 36rem. For standard fitting steps, pass a number to `columns`. See [Container sizes](grid-and-flex.md#container-sizes).

## Group fields in tabs

Use [tabs](tabs.md) when users can fill in either group first. This version of the order form puts the customer search beside the order number in **Order** and keeps the country and notes in **Shipping**.

::include[../../../rust/examples/shop/src/docs/layouts/compose.rs#layouts/compose/4]{meta='title="src/admin/resources/orders.rs" preview="Order and Shipping tabs with cart and truck icons, the Order tab open on the number #10263 and the customer Ethan Carter."'}

Each `Tab` gets a key from its label for `?tab=`. Error counts mark tabs that need attention. A failed save opens the tab with the first error. For a sequence with a check between steps, use a [wizard](wizard.md).

## Place labels beside controls [#set-labels-beside-their-inputs]

Set `Section::inline_label` once on **Contact**. Both inputs inherit the setting.

::include[../../../rust/examples/shop/src/docs/layouts/compose.rs#layouts/compose/5]{meta='title="src/admin/resources/customers.rs" preview="A Contact section with the Email and Phone labels set to the left of their inputs, holding Ethan Carter’s email and phone."'}

Each field needs 24rem to put its label beside its control. A narrower field puts the label above it, even on a wide page.

## Bound the form’s width [#bound-the-forms-width]

Use `Form::max_width` to keep short inputs together. This customer form caps the space for name and email at `Width::FourExtraLarge`.

::include[../../../rust/examples/shop/src/docs/layouts/compose.rs#layouts/compose/6]{meta='title="src/admin/resources/customers.rs"'}

The same limit works on a schema page. The panel's content area still sets the upper bound.

## List sections above the form

Call `Form::table_of_contents` to give users a way to jump to a field group. In this product form, **Details** leads to the name and **Inventory** to the SKU.

::include[../../../rust/examples/shop/src/docs/layouts/compose.rs#layouts/compose/7]{meta='title="src/admin/resources/products.rs" preview="A product form headed by links to its Details and Inventory sections, above the name and the SKU AUD-1001 in those sections."'}

Give each section a distinct heading. The links follow visible sections and highlight the section in view as the user scrolls.

## Apply visibility to a group

Apply `hidden_on` for an operation or `visible_for` for a policy ability. Use `visible_when` or `hidden_when` for [expressions](../forms/expressions.md) that depend on form values.

The restrictions reach every child. If none remain visible, the layout disappears. Collapsing a section only folds its contents and keeps its values.

## See also

- Reference: [Sections and groups](section-and-fieldset.md)
- Reference: [Grid and Flex](grid-and-flex.md)
- Explanation: [Layout components](index.md)
- Testing: [Test forms](../testing/forms.md)
