---
title: Checkbox
description: Checkbox writes a boolean through a labelled box.
type: reference
related:
  - forms/form-state
  - forms/field-basics
  - forms/validation
  - testing/forms
prerequisites:
  - forms/form-state
filament: Checkbox
---

`Checkbox` gives a boolean value a labelled box the user can check or clear.

## Usage

`OrderResource::form` puts `Order::gift_wrap` after the order details. Its helper text explains why the packing slip on a gift omits prices.

::include[../../../rust/examples/shop/docs/forms-fields/src/checkbox.rs#forms/checkbox/1]{meta='title="src/admin/resources/orders.rs" preview="An order’s form with its number, customer, total, shipping country and placed date, and the Gift wrap checkbox checked under its helper text."'}

**Binds to:** a `bool` column or input member.

**Compiles only on:** columns implementing `Boolean`. A checked box sends `true` and a cleared box sends `false`. Numbers, strings and `null` fail decoding.

<details>
<summary>Compiler rejection</summary>

```text
error[E0277]: a boolean component can't show a column of type `Option<String>`
   --> src/admin/resources/orders.rs:6:23
    |
  6 |         Checkbox::new(Order::notes),
    |         ------------- ^^^^^^^^^^^^ this column isn't `bool`
    |         |
    |         required by a bound introduced by this call
    |
    = help: the trait `halogen::Boolean` is not implemented for `Option<String>`
    = note: `Toggle`, `Checkbox`, `Radio::boolean`, `ToggleButtons::boolean` and `IconColumn::boolean` take a `bool` column
```

</details>

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Initial value](#default) | `default` | `bool` | Start checked or unchecked. |
| [Initial value from the user](#default_with) | `default_with` | `Fn(&User) -> V`, with a compatible return type | Choose a starting value per user. |
| [Required agreement](#accepted) | `accepted` | None | Require a checked box. |
| [Required refusal](#declined) | `declined` | None | Require an unchecked box. |

[Field basics](field-basics.md) covers placement and [Validation rules](validation-rules.md) lists messages.

## Values

Create starts unchecked unless you supply a default. Edit uses the stored flag.

### Initial value [#default]

Replace the gift wrap checkbox in the order form to start it checked. An omitted writable value also takes this default on Create.

::include[../../../rust/examples/shop/docs/forms-fields/src/checkbox.rs#forms/checkbox/3]{meta='title="src/admin/resources/products.rs"'}

[`default` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Checkbox.html#method.default)

### Initial value from the user [#default_with]

`Checkbox::default_with` receives the signed-in user. Return a boolean the field can decode. An incompatible value causes a server error.

[`default_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Checkbox.html#method.default_with)

## Rules

The server checks direct requests too. Combining `accepted` and `declined` stops boot.

### Required agreement [#accepted]

`CancelOrder` permits pending and processing orders. Its modal requires the user to confirm the refund through `CancelOrderInput::refunded` before `handle` sets the status to cancelled. The team handles the refund separately.

::include[../../../rust/examples/shop/docs/forms-fields/src/checkbox.rs#forms/checkbox/4]{meta='title="src/admin/actions/cancel_order.rs"'}

[`accepted` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Checkbox.html#method.accepted)

### Required refusal [#declined]

`declined` requires `false`. Use it when checking the box should prevent submission.

[`declined` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Checkbox.html#method.declined)

## Testing

With the checkbox on the registered order form, this [test](../testing/forms.md) submits `true` as staff. It checks the redirect and reloads the order by ID to verify gift wrap.

::include[../../../rust/examples/shop/docs/forms-fields/tests/samples/checkbox.rs#forms/checkbox/5]{meta='title="tests/orders.rs"'}

## See also

- How-to: [Validate input](validation.md)
- Reference: [Field basics](field-basics.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
