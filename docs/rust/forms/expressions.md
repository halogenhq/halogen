---
title: Show, hide and disable fields
description: Show, hide, require or disable controls with expressions evaluated over the same form values in the browser and on the server.
type: how-to
related:
  - forms/form-state
  - forms/field-basics
  - forms/validation-rules
  - testing/forms
prerequisites:
  - forms/form-state
filament: Conditional fields
---

Show a shipment date when an order ships and require it only at the shipping stage. Put the status and date in the same form. Use [field authorization](../../users-and-access/authorization.md#field-authorization) for decisions about who may see the data.

## Show a field while another holds a value

Import `field` from `halogen::form`. In `OrderResource`, the status buttons start at `OrderStatus::Pending`. `DateTimePicker::visible_when` shows the date for shipped and delivered orders. `required_when` requires it only for shipped orders.

::include[../../../rust/examples/shop/docs/forms/src/expressions.rs#forms/expressions/1]{meta='title="src/admin/resources/orders.rs" preview="An order form with #10263, Shipped chosen among the status buttons and a required Shipped at picker holding its November 15 ship date."'}

Use `hidden_when` to hide a field when a condition holds. Setters ending in `_when` accept expressions. Use `_on` for an operation and `_with` for a server callback.

## Write an expression

Start with `field(column)` and build an `Expression<M>` using a comparison the column supports. Compare an enum with its serialized value, such as `"shipped"`.

| Expression | Applicable value | Meaning |
|---|---|---|
| `eq(value)`, `is_in(values)` | Any | Test equality or membership, matching any item in a list. |
| `filled()`, `blank()` | Any | Check for content. |
| `is_true()` | `bool` | Match true. |
| `gt`, `gte`, `lt`, `lte` | Numbers and dates | Compare a literal or another field. |
| `contains(text)`, `starts_with(text)` | Text | Match text with the same case. |
| `count_gt(n)` | Lists | Match a list longer than the given count. |

Blank values include `null`, blank text, empty lists and empty objects. Both `false` and `0` count as filled. Ordered comparisons fail on missing values. Number types can differ, but dates must have matching kinds.

## Combine expressions

Combine conditions with `and` or `or`. Negate one with `not` or `!`. This product form shows **Featured** only for active products with stock above zero.

::include[../../../rust/examples/shop/docs/forms/src/expressions.rs#forms/expressions/2]{meta='preview="An Active status select and Stock input holding 25 above the Featured switch, which is on."'}

## Require a field while an expression holds

`Textarea::required_when` updates the required mark and the server rule together. Choosing **Cancelled** makes the three-row notes field mandatory.

::include[../../../rust/examples/shop/docs/forms/src/expressions.rs#forms/expressions/3]{meta='preview="A Shipped status select and a Notes textarea without a required mark."'}

Any matching requirement is enough. For an equality check against a typed value, see [required_if](validation-rules.md#requirements).

## Disable a field while an expression holds

Keep the shipping country visible after shipment with `TextInput::disabled_when`. For shipped and delivered orders, the control stops accepting edits.

::include[../../../rust/examples/shop/docs/forms/src/expressions.rs#forms/expressions/4]{meta='preview="A Shipped status select above a disabled Shipping country input holding United States."'}

Halogen skips submission, validation and writing for a disabled field, even one marked required. Edit keeps the stored country.

## Show or hide a group of fields

Keep the controls that drive a layout outside it. `ProductResource` shows a warning callout below ten units. Separately, `Group::visible_when` shows the featured toggle for active products.

::include[../../../rust/examples/shop/docs/forms/src/expressions.rs#forms/expressions/5]{meta='title="src/admin/resources/products.rs" preview="Aria Wireless Headphones with Active status, Stock 25 units and the Featured switch on, with no Running low warning."'}

You can apply visibility to sections, grids, flex layouts, fieldsets, fused groups, tabs and wizard steps. Hidden layouts release their space. A wizard skips hidden steps.

## Keep a hidden field's value

A hidden field normally drops out of validation and writes. Use `dehydrated_when_hidden` if the value should still count. Here changing a product's status away from active hides **Featured** but keeps its value available to expressions and the save.

::include[../../../rust/examples/shop/docs/forms/src/expressions.rs#forms/expressions/6]{meta='title="src/admin/resources/products.rs"'}

This setting applies only to expression hiding. It can't override an operation restriction, denied ability, disabled field or read-only access.

## Show a field on some pages only

In this order form, `disabled_on(Operation::Edit)` locks the number and customer on Edit. `hidden_on(Operation::Create)` excludes the shipment date on Create even when the status is shipped.

::include[../../../rust/examples/shop/docs/forms/src/expressions.rs#forms/expressions/7]{meta='preview="An order’s Edit form with Number 10263 and Customer id Ethan Carter disabled, Shipped status and a Shipped at date of November 15, 2026."'}

To list the permitted operations, repeat `visible_on`. The second form allows the date on Edit and View, subject to the status check.

::include[../../../rust/examples/shop/docs/forms/src/expressions.rs#forms/expressions/8]{meta='preview="A Shipped status select and Shipped at picker on the order’s Edit form."'}

## Disable the whole form

`Form::disabled_when` tests the stored record. This form locks delivered and cancelled orders. Changing an unsaved status doesn't lock the form. Create has no stored order to check.

::include[../../../rust/examples/shop/docs/forms/src/expressions.rs#forms/expressions/9]{meta='title="src/admin/resources/products.rs"'}

A locked form has no **Save** button, shortcut or autosave. Use [form_locked](../../users-and-access/authorization.md#lock-a-form) when the decision needs the user or a reason.

## How expressions run

The browser evaluates expressions during editing. The server repeats the checks with the submitted values after applying Create defaults. Excluded values read as `null` unless an expression-hidden field keeps its value. A repeater or builder item reads its own fields.

When a condition depends on a database lookup, use a [live hook](live-fields.md) to populate the value the expression reads.

## Troubleshooting

Compare the values available during editing with those available on submit.

### A field shows in the browser but its value isn't saved

Check the operation, access and disabled state first. Then compare the serialized enum value with the expression. The server skips excluded fields even when the request sends them.

### The panel doesn't boot after adding an expression

Look for a cycle in visibility or disabling conditions. If two fields depend on each other, move their shared condition to an independent field.

## See also

- Reference: [Field basics](field-basics.md)
- Reference: [Validation rules](validation-rules.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
