---
title: "Grid, Flex and container sizes"
description: Arrange a form's components in columns that follow their container's width, or in a row with a fixed-width aside.
type: reference
related:
  - layouts/compose
  - layouts/section-and-fieldset
  - layouts/fused-group
  - forms/field-basics
prerequisites:
  - forms
filament: Grid
---

`Grid` arranges its components in columns; `Flex` shares a row between growing content and asides.

## Usage

`form.NewGrid` holds components of the form's model, which the resource's form function receives, and lays them out in its own columns:

::include[../../../go/examples/shop/docs/layouts/grid-and-flex/admin/products.go#layouts/grid-and-flex/1]{meta='title="admin/products.go"'}

**Binds to:** nothing of its own. A layout stores no value; its components are fields over the form's model, or layouts that hold them.

**Checked at boot:** each component inside, as the form checks it anywhere: a field over a pointer outside the probe, or over a column whose type the field can't write, stops the boot with the component's place in the form.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Columns](#columns) | `Columns`, `ResponsiveColumns` | `int`, or `schema.Responsive[int]` | Set the grid's own columns. |
| [Children](#schema) | `Schema` | `...form.Component` | Add the components the layout holds. |
| [Column span](#column_span) | `ColumnSpan`, `ColumnSpanFull`, `ResponsiveColumnSpan` | `int`, or `schema.Responsive[schema.ColumnSpan]` | Span columns of the parent's grid. |
| [Starting column](#column_start) | `ColumnStart` | `schema.Responsive[int]` | Start at a column of the parent's grid. |
| [Visual order](#column_order) | `ColumnOrder` | `schema.Responsive[int]` | Move the component in the parent's visual order. |
| [Inline labels](#inline_label) | `InlineLabel` |  | Place the labels of the fields inside beside their inputs. |
| [Row threshold](#from) | `From` | `schema.ContainerSize` | Set the container size from which a `Flex` forms a row. |

`Grid` and `Group` take columns and inline labels. Every layout takes its children, its place in the parent's grid and the shared visibility setters: `HiddenOn`, `VisibleWhen`, `HiddenWhen` and `VisibleFor`, which leave out the layout with everything inside it.

## Container sizes

Columns, spans and rows follow the width of the container they sit in, never the viewport, so a form keeps its layout in a page, a modal or a slide-over alike.

| Size | Minimum width | Size | Minimum width |
|---|---|---|---|
| `schema.ContainerSizeXS` | 20rem | `schema.ContainerSize2XL` | 42rem |
| `schema.ContainerSizeSM` | 24rem | `schema.ContainerSize3XL` | 48rem |
| `schema.ContainerSizeMD` | 28rem | `schema.ContainerSize4XL` | 56rem |
| `schema.ContainerSizeLG` | 32rem | `schema.ContainerSize5XL` | 64rem |
| `schema.ContainerSizeXL` | 36rem | `schema.ContainerSize6XL` | 72rem |
| `schema.ContainerSize7XL` | 80rem | | |

`schema.NewResponsive(1).From(schema.ContainerSizeMD, 2)` gives one below 28rem and two from it. `schema.NewResponsive(2)` gives two at every size.

`Columns(n)` fits columns at least 14rem wide through standard steps: one below 28rem, two from 28rem, three from 42rem, four from 56rem, five from 72rem, and `n` from 80rem. They stop at `n`, and a count below one is one.

## Grid placement

### Columns [#columns]

`NewGrid` starts with up to two columns, as `Columns(2)` sets them. `Columns` sets another count by the steps above, and `ResponsiveColumns` sets each size's count yourself. Each child spans one of them unless it sets its span.

[`Grid.Columns` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Grid.Columns)

### Children [#schema]

`Schema` adds fields and layouts of any kind, in the order they show. Each call adds to the earlier ones.

[`Grid.Schema` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Grid.Schema)

### Column span [#column_span]

A field or a layout spans one column of its parent's grid with `ColumnSpan`, every column with `ColumnSpanFull`, and a span by container size with `ResponsiveColumnSpan`. Here the name takes two of three columns once the container reaches 42rem, and the SKU takes the third:

::include[../../../go/examples/shop/docs/layouts/grid-and-flex/admin/products.go#layouts/grid-and-flex/2]{meta='title="admin/products.go"'}

[`TextInput.ResponsiveColumnSpan` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.ResponsiveColumnSpan)

### Starting column [#column_start]

`ColumnStart` starts a component at a column of its parent's grid, at every size or from a size up, without changing the order you declare it in.

[`TextInput.ColumnStart` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.ColumnStart)

### Visual order [#column_order]

`ColumnOrder` moves a component in the grid's visual order: a negative value comes before the components without one, a positive value after them. The keyboard and a screen reader keep the declaration order.

[`TextInput.ColumnOrder` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.ColumnOrder)

### Inline labels [#inline_label]

`InlineLabel` on a grid or a group places each field's label in the first third of its row once the field has 24rem of room, and above the control when it has less. A nested layout or a field may set its own.

[`Grid.InlineLabel` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Grid.InlineLabel)

## The form’s grid

The form itself is a grid of two columns. Its fields fill the row unless they set a span, as the name does here, while the email and the phone share the row below it:

::include[../../../go/examples/shop/docs/layouts/grid-and-flex/admin/customers.go#layouts/grid-and-flex/3]{meta='title="admin/customers.go"'}

`Form.Columns` and `Form.ResponsiveColumns` change the form's columns, and layouts without their own columns follow the form's. Set `Form.MaxWidth` when the form needs a narrower limit than the page.

## Flex rows

### Row threshold [#from]

`From` sets the container size from which a `Flex` lays its children out in a row; below it they stack. Without it the children always sit in a row. The growing children share the room that is left, and a section or a group with `WithoutGrow` forms a 20rem aside:

::include[../../../go/examples/shop/docs/layouts/grid-and-flex/admin/products.go#layouts/grid-and-flex/4]{meta='title="admin/products.go"'}

[`Flex.From` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Flex.From)

## Testing

Request the resource's page and read its form: an HTTP test establishes that the page opens and holds its fields, though not its pixel layout, which a browser test inspects as the container resizes. `halogentest.ReadFormPage` checks the page against the contract and finds a field inside any layout:

::include[../../../go/examples/shop/docs/layouts/grid-and-flex/tests/products_test.go#layouts/grid-and-flex/5]{meta='title="tests/products_test.go"'}

## See also

- Reference: [TextInput](../forms/text-input.md)
- Explanation: [Form values and their lifecycle](../forms/form-state.md)
- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
