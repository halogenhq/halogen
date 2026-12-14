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

Use `FusedGroup` for inputs that share a label and border but keep separate values and validation errors.

## Usage

In `CustomerResource::form`, each [repeater](../forms/repeater.md) item gets its own **Postal code and city** control. The resource uses `CustomerPolicy` and lists customers by name. Inside the repeater, build the control on `Form<Address>`.

::include[../../../rust/examples/shop/docs/layouts/src/fused_group.rs#layouts/fused-group/1]{meta='title="src/admin/resources/customers.rs" preview="A customer’s form with two addresses, Home and Office, each with its postal code and city fused into one control under one label."'}

**Binds to:** `Address::postal_code` and `Address::city` in each item of `Customer::addresses`. The group stores nothing of its own.

**Compiles only on:** Children that implement `FormComponent` for the enclosing form's model. Inside the item, use address fields.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Label](#new) | `new` | Text | Name the shared control. |
| [Children](#schema) | `schema` | Components | Append individually bound fields. |
| [Columns](#columns) | `columns` | `u8` | Divide the fused row. |
| [Column span](#column_span) | `column_span / column_span_full` | Fixed or responsive span | Place the group. |
| [Starting column](#column_start) | `column_start` | Fixed or responsive `u8` | Choose a grid position. |
| [Visual order](#column_order) | `column_order` | Fixed or responsive `i16` | Choose visual order. |
| [Visibility](#visibility) | `hidden_on / visible_when / hidden_when / visible_for` | Operation, expression or ability | Restrict all children. |

See [Field basics](../forms/field-basics.md) for the options on each input and [Section visibility](section-and-fieldset.md#visibility) for inherited restrictions.

## Composition

### Label [#new]

Give `FusedGroup::new` a label that names both parts. Screen readers still announce the postal code and city by their individual labels.

[API](https://docs.rs/halogen/latest/halogen/form/struct.FusedGroup.html#method.new).

### Children [#schema]

`FusedGroup::schema` appends the fields in reading order. The postal code can be empty, but the city is required. Users see errors together below the control. Each input points to its own error.

[API](https://docs.rs/halogen/latest/halogen/form/struct.FusedGroup.html#method.schema).

### Columns [#columns]

The default row has one column per field. `FusedGroup::columns` sets a count of at least one. With three columns and a span of two for the city, the city gets twice the space of the postal code. The row keeps that ratio until the fields have to stack.

[API](https://docs.rs/halogen/latest/halogen/form/struct.FusedGroup.html#method.columns).

### Column span [#column_span]

`FusedGroup::column_span` sets the space for the entire control in its parent grid. Use `column_span_full` to take the row.

[API](https://docs.rs/halogen/latest/halogen/form/struct.FusedGroup.html#method.column_span).

### Starting column [#column_start]

`FusedGroup::column_start` sets the first parent column. Pass a number for all widths or a `Responsive` value to move the group as space changes.

[API](https://docs.rs/halogen/latest/halogen/form/struct.FusedGroup.html#method.column_start).

### Visual order [#column_order]

`FusedGroup::column_order` moves the group visually. Declare the fields in the order you want users to reach them by keyboard.

[API](https://docs.rs/halogen/latest/halogen/form/struct.FusedGroup.html#method.column_order).

### Visibility [#visibility]

Use `hidden_on` for an operation, `visible_when` or `hidden_when` for a form expression, and `visible_for` for a policy ability. The server applies the group's restrictions to both fields when it validates and writes them.

[API](https://docs.rs/halogen/latest/halogen/form/struct.FusedGroup.html#method.visible_for).

## Testing

Keep the seeded customer's required values with `edit_of`. As staff, submit one **Home** address with a postal code and an empty city.

::include[../../../rust/examples/shop/docs/layouts/tests/samples/fused_group.rs#layouts/fused-group/2]{meta='title="tests/customers.rs"'}

The update returns 422. `assert_invalid` checks `addresses.0.city`, the path of the missing value in the first item.

## See also

- How-to: [Compose sections, columns and tabs](compose.md)
- Reference: [Field basics](../forms/field-basics.md)
- Explanation: [Layout components](index.md)
- Testing: [Test forms](../testing/forms.md)
