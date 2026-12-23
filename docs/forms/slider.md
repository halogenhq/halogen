---
title: Slider
description: Let your team set a number, or a low and a high number, by dragging.
type: reference
related:
  - forms/text-input
  - forms/validation
  - forms/fields
filament: Slider
api:
  rust: halogen::form::Slider
  go: halogenhq.dev/halogen/form.Slider
---

## Introduction

A slider lets your team set a number by dragging a handle. It works best when a rough position is enough, such as for a discount:

::include[../../rust/examples/shop/docs/forms-fields/src/slider/mod.rs#forms/slider/1]{meta='title="src/admin/resources/customers.rs" preview="A Discount slider at 10 out of 100, with the number at the right of its label."'}

::include[../../go/examples/shop/docs/forms/slider/admin/customers.go#forms/slider/1]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/slider.php#forms/slider/1]{meta='title="app/Admin/CustomerResource.php"'}

:rust[Bind it to an integer, floating-point or decimal column.]:go[Bind it to an integer, floating-point or decimal field.]:php[Bind it to an integer, floating-point or decimal column.] The current number appears beside the label, and the form saves it as that type.

A slider can also set [two numbers at once](#choosing-a-range). If your team needs to type an exact amount, use a [text input](text-input.md#entering-numbers).

Like every field, a slider has methods for its [label and help](fields.md).

## Setting the minimum and maximum

By default, a slider goes from 0 to 100. You may change both ends using :rust[`min_value` and `max_value`]:go[`MinValue` and `MaxValue`]:php[`minValue` and `maxValue`]:

::include[../../rust/examples/shop/docs/forms-fields/src/slider/mod.rs#forms/slider/3]{meta='title="src/admin/resources/customers.rs" preview="A Discount slider at 10 out of 30, a third of the way along."'}

::include[../../go/examples/shop/docs/forms/slider/admin/customers.go#forms/slider/3]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/slider.php#forms/slider/3]{meta='title="app/Admin/CustomerResource.php"'}

Both numbers are included. The server rejects a number outside of them.

:rust[Pass numbers of the column's type. For a `Decimal` column, pass an `f64` such as `2.5`.]:go[The minimum must be lower than the maximum, or the panel fails to start.]:php[The minimum must be lower than the maximum, or the panel fails to start.]

## Changing the step

By default, each move adds or takes away 1. You may change this using the :rust[`step`]:go[`Step`]:php[`step`] method. This discount goes up five percent at a time:

::include[../../rust/examples/shop/docs/forms-fields/src/slider/mod.rs#forms/slider/step]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/forms/slider/admin/customers.go#forms/slider/step]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/slider.php#forms/slider/step]{meta='title="app/Admin/CustomerResource.php"'}

Halogen counts the steps from the minimum. With a minimum of 2 and a step of 5, the slider stops at 2, 7, 12 and so on. If no step lands on the maximum, the handle ends at the last step below it.

The step only affects the browser. The server accepts any number between the minimum and maximum.

## Choosing a range

:rust[If you bind the slider to a pair of numbers, it shows two handles.]:go[If you bind the slider to a pair of numbers, it shows two handles.]:php[The `Slider::range` method shows two handles and saves both numbers.] The product here keeps a low and a high stock level in one JSON column:

::include[../../rust/examples/shop/docs/forms-fields/src/slider/mod.rs#forms/slider/4]{meta='title="src/admin/resources/products.rs" preview="A Stock levels slider with handles at 10 and 60."'}

::include[../../go/examples/shop/docs/forms/slider/admin/customers.go#forms/slider/4]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/slider.php#forms/slider/4]{meta='title="app/Admin/ProductResource.php"'}

:rust[The column's type is `Json<[i32; 2]>`, or an `Option` of it.]:go[The field's type is `db.JSON[[2]int]`, or a pointer to it.]:php[The column holds a list of two numbers, such as `[20, 80]`, and your model casts it to `array`.] :rust[There's no separate method to call because Halogen reads the type.]:go[There's no separate method to call because Halogen reads the type.]

The server rejects a pair whose first number is higher than its second. It also checks both numbers against the minimum and maximum.

## Leaving the slider empty

:rust[If the column is nullable and has no value,]:go[If the column is nullable and has no value,]:php[If you call the `nullable` method and the column has no value,] the handle rests at the start. For a pair, the handles rest at both ends. The column stays `null` until someone moves a handle.

## Available methods

A slider also has the [methods fields share](fields.md).

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Slider | `Slider::new` | `NewSlider` | `Slider::make`, `Slider::range` | Set a number or a pair by dragging. |
| Limits | `min_value`, `max_value` | `MinValue`, `MaxValue` | `minValue`, `maxValue` | Change the range from 0 to 100. |
| Step | `step` | `Step` | `step` | Choose how far each move goes. |
