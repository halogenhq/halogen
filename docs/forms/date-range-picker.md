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

`DateRangePicker` presents two date inputs backed by one calendar, storing the start and end in separate columns.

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

The first calendar selection chooses the starting day and the second chooses the ending day. Each end has a labelled input and, where applicable, its own time control. The range label identifies the pair. Column values follow [`DateTimePicker`](date-time-picker.md) semantics.

Server validation requires the end at or after the start. A reversed sale range reports "The sale ends at field must be a date after or equal to sale starts at." The range accepts both ends or neither; clearing one clears both. A non-nullable start makes the range required.

**Binds to:** a pair of `Timestamp`, `civil::DateTime` or `civil::Date` columns. Either column may be nullable. Mixing date kinds stops boot with an error naming both columns and saying they "hold different kinds of dates".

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
| [`hidden_on`](#hidden_on), [`visible_when`](#visible_when), [`hidden_when`](#hidden_when) | an operation, or a `Condition` | Hides the range and both ends |

This is a layout containing two fields. It supports the methods listed here rather than the full shared field API. Options affect both ends except `after_date`, which constrains the start.

## Labels



### `label`

`label` names the range with text or a catalog key. The start column supplies the default label, such as **Sale starts at**.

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

`helper_text` puts supporting text beneath the two inputs:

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

`required` requires both ends on Create and Edit. A non-nullable start already makes the range required.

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

`without_time` restricts the pair to calendar days. A `Timestamp` stores each selected day at midnight UTC.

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

`without_seconds` omits seconds from time entry. The panel’s [form defaults](field-basics.md) can apply the same setting.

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

`seconds` includes seconds at both ends, overriding a panel default that omits them.

```rust,standalone_crate {preview="A sale range with seconds segments at both ends, showing 12:00:00 AM and 11:45:00 PM."}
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

`timezone` displays both instants in an IANA zone. An invalid zone, a repeated declaration or use on a date or wall-time column stops boot, as with [`DateTimePicker::timezone`](date-time-picker.md#timezone):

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

`min_date` sets the earliest calendar day accepted at either end.

[`min_date` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.min_date)

### `max_date`

`max_date` sets the latest calendar day accepted at either end.

[`max_date` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.max_date)

### `after_date`

`after_date` requires a start after `Date::Now` or `Date::Today`, evaluated with the server clock and the range zone. The end must still follow or equal the start:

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

`disabled_dates` excludes listed days from both the calendar and server validation. Repeated calls add excluded dates.

[`disabled_dates` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.disabled_dates)

## Steps and calendar



### `hours_step`

`hours_step` requires hours divisible by a step between 1 and 23.

[`hours_step` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.hours_step)

### `minutes_step`

`minutes_step` requires minutes divisible by a step between 1 and 59. Controls list the permitted times. An hour or minute step requires whole minutes unless a `seconds_step` is set.

[`minutes_step` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.minutes_step)

### `seconds_step`

`seconds_step` displays seconds and requires them to be divisible by a step between 1 and 59. A step outside that range stops boot.

```rust,standalone_crate {preview="A sale range with seconds shown at both ends, reading 12:00:00 AM and 11:45:00 PM."}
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

`first_day_of_week` selects which weekday starts each calendar row, such as `Weekday::Monday`.

[`first_day_of_week` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.first_day_of_week)

### `default_focused_date`

`default_focused_date` chooses the initial calendar month for an empty range instead of using today.

[`default_focused_date` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.default_focused_date)

## Place and visibility



### `column_span`

`column_span` sets the pair’s span in its parent grid with a fixed count or `Responsive` value.

[`column_span` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.column_span)

### `column_span_full`

`column_span_full` makes the pair occupy a complete parent-grid row.

[`column_span_full` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.column_span_full)

### `column_start`

`column_start` chooses the pair’s one-based starting column in the parent grid.

[`column_start` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.column_start)

### `column_order`

`column_order` puts negative values ahead of unordered components and positive values after them. Use `Responsive` to vary that order by container width.

[`column_order` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.column_order)

### `hidden_on`

`hidden_on` excludes the range and its two fields from the named operation.

[`hidden_on` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.hidden_on)

### `visible_when`

`visible_when` displays both inputs while its condition holds. Include the controlling field in the form. Hiding the range excludes both ends from submission:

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

`hidden_when` hides the range whenever its condition holds. Field [authorization](field-authorization.md) must permit both ends; denying either omits the whole pair.

[`hidden_when` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.hidden_when)

## Testing

Submit both dates through `FormData` and assert an error on the end when the range runs backwards. [Test forms](../testing/forms.md) explains the helpers:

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
