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
preview: A product's form with a Sale section holding a sale price and the dates and times the sale runs between.
---

`DateRangePicker` selects a start and end on one calendar and writes them to two columns.

![A product's "Sale" range with its calendar open, 26 to 30 November highlighted, and a start and an end input each with its own time](/previews/forms/date-range-picker.png)

## Usage

```rust,standalone_crate {title="src/admin/resources/products.rs"}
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

The calendar selects the first day, then the last. Each end has its own labelled input and optional time control. The range label names the pair. Values follow [`DateTimePicker`](date-time-picker.md) semantics.

The server requires the end to be at least the start, reporting "The sale ends at field must be a date after or equal to sale starts at." A range must have both ends or neither. Clearing one date clears both, and a non-nullable start makes the range required.

**Binds to:** two `Timestamp`, two `civil::DateTime` or two `civil::Date` columns, with either column optionally nullable. Mixing date kinds stops boot with an error naming both columns and stating they "hold different kinds of dates".

**Compiles only on:** date columns.

<details>
<summary>A range with a non-date end column</summary>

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

The range is a layout component containing two fields. Its supported methods are listed here; shared field methods are not available unless listed. Most options apply to both ends; `after_date` constrains the start.

## Labels

### `label`

Names the pair using text or a catalog key. The default comes from the start column, such as **Sale starts at**.

[`label` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.label)

### `helper_text`

Places explanatory text beneath the pair of inputs.

```rust,standalone_crate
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

Requires both ends for create and edit. A non-nullable start already makes the range required.

[`required` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.required)

### `without_time`

Selects days at both ends. For `Timestamp` columns, each day stores midnight UTC.

[`without_time` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.without_time)

### `without_seconds`

Omits seconds from entered times. The panel's [form defaults](field-basics.md) can also choose this behavior, as Shop's do.

[`without_seconds` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.without_seconds)

### `seconds`

Displays seconds even when the panel default omits them.

[`seconds` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.seconds)

### `timezone`

Displays both instants in the specified IANA zone. Invalid names, repeated zones and zones on date or wall-time columns stop boot, as with [`DateTimePicker::timezone`](date-time-picker.md#timezone).

```rust,standalone_crate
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

Sets the earliest permitted day for either end.

[`min_date` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.min_date)

### `max_date`

Sets the latest permitted day for either end.

[`max_date` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.max_date)

### `after_date`

Requires the start to follow `Date::Now` or `Date::Today`, evaluated against the server clock in the range's zone. The ordering rule keeps the end at or after that start.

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

Disables listed days for both ends and rejects them on save. Repeated calls accumulate dates.

[`disabled_dates` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.disabled_dates)

## Steps and calendar

### `hours_step`

Requires each end's hour to be a multiple of a step from 1 to 23.

[`hours_step` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.hours_step)

### `minutes_step`

Requires each end's minute to be a multiple of a step from 1 to 59. The time controls list permitted times. Hour and minute steps require whole minutes unless `seconds_step` also supplies a step.

[`minutes_step` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.minutes_step)

### `seconds_step`

Displays seconds and requires them to be a multiple of a step from 1 to 59. Any out-of-range step stops boot.

[`seconds_step` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.seconds_step)

### `first_day_of_week`

Sets the calendar's starting weekday, such as `Weekday::Monday`.

[`first_day_of_week` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.first_day_of_week)

### `default_focused_date`

Chooses the date an empty calendar opens on instead of today.

[`default_focused_date` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.default_focused_date)

## Place and visibility

### `column_span`

Sets the number of parent-grid columns occupied, using a fixed count or `Responsive` values.

[`column_span` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.column_span)

### `column_span_full`

Occupies the parent grid's full width.

[`column_span_full` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.column_span_full)

### `column_start`

Sets the starting column in the parent grid.

[`column_start` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.column_start)

### `column_order`

Sets visual grid order. Negative values place the range before unordered components; positive values place it after them. `Responsive` changes the order by container size.

[`column_order` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.column_order)

### `hidden_on`

Hides the whole range for an operation, including both underlying fields.

[`hidden_on` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.hidden_on)

### `visible_when`

Shows the range while a [condition](conditions.md) holds. Hidden ranges submit neither end.

```rust,standalone_crate
# use app::*;
# use halogen::form::{DateRangePicker, Form, field};
# use crate::models::Product;
# fn form(form: Form<Product>) -> Form<Product> {
#     form.components((
DateRangePicker::new(Product::sale_starts_at, Product::sale_ends_at)
    .visible_when(field(Product::sale_price).filled())
#     ,))
# }
# fn main() {}
```

[`visible_when` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.visible_when)

### `hidden_when`

Hides the range while the condition holds. Field [authorization](field-authorization.md) must permit both ends; otherwise the range is omitted entirely.

[`hidden_when` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.hidden_when)

## Testing

Submit both ends with `FormData` and check that a reversed range produces an error on the end. [Test forms](../testing/forms.md) covers the helpers.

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
