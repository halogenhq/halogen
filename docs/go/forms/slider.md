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

`Slider` selects a number or an ordered pair of numbers along a bounded track.

## Usage

`form.NewSlider` takes a pointer to a field of the model that the resource's form function receives:

::include[../../../go/examples/shop/docs/forms/slider/admin/customers.go#forms/slider/1]{meta='title="admin/customers.go"'}

**Binds to:** a field of one of Go's integer or floating-point types or a `numeric.Decimal`, a `db.JSON[[2]T]` of one of them for a range, and a pointer to either for a nullable column.

**Checked at boot:** the field's type, and a lowest value below the highest. The track runs from 0 to 100 by default. The arrow keys move one step, and Home and End reach the bounds. The server checks the bounds and a range's order.

<details>
<summary>Boot error</summary>

`laravel.New` returns, for Shop with a slider over a customer's country:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's customers resource: its form: the form's component 1: the country slider slides a number or a pair of them, which its column, of type string, isn't: use a number, or a db.JSON[[2]float64] for a range
```

</details>

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Minimum value](#min_value) | `MinValue` | `float64` | Set an inclusive lower bound, which the server checks too. |
| [Maximum value](#max_value) | `MaxValue` | `float64` | Set an inclusive upper bound, which the server checks too. |
| [Movement increment](#step) | `Step` | `float64` | Set the amount that one move adds or takes away. |

[Field basics](field-basics.md) covers the setters that every field shares, such as `Label`, `HelperText` and `VisibleFor`, and [Validation rules](validation-rules.md#numbers) the number rules. `Rules` adds any of Laravel for Go's [validation rules](https://laravel.com/go/docs/0.x/validation).

## Bounds

The server checks the bounds on every save, and the control keeps the user's choice within them. A value outside them fails in the field's own words, such as **The discount field must be between 0 and 30.**

### Minimum value [#min_value]

`MinValue` sets the lowest value, 0 by default.

[`Slider.MinValue` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Slider.MinValue)

### Maximum value [#max_value]

`MaxValue` sets the highest value, 100 by default. A lowest value that isn't below the highest stops the boot.

::include[../../../go/examples/shop/docs/forms/slider/admin/customers.go#forms/slider/3]{meta='title="admin/customers.go"'}

[`Slider.MaxValue` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Slider.MaxValue)

### Movement increment [#step]

`Step` sets the amount that one move of the control adds or takes away. It guides the browser alone, so add a rule with `Rules` when the server must require multiples.

[`Slider.Step` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Slider.Step)

## Ranges

A pair of numbers shows a low thumb and a high thumb and is stored as a JSON array. The server refuses an end outside the bounds, and a low end above the high end with **The stock levels field's low end must not be above its high end.** An empty nullable range shows its thumbs at both bounds until the user moves one.

::include[../../../go/examples/shop/docs/forms/slider/admin/products.go#forms/slider/4]{meta='title="admin/products.go"'}

## Testing

Submit an accepted value and a rejected value, then read the record again to check what was saved. An update validates the whole form, so send every field that the Edit page sends. A form post from the Edit page goes back to it with the errors by field, which [Laravel for Go's testing guide](https://laravel.com/go/docs/0.x/testing) asserts with `From` and `AssertRedirectBackWithErrors`. [Test forms](../testing/forms.md) covers the rest of a form's tests.

::include[../../../go/examples/shop/docs/forms/slider/tests/customers_test.go#forms/slider/5]{meta='title="tests/customers_test.go"'}

## See also

- How-to: [Validate input](validation.md)
- Reference: [Field basics](field-basics.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
