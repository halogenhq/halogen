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

`form.NewFusedGroup` joins several inputs into one visible control, while each field validates and writes on its own.

## Usage

In the customers resource, each item of the addresses [repeater](../forms/repeater.md) gets one **Postal code and city** control. The repeater's `Schema` function builds it over the item's `*models.Address`.

::include[../../../go/examples/shop/docs/layouts/fused-group/admin/customers.go#layouts/fused-group/1]{meta='title="admin/customers.go"'}

**Binds to:** the columns of its child fields, here `PostalCode` and `City` in each item of `Addresses`. The group stores nothing of its own.

**Checked at boot:** each child field, as the form checks it anywhere. The error names the group, such as `the "Postal code and city" fused group`.

The postal code and the city share a visible label and border. Each child keeps its own accessible name and error path. Where the row can't fit, the controls stack.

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

[Field basics](../forms/field-basics.md) covers each input's own options, and [Apply visibility to a group](compose.md#apply-visibility-to-a-group) the restrictions that the children inherit.

## Composition

### Label [#new]

`form.NewFusedGroup` takes the shared visible label, which names both parts. Screen readers still announce the postal code and the city by their own labels.

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#NewFusedGroup).

### Children [#schema]

`Schema` appends the fields in reading order. Each keeps its own rules: the postal code may be empty, and the city is required. The errors show together below the control, and each input points to its own.

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#FusedGroup.Schema).

### Columns [#columns]

The row has one column per field by default. `Columns` sets a count of at least one, and `ResponsiveColumns` a count by container size. With three columns and `ColumnSpan(2)` on the city, the city gets twice the space of the postal code until the fields stack.

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#FusedGroup.Columns).

### Column span [#column_span]

`ColumnSpan` sets the space of the whole control in its parent grid, and `ResponsiveColumnSpan` sets it by container size. `ColumnSpanFull` takes the row.

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#FusedGroup.ColumnSpan).

### Starting column [#column_start]

`ColumnStart` sets the first parent column, with a `schema.Responsive[int]` that moves the group as the space changes.

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#FusedGroup.ColumnStart).

### Visual order [#column_order]

`ColumnOrder` moves the group visually. Declare the fields in the order that keyboard users reach them.

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#FusedGroup.ColumnOrder).

### Visibility [#visibility]

`HiddenOn` takes an operation, `VisibleWhen` and `HiddenWhen` an expression, and `VisibleFor` a policy ability. The restriction reaches both fields when the server validates and writes them. For a user whom the ability denies, the page leaves the group out, and the panel neither validates nor writes its fields.

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#FusedGroup.VisibleFor).

## Testing

Start from what the Edit page submits, then send one **Home** address with a postal code and an empty city as one of the staff.

::include[../../../go/examples/shop/docs/layouts/fused-group/tests/customers_test.go#layouts/fused-group/2]{meta='title="tests/customers_test.go"'}

The update answers `422`, and `AssertInvalid` checks `addresses.0.city`, the path of the missing value in the first item. Sharing a border doesn't join the fields.

## See also

- How-to: [Compose sections, columns and tabs](compose.md)
- Reference: [Field basics](../forms/field-basics.md)
- Explanation: [Layout components](index.md)
- Testing: [Test forms](../testing/forms.md)
