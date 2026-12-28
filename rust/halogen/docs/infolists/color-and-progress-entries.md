# Color & Progress Entries

Show a swatch beside each color, or a bar that fills as a number nears its target.

## Introduction

A color entry shows a swatch beside a CSS color. A progress entry shows a number beside a bar. For example, a product's page may show the colors it comes in and how full its shelf is.

## Showing colors

Pass a field that holds one color or a list to `ColorEntry::new`:

```rs title="src/admin/resources/products.rs" preview="Three swatches, each beside its hex code."
use halogen::entries::{ColorEntry, Infolist};
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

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

    fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components([ColorEntry::new(Product::colors)])
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns([TextColumn::new(Product::name)])
    }
}
```

Each color is text such as `#1d4ed8`. The entry shows this code beside the swatch, so your team can tell similar shades apart.

The compiler rejects a column that holds something else, such as a stock count:

```rust,compile_fail title="src/admin/resources/products.rs"
use halogen::entries::{ColorEntry, Infolist};

use crate::models::Product;

fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
    infolist.components([ColorEntry::new(Product::stock)])
}
```

The compiler reports:

```text
error[E0277]: a color column or entry can't show a column of type `i32`
```

### Copying the colors

You may add a copy button using `copyable`. It copies every color, separated by a comma and a space.

By default, the swatches stay on one line. You may let them continue on another using `wrap`:

```rs title="src/admin/resources/products.rs" preview="Three swatches and their codes beside a copy button."
ColorEntry::new(Product::colors).copyable().wrap(),
```

Only a list can wrap. The compiler rejects `wrap` on a single color.

## Showing progress

Suppose a shelf holds 100 units. Pass the stock to `ProgressEntry::new` and the capacity to `max_value`:

```rs title="src/admin/resources/products.rs" preview="A quarter-full bar beside 25 of 100."
ProgressEntry::new(Product::stock).max_value(100),
```

Every progress entry needs a maximum, and a fixed one must be greater than zero. If the value goes past either end, the bar stops there and the text keeps the actual number.

The value has to be a number. For example, the compiler rejects a product's status:

```rust,compile_fail title="src/admin/resources/products.rs"
use halogen::entries::{Infolist, ProgressEntry};

use crate::models::Product;

fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
    infolist.components([ProgressEntry::new(Product::status)])
}
```

The compiler reports:

```text
error[E0277]: a number modifier or constraint can't apply to a column of type `ProductStatus`
```

### Using another field as the maximum

To compare two numbers of the same record, pass the second one to `max`. Here, the bar shows how much of the price goes to the supplier:

```rs title="src/admin/resources/products.rs" preview="A bar just under half full beside 118.5 of 249."
ProgressEntry::new(Product::cost)
    .max(Product::price)
    .visible_for(ProductPolicy::view_cost),
```

If the maximum is empty, zero or negative, the entry shows the number without a bar. The same happens if the user may not see the field that holds it.

### Calculating the maximum

If the maximum depends on the record in another way, use `max_with`. Here, the warehouse keeps a low and a high level for each product, and the function returns the high one:

```rs title="src/admin/resources/products.rs" preview="A bar a little under half full beside 25 of 60."
ProgressEntry::new(Product::stock).max_with(|product: &Product| {
    product.stock_levels.as_ref().map(|levels| levels[1])
}),
```

To show the number without a bar, return `None`.

:::warning
Everyone who sees the bar can read its maximum. If you calculate it from a private value, restrict the entry using `visible_for`.
:::

### Changing the bar's color

By default, the bar uses the primary color and turns to the success color when it's full. You may set the starting color using `color` and change it at certain percentages using `thresholds`.

In this example, the bar starts red, turns amber at 20% and green at 50%:

```rs title="src/admin/resources/products.rs" preview="An amber bar, a quarter full, beside 25 of 100."
ProgressEntry::new(Product::stock)
    .max_value(100)
    .color(Color::Danger)
    .thresholds([(20, Color::Warning), (50, Color::Success)]),
```

Halogen uses the highest threshold that the number reaches.

Sometimes a full bar is bad news, such as a cost that reaches the price. In that case, use `lower_is_better`. The bar shows a warning from 75% and the danger color from 100%:

```rs title="src/admin/resources/products.rs" preview="An amber bar, four fifths full, beside 199 of 249."
ProgressEntry::new(Product::cost)
    .max(Product::price)
    .lower_is_better()
    .visible_for(ProductPolicy::view_cost),
```

### Measuring related records

You may measure how many related records there are using `ProgressEntry::count`. Here, the shop thanks a customer for their tenth order:

```rs title="src/admin/resources/customers.rs" preview="A Loyalty bar beside 7 of 10."
ProgressEntry::count(Customer::orders)
    .label("Loyalty")
    .max_value(10),
```

If the reward depends on what they spend, use `ProgressEntry::sum`. Pass the relationship and the field to add up:

```rs title="src/admin/resources/customers.rs" preview="A Spent bar beside 649 of 1,000."
ProgressEntry::sum(Customer::orders, Order::total)
    .label("Spent")
    .max_value(1_000.0),
```

Both only work in an infolist, because a form doesn't load related records. If the panel has a resource for the related records, Halogen only counts those the user may list.

## Available methods

Both entries also have the [methods that entries share](entries.md).

| Option | Method | Does |
|---|---|---|
| Colors | `ColorEntry::new` | Show a swatch and the text of each color. |
| Copy | `copyable` | Copy all the colors. |
| Wrapping | `wrap` | Let the swatches take more than one line. |
| Progress | `ProgressEntry::new` | Show a number beside a bar. |
| Maximum | `max_value`, `max`, `max_with` | Use a fixed number, a field or a function. |
| Bar color | `color`, `thresholds` | Choose the starting color and when it changes. |
| Warning | `lower_is_better` | Warn at 75% and show danger at 100%. |
| Related records | `ProgressEntry::count`, `ProgressEntry::sum` | Measure a count or a sum. |
