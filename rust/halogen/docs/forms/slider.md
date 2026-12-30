# Slider

Let your team set a number, or a low and a high number, by dragging.

## Introduction

A slider lets your team set a number by dragging a handle. It suits a number that doesn't need to be exact, such as a discount:

```rs title="src/admin/resources/customers.rs" preview="A Discount slider at 10 out of 100, with the number at the right of its label."
use halogen::form::{Form, Slider};
use halogen::table::{Table, TextColumn};

use crate::models::{Customer, CustomerPolicy};

#[halogen::resource(
    model = Customer,
    policy = CustomerPolicy,
    record_title_attribute = Customer::name
)]
impl halogen::ResourceHooks for CustomerResource {
    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components([Slider::new(Customer::discount)
            .helper_text("Percent off every order the customer places.")])
    }

    fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns([TextColumn::new(Customer::name)])
    }
}
```

The column may hold whole numbers, floating-point numbers or decimals. The current number appears beside the label.

A slider may also set [two numbers at once](#choosing-a-range). If your team needs to type an exact amount, use a [text input](text-input.md#entering-numbers).

Like every field, a slider has methods for its [label and help](fields.md).

## Setting the minimum and maximum

By default, a slider goes from 0 to 100. You may change both ends using `min_value` and `max_value`:

```rs title="src/admin/resources/customers.rs" preview="A Discount slider at 10 out of 30, a third of the way along."
Slider::new(Customer::discount).min_value(0).max_value(30),
```

Your team may choose both of these numbers, and the server refuses a number outside them.

Pass numbers of the column's type. For a `Decimal` column, pass an `f64` such as `2.5`.

## Changing the step

By default, each move adds or takes away 1. You may change this using the `step` method. This discount goes up five percent at a time:

```rs title="src/admin/resources/customers.rs"
Slider::new(Customer::discount).max_value(30).step(5),
```

The steps count from the minimum. With a minimum of 2 and a step of 5, the slider stops at 2, 7, 12 and so on. If no step lands on the maximum, the slider ends at the last step below it.

The step only affects the browser. The server accepts any number between the minimum and the maximum.

## Choosing a range

If the column holds a pair of numbers, the slider shows two handles. In this example, a product keeps a low and a high stock level in one JSON column:

```rs title="src/admin/resources/products.rs" preview="A Stock levels slider with handles at 10 and 60."
// The warehouse reorders below the low end, up to the high end.
Slider::new(Product::stock_levels).max_value(200).step(10),
```

The column's type is `Json<[i32; 2]>`, or an `Option` of it.

The server refuses a pair whose first number is higher than its second. It also checks both numbers against the minimum and the maximum.

## Leaving the slider empty

If the column is nullable and has no value, the handle rests at the start. For a pair, the handles rest at both ends. The column stays `null` until someone moves a handle.

## Available methods

A slider also has the [methods fields share](fields.md).

| Option | Method | Does |
|---|---|---|
| Slider | `Slider::new` | Set a number or a pair by dragging. |
| Limits | `min_value`, `max_value` | Change the range from 0 to 100. |
| Step | `step` | Choose how far each move goes. |
