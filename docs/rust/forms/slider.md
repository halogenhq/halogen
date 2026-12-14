---
title: Slider
description: Slider selects a number or an ordered pair of numbers along a bounded track.
type: reference
related:
  - forms/form-state
  - forms/field-basics
  - forms/validation
  - testing/forms
prerequisites:
  - forms/form-state
filament: Slider
---

`Slider` lets a user set a number or both ends of a range on a track.

## Usage

In `CustomerResource`, the discount applies to every order. The track ends at 30 percent and moves five percentage points at a time.

::include[../../../rust/examples/shop/docs/forms-fields/src/slider.rs#forms/slider/1]{meta='title="src/admin/resources/customers.rs" preview="A customer’s form with a Discount slider set to 10 on a track from 0 to 30."'}

**Binds to:** integers, `f32`, `f64`, `Decimal`, numeric `Json<[T; 2]>` pairs and their nullable forms.

**Compiles only on:** columns implementing `SliderValue`. Arrow keys move one step. `Home` and `End` reach the limits.

<details>
<summary>Compiler rejection</summary>

```text
error[E0277]: a slider can't write a column of type `String`
  --> src/admin/resources/customers.rs:6:9
   |
 6 |         Slider::new(Customer::country),
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ this column is neither a number nor a pair of numbers
   |
   = help: the trait `SliderValue` is not implemented for `String`
   = note: `Slider` takes an integer, `f32`, `f64` or `Decimal` column, a `Json<[T; 2]>` of one for a range, or an `Option` of either
```

</details>

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Minimum value](#min_value) | `min_value` | the column's number | Set the lowest permitted value. |
| [Maximum value](#max_value) | `max_value` | the column's number | Set the highest permitted value. |
| [Movement increment](#step) | `step` | the column's number | Choose the movement per step. |

See [Field basics](field-basics.md) for labels and [Validation rules](validation-rules.md#numbers) for bounds errors.

## Bounds

The default track runs from 0 to 100. The server checks both ends and accepts the endpoints.

### Minimum value [#min_value]

`Slider::min_value` sets the lowest value the user can choose. Keep zero for a customer who gets no discount.

[`min_value` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Slider.html#method.min_value)

### Maximum value [#max_value]

Set `max_value` to 30 to permit discounts through 30 percent. This customer field spells out both ends.

::include[../../../rust/examples/shop/docs/forms-fields/src/slider.rs#forms/slider/3]{meta='title="src/admin/resources/products.rs"'}

[`max_value` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Slider.html#method.max_value)

### Movement increment [#step]

`step` guides movement in the browser. Enforce multiples separately with a server rule if intermediate values must fail.

[`step` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Slider.html#method.step)

## Ranges

In the product form, `Product::stock_levels` holds a JSON pair. The lower thumb sets the reorder threshold and the upper thumb sets the target stock. Both move in tens up to 200.

::include[../../../rust/examples/shop/docs/forms-fields/src/slider.rs#forms/slider/4]{meta='preview="A Stock levels range slider with two thumbs at 10 and 60 on a track from 0 to 200."'}

An empty nullable range displays thumbs at the bounds until the user moves one. The server rejects reversed ends and values outside the track.

## Testing

With the discount slider on the registered customer resource, this [test](../testing/forms.md) submits 50 as staff. It expects a `discount` error and checks that the stored discount remains zero.

::include[../../../rust/examples/shop/docs/forms-fields/tests/samples/slider.rs#forms/slider/5]{meta='title="tests/customers.rs"'}

## See also

- How-to: [Validate input](validation.md)
- Reference: [Field basics](field-basics.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
