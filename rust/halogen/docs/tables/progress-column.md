# Progress Column

Compare a number with a target and change the bar's color as it fills.

## Introduction

A progress column shows a number beside a bar. For example, if a shelf holds 100 units, pass the stock to `ProgressColumn::new` and the capacity to `max_value`:

```rs preview="A sortable Stock column with a quarter-full bar for 25 of 100 and a longer bar for 64 of 100."
use halogen::form::{Form, TextInput};
use halogen::table::{ProgressColumn, Table};

use crate::models::{Product, ProductPolicy};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl halogen::ResourceHooks for ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components([TextInput::new(Product::name).required()])
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns([ProgressColumn::new(Product::stock)
            .max_value(100)
            .sortable()])
    }
}
```

If you have 110 units, the bar is full and the text still reads **110 of 100**. [Sorting](columns.md#sorting-and-searching) uses the actual number, even when each row has a different maximum.

## Choosing a maximum

Every progress column needs a maximum. If you use the same number for every row, it must be greater than zero.

### Using another field

To compare a sale price with the regular price, pass the regular price to `max`. If there's no sale price, you may show a message using `placeholder`:

```rs preview="A Sale price column with 199 of 249 and Not on sale for the second product."
ProgressColumn::new(Product::sale_price)
    .max(Product::price)
    .placeholder("Not on sale"),
```

If the maximum is missing or zero, or if the user may not see it, the cell shows the value alone.

### Calculating the maximum

If the maximum depends on the record, use `max_with`. In this example, the warehouse keeps a minimum and a maximum stock level for each product. The function runs on the server and returns the second number:

```rs preview="A Stock column showing 25 of 60 for one product and 64 of 120 for another."
ProgressColumn::new(Product::stock).max_with(|product: &Product| {
    product.stock_levels.as_ref().map(|levels| levels[1])
}),
```

To show the number without a bar, return `None`.

:::warning
Everyone who sees the column can read the maximum. If you calculate it from a private value, [restrict the column](columns.md#restricting-access-to-a-column).
:::

## Changing the bar's color

By default, a bar uses the primary color and changes to the success color when it's full. You may set the starting color using `color` and change it at certain percentages using `thresholds`.

In this example, the bar starts red, turns amber at 20% and green at 50%:

```rs preview="A Stock column with an amber bar beside 25 of 100 and a green bar beside 64 of 100."
ProgressColumn::new(Product::stock)
    .max_value(100)
    .color(Color::Danger)
    .thresholds([(20, Color::Warning), (50, Color::Success)]),
```

Halogen uses the highest threshold the value reaches. If you give the same percentage two colors, the last one wins.

### Warning when a value gets too high

Sometimes a full bar is bad news. If a product's cost reaches its selling price, you earn nothing from it. In that case, use `lower_is_better`. The bar shows a warning from 75% and the danger color from 100%:

```rs preview="An amber bar for a cost of 80 out of 100, a full red bar for 110 out of 100 and No cost yet for a missing cost."
ProgressColumn::new(Product::cost)
    .max(Product::price)
    .placeholder("No cost yet")
    .lower_is_better(),
```

If only some users may [see product costs](columns.md#restricting-access-to-a-column), apply the same policy to this column.

## Explaining a value

You may add a line below the bar using `description_with`. Here, only products with fewer than 30 units get a reminder:

```rs preview="A Stock column with Running low under the bar of 25 of 100, and no text under the bar of 64 of 100."
ProgressColumn::new(Product::stock)
    .max_value(100)
    .description_with(|product: &Product| {
        (product.stock < 30).then(|| "Running low".to_owned())
    }),
```

To show text on hover or focus, use `tooltip_with`:

```rs
ProgressColumn::new(Product::stock)
    .max_value(100)
    .tooltip_with(|product: &Product| {
        format!("{} units in stock", product.stock)
    }),
```

Both functions run on the server for each record. If a row doesn't need an explanation, return `None`.

## Measuring related records

You may measure how many related records there are using `ProgressColumn::count`. Here, the shop rewards customers on their tenth order:

```rs preview="Ethan Carter with a bar for 7 of 10 orders and Poppy Turner with a bar for 1 of 10."
ProgressColumn::count(Customer::orders)
    .label("Loyalty")
    .max_value(10),
```

If the reward depends on how much a customer spends, use `ProgressColumn::sum`. Pass the relationship and the field to add up:

```rs preview="Ethan Carter with a full bar for 1,149 of 1,000 and Poppy Turner with a short bar for 129 of 1,000."
ProgressColumn::sum(Customer::orders, Order::total)
    .label("Spent")
    .max_value(1_000.0),
```

:::warning
A count or a sum includes every related record that isn't in the trash, even those the user may not view. In a list of records that several tenants share, it includes those of the current tenant alone. If the number is private, [restrict the column](columns.md#restricting-access-to-a-column).
:::

Your team may [sort by a count or a sum](relationship-columns.md#sorting-by-a-total) once you make the column sortable.

A progress column needs a number. For example, if you pass the product status, the compiler rejects the column:

```rust,compile_fail title="src/admin/resources/products.rs"
use halogen::table::{ProgressColumn, Table};

use crate::models::Product;

fn table(table: Table<Product>) -> Table<Product> {
    table.columns([ProgressColumn::new(Product::status)])
}
```

The compiler reports:

```text
error[E0277]: a number modifier or constraint can't apply to a column of type `ProductStatus`
```

## Available methods

A progress column also has the [methods that columns share](columns.md).

| Option | Method | Does |
|---|---|---|
| Value | `ProgressColumn::new` | Show a number as a bar. |
| Maximum | `max_value`, `max`, `max_with` | Use a fixed target, a field or a function. |
| Colors | `color`, `thresholds` | Choose the starting color and when it changes. |
| Warning | `lower_is_better` | Warn at 75% and show danger at 100%. |
| Missing value | `placeholder` | Show text when the number is missing. |
| Context | `description_with`, `tooltip_with` | Explain the bar below it or on hover and focus. |
| Related records | `ProgressColumn::count`, `ProgressColumn::sum` | Measure a count or sum against a target. |
