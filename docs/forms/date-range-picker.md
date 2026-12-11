---
title: DateRangePicker
description: A field that picks a start and an end on one calendar and writes them to two date columns, the end never before the start.
type: reference
related:
  - forms/date-time-picker
  - forms/time-picker
  - panels/time-zones
  - forms/conditions
  - testing/forms
prerequisites:
  - forms
---

`DateRangePicker` uses one calendar to select a start and an end, with a separate input and stored column for each.

## Usage

```rust,standalone_crate {title="src/admin/resources/products.rs" preview="A product's form with a Sale section holding a sale price and the dates and times the sale runs between."}
# use app::*;
use halogen::form::{DateRangePicker, Derive, Form, Section, Select, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Category, Product, ProductPolicy};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            TextInput::new(Product::name).required().max_length(255),
            TextInput::new(Product::slug)
                .derive_from(Product::name, Derive::Slug)
                .required()
                .unique(),
            TextInput::new(Product::sku).label("SKU").required().max_length(32).unique(),
            TextInput::new(Product::price).prefix("$").required().min_value(0.0),
            Select::tree(Product::category_id, Category::name, Category::parent_id)
                .required(),
            Section::new("Sale").columns(2).schema((
                TextInput::new(Product::sale_price).prefix("$").min_value(0.0),
                DateRangePicker::new(Product::sale_starts_at, Product::sale_ends_at)
                    .label("Runs")
                    .minutes_step(15),
            )),
        ))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns((TextColumn::new(Product::name).searchable(),))
    }
}
# fn main() {}
```

The first calendar selection sets the starting day; the second sets the ending day. Each end has a label and, when time entry applies, a time control. The range label names the pair. Values use [`DateTimePicker`](date-time-picker.md) semantics.

The server requires both ends or neither and validates that the end is at or after the start. Clearing either input clears the pair. A non-nullable start makes the range required. A reversed sale range reports "The sale ends at field must be a date after or equal to sale starts at."

**Binds to:** two `Timestamp`, `civil::DateTime` or `civil::Date` columns, either of which may be nullable. Mixing date kinds fails boot with an error naming both columns and saying they "hold different kinds of dates".

**Compiles only on:** date columns.

<details>
<summary>Compiler rejection</summary>

```text
error[E0277]: a date component can't show a column of type `String`
   --> src/admin/resources/products.rs:6:9
    |
  6 |         DateRangePicker::new(Product::sale_starts_at, Product::name),
    |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ this column isn't a `Timestamp`, a `Date` or a `DateTime`
    |
    = help: the trait `DateTime` is not implemented for `String`
    = note: date components take a `Timestamp`, `civil::Date` or `civil::DateTime` column, or an `Option` of one
```

</details>

## Options

| Method | Takes | Does |
|---|---|---|
| [`label`](#label) | `impl Into<Label>` | Names the range |
| [`helper_text`](#helper_text) | `impl Into<String>` | Text under the range's inputs |
| [`required`](#required) | | Requires both ends |
| [`without_time`](#without_time) | | Picks days only |
| [`without_seconds`](#without_seconds), [`seconds`](#seconds) | | Leaves out or shows the seconds |
| [`timezone`](#timezone) | `&str` | Shows both instants in another zone |
| [`min_date`](#min_date), [`max_date`](#max_date) | `civil::Date` | Bounds the days of both ends |
| [`after_date`](#after_date) | `Date` | Requires a start after the current moment or day |
| [`disabled_dates`](#disabled_dates) | `civil::Date`s | Strikes days out of the calendar |
| [`hours_step`](#hours_step), [`minutes_step`](#minutes_step), [`seconds_step`](#seconds_step) | `u8` | Allows only times on the step |
| [`first_day_of_week`](#first_day_of_week) | `Weekday` | The day the calendar's weeks start on |
| [`default_focused_date`](#default_focused_date) | `civil::Date` | The month an empty calendar opens on |
| [`column_span`](#column_span), [`column_span_full`](#column_span_full), [`column_start`](#column_start), [`column_order`](#column_order) | spans and positions | Places the range in its grid |
| [`hidden_on`](#hidden_on), [`visible_when`](#visible_when), [`hidden_when`](#hidden_when) | an operation, or an `Expression` | Hides the range and both ends |

The range is a layout containing two fields and accepts the methods listed above. Options apply to both ends except `after_date`, which constrains the start.

## Labels

### `label`

Name the range with text or a catalog key. Without a label, the start column supplies one, such as **Sale starts at**.

```rust,standalone_crate {preview="A Sale window range showing November 27 through November 30, 2026."}
# use app::*;
use crate::models::Product;
use halogen::form::*;
fn form(form: Form<Product>) -> Form<Product> {
    form.components((DateRangePicker::new(
        Product::sale_starts_at,
        Product::sale_ends_at,
    )
    .label("Sale window"),))
}
# fn main() {}
```

[`label` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.label)

### `helper_text`

Place supporting text beneath the pair of inputs.

```rust,standalone_crate {preview="A Sale date range from November 27 to November 30, 2026, with each end’s time and the helper text about the sale price under it."}
# use app::*;
# use halogen::form::{DateRangePicker, Form};
# use crate::models::Product;
# fn form(form: Form<Product>) -> Form<Product> {
#     form.components((
DateRangePicker::new(Product::sale_starts_at, Product::sale_ends_at)
    .label("Sale")
    .helper_text("The store shows the sale price between these times.")
#     ,))
# }
# fn main() {}
```

[`helper_text` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.helper_text)

## Values

### `required`

Require both ends on Create and Edit. A non-nullable start already requires the range.

```rust,standalone_crate {preview="A Sale starts at range with required marks on both date inputs."}
# use app::*;
use crate::models::Product;
use halogen::form::*;
fn form(form: Form<Product>) -> Form<Product> {
    form.components((DateRangePicker::new(
        Product::sale_starts_at,
        Product::sale_ends_at,
    )
    .required(),))
}
# fn main() {}
```

[`required` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.required)

### `without_time`

Select calendar days without time controls. A `Timestamp` stores the selected day at midnight UTC.

```rust,standalone_crate {preview="A range from November 27 to November 30, 2026, with date inputs and no time controls."}
# use app::*;
use crate::models::Product;
use halogen::form::*;
fn form(form: Form<Product>) -> Form<Product> {
    form.components((DateRangePicker::new(
        Product::sale_starts_at,
        Product::sale_ends_at,
    )
    .without_time(),))
}
# fn main() {}
```

[`without_time` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.without_time)

### `without_seconds`

Omit seconds from time entry. The panel’s [form defaults](field-basics.md) can set this for all pickers.

```rust,standalone_crate {preview="A sale range with hours and minutes at each end and no seconds segments."}
# use app::*;
use crate::models::Product;
use halogen::form::*;
fn form(form: Form<Product>) -> Form<Product> {
    form.components((DateRangePicker::new(
        Product::sale_starts_at,
        Product::sale_ends_at,
    )
    .without_seconds(),))
}
# fn main() {}
```

[`without_seconds` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.without_seconds)

### `seconds`

Include seconds at both ends, overriding a panel default that omits them. Seconds are already present in the default picker.

```rust,standalone_crate
# use app::*;
use crate::models::Product;
use halogen::form::*;
fn form(form: Form<Product>) -> Form<Product> {
    form.components((DateRangePicker::new(
        Product::sale_starts_at,
        Product::sale_ends_at,
    )
    .seconds(),))
}
# fn main() {}
```

[`seconds` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.seconds)

### `timezone`

Display both instants in an IANA zone. An invalid zone, repeated declaration or use on a date or wall-time column fails boot, as with [`DateTimePicker::timezone`](date-time-picker.md#timezone).

```rust,standalone_crate {preview="A Sale starts at range shown in New York time, from November 26 at 7:00 PM to November 30 at 6:45 PM, with its GMT-5 offset."}
# use app::*;
# use halogen::form::{DateRangePicker, Form};
# use crate::models::Product;
# fn form(form: Form<Product>) -> Form<Product> {
#     form.components((
// Black Friday runs on New York time, wherever the admin who sets it up works.
DateRangePicker::new(Product::sale_starts_at, Product::sale_ends_at)
    .timezone("America/New_York")
#     ,))
# }
# fn main() {}
```

[`timezone` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.timezone)

## Bounds

### `min_date`

Set the earliest calendar day accepted at either end.

[`min_date` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.min_date)

### `max_date`

Set the latest calendar day accepted at either end.

[`max_date` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.max_date)

### `after_date`

Require the start to follow `Date::Now` or `Date::Today`, using the server clock and range zone. The end must still follow or equal the start.

```rust,standalone_crate
# use app::*;
# use halogen::form::{Date, DateRangePicker, Form};
# use crate::models::Product;
# fn form(form: Form<Product>) -> Form<Product> {
#     form.components((
DateRangePicker::new(Product::sale_starts_at, Product::sale_ends_at)
    .after_date(Date::Now)
#     ,))
# }
# fn main() {}
```

[`after_date` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.after_date)

### `disabled_dates`

Exclude the listed days from the calendar and server validation. Repeated calls add days to the exclusions.

[`disabled_dates` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.disabled_dates)

## Steps and calendar

### `hours_step`

Require hours divisible by a step between 1 and 23.

[`hours_step` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.hours_step)

### `minutes_step`

Require minutes divisible by a step between 1 and 59. The controls list permitted times. Hour and minute steps require whole minutes unless `seconds_step` is set.

[`minutes_step` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.minutes_step)

### `seconds_step`

Show seconds and require them to be divisible by a step between 1 and 59. A step outside that range fails boot. Open the time control to see its permitted seconds.

```rust,standalone_crate
# use app::*;
use crate::models::Product;
use halogen::form::*;
fn form(form: Form<Product>) -> Form<Product> {
    form.components((DateRangePicker::new(
        Product::sale_starts_at,
        Product::sale_ends_at,
    )
    .seconds_step(15),))
}
# fn main() {}
```

[`seconds_step` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.seconds_step)

### `first_day_of_week`

Choose the weekday that begins each calendar row, such as `Weekday::Monday`.

[`first_day_of_week` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.first_day_of_week)

### `default_focused_date`

Choose the month an empty calendar opens on instead of using today.

[`default_focused_date` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.default_focused_date)

## Place and visibility

### `column_span`

Set the pair’s span in its parent grid with a fixed count or `Responsive` value.

[`column_span` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.column_span)

### `column_span_full`

Give the pair a complete row in its parent grid.

[`column_span_full` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.column_span_full)

### `column_start`

Set the pair’s one-based starting column within its parent grid.

[`column_start` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.column_start)

### `column_order`

Place negative orders before unordered components and positive orders after them. A `Responsive` value varies the order with container width.

[`column_order` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.column_order)

### `hidden_on`

Exclude the range and both fields from the specified operation.

[`hidden_on` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.hidden_on)

### `visible_when`

Show both inputs while the expression holds. The controlling field must be in the form. Hiding the range excludes both ends from submission.

```rust,standalone_crate {preview="Sale price $199.00 above a visible date range from November 27 to November 30, 2026."}
# use app::*;
use crate::models::Product;
use halogen::form::*;
fn form(form: Form<Product>) -> Form<Product> {
    form.components((
        TextInput::new(Product::sale_price).prefix("$"),
        DateRangePicker::new(Product::sale_starts_at, Product::sale_ends_at)
            .visible_when(field(Product::sale_price).filled()),
    ))
}
# fn main() {}
```

[`visible_when` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.visible_when)

### `hidden_when`

Hide the range while the expression holds. Field [authorization](field-authorization.md) must allow both ends; denying either omits the pair.

[`hidden_when` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.hidden_when)

## Testing

Submit the pair through `FormData` and assert an error on the end for a reversed range. [Test forms](../testing/forms.md) describes the helpers:

```rust,no_run,test_harness {title="tests/products.rs"}
use app::admin::resources::ProductResource;
use app::models::{Product, User};
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;
use laravel::time::{Timestamp, ToSpan};

#[laravel::test]
async fn a_sale_ends_after_it_starts(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let product = Product::factory().create().await?;
    let starts = Timestamp::now() + 48.hours();
    let input = FormData::new()
        .set(Product::sale_starts_at, starts)
        .set(Product::sale_ends_at, starts - 1.hours());

    app.halogen()
        .update::<ProductResource>(&product.slug, input)
        .acting_as(&admin)
        .submitted_from(&app.halogen().edit_url::<ProductResource>(&product.slug))
        .await
        .assert_redirect_back_with_errors(&["sale_ends_at"]);
    Ok(())
}
```

## See also

- Reference: [`DateTimePicker` and `DatePicker`](date-time-picker.md), whose options the range shares
- How-to: [Show, hide and disable fields](conditions.md)
- How-to: [Time zones and formatting](../panels/time-zones.md)
- Testing: [Test forms](../testing/forms.md)
- [`DateRangePicker` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html)
