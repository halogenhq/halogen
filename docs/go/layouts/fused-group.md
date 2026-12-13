---
title: "FusedGroup"
description: Present related inputs as one control with a shared label while preserving each field’s validation and value.
type: reference
related:
  - layouts/grid-and-flex
  - layouts/section-and-fieldset
  - forms/text-input
  - forms/repeater
prerequisites:
  - forms
filament: FusedGroup
---

`form.NewFusedGroup` combines several inputs into one visible control while validating and writing each field separately.

## Usage

::include[../../../go/examples/shop/docs/layouts/fused-group/admin/customers.go#layouts/fused-group/1]{meta='title="admin/customers.go"'}

**Binds to:** the child fields' columns, including fields inside a repeater item.

The postal code and city share a visible label and border. Each child keeps its own accessible name and error path. Where the row cannot fit, the controls stack separately.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Label](#new) | `form.NewFusedGroup` | `string` | Name the shared control. |
| [Children](#schema) | `Schema` | `...form.Component` | Append individually bound fields. |
| [Columns](#columns) | `Columns`, `ResponsiveColumns` | `int` or `schema.Responsive[int]` | Divide the fused row. |
| [Column span](#column_span) | `ColumnSpan`, `ColumnSpanFull`, `ResponsiveColumnSpan` | Fixed or responsive span | Place the group. |
| [Starting column](#column_start) | `ColumnStart` | `schema.Responsive[int]` | Choose a grid position. |
| [Visual order](#column_order) | `ColumnOrder` | `schema.Responsive[int]` | Choose visual order. |
| [Visibility](#visibility) | `HiddenOn`, `VisibleWhen`, `HiddenWhen`, `VisibleFor` | Operation, expression or ability | Restrict all children. |

[Field basics](../forms/field-basics.md) covers child labels, validation and placement.

## Composition

### Label [#new]

`form.NewFusedGroup` takes the shared visible label. Child labels remain available to assistive technology.

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#NewFusedGroup).

### Children [#schema]

`Schema` appends fields. Each field keeps its own required, validation and write behaviour; the group has no combined stored value.

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#FusedGroup.Schema).

### Columns [#columns]

Set a column count of at least one with `Columns`, or columns by container size with `ResponsiveColumns`. A city spanning two columns can sit beside a one-column postal code.

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#FusedGroup.Columns).

### Column span [#column_span]

Choose the group's span in its parent grid; `ColumnSpanFull` fills a row.

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#FusedGroup.ColumnSpan).

### Starting column [#column_start]

Set a responsive starting column in the parent grid with a `schema.Responsive[int]`.

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#FusedGroup.ColumnStart).

### Visual order [#column_order]

Use responsive order values. Keep the declaration order appropriate for keyboard navigation.

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#FusedGroup.ColumnOrder).

### Visibility [#visibility]

Apply an operation, expression or ability to the whole group. Restrictions reach its fields, including server validation and writes: for a user whom `VisibleFor`'s ability denies, the pages leave the group out, and the panel neither validates nor writes its fields.

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#FusedGroup.VisibleFor).

## Testing

Assert errors on each child's indexed path. Sharing a border doesn't combine the fields:

::include[../../../go/examples/shop/docs/layouts/fused-group/tests/customers_test.go#layouts/fused-group/2]{meta='title="tests/customers_test.go"'}

## See also

- How-to: [Compose sections, columns and tabs](compose.md)
- Reference: [Field basics](../forms/field-basics.md)
- Explanation: [Layout components](index.md)
- Testing: [Test forms](../testing/forms.md)
