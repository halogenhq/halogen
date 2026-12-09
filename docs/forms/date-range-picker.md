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

`DateRangePicker` is a field that picks a range, from a start to an end, on one calendar, and writes the two ends to two columns.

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

The user's first pick on the calendar sets the first day and the second pick the last. Each end has an input of its own, labelled by its column, with a time beside it, and the range's label names the two together. Each end writes its column as a [`DateTimePicker`](date-time-picker.md) would, and the server requires the end on or after the start: "The sale ends at field must be a date after or equal to sale starts at."

A range is whole or empty. On two nullable columns, it writes both ends or neither, and clearing one date clears both; a start that the model requires makes the range required.

**Binds to:** two columns that hold the same kind of date: two `Timestamp`s, two `civil::DateTime`s or two `civil::Date`s, each may be an `Option`. Columns of two kinds, such as an instant and a day, stop the panel's boot with a message that names both and says they "hold different kinds of dates".

**Compiles only on date columns:**

<details>
<summary><code>DateRangePicker::new</code> with an end that isn't a date</summary>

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

Every option of the range applies to both ends.

| Method | Takes | Does |
|---|---|---|
| [`label`](#label) | `impl Into<Label>` | Names the range |
| [`helper_text`](#helper_text) | `impl Into<String>` | Text under the range's inputs |
| [`required`](#required) | | Requires both ends |
| [`without_time`](#without_time) | | Picks days only |
| [`without_seconds`](#without_seconds), [`seconds`](#seconds) | | Leaves out or shows the seconds |
| [`timezone`](#timezone) | `&str` | Shows both instants in another zone |
| [`min_date`](#min_date), [`max_date`](#max_date) | `civil::Date` | Bounds the days of both ends |
| [`after_date`](#after_date) | `Date` | Requires a start after now, or today |
| [`disabled_dates`](#disabled_dates) | `civil::Date`s | Strikes days out of the calendar |
| [`hours_step`](#hours_step), [`minutes_step`](#minutes_step), [`seconds_step`](#seconds_step) | `u8` | Allows only times on the step |
| [`first_day_of_week`](#first_day_of_week) | `Weekday` | The day the calendar's weeks start on |
| [`default_focused_date`](#default_focused_date) | `civil::Date` | The month an empty calendar opens on |
| [`column_span`](#column_span), [`column_span_full`](#column_span_full), [`column_start`](#column_start), [`column_order`](#column_order) | spans and positions | Places the range in its grid |
| [`hidden_on`](#hidden_on), [`visible_when`](#visible_when), [`hidden_when`](#hidden_when) | an operation, or a `Condition` | Hides the range and both ends |

The range is a component of its own rather than a field, so these are all its options: the field options it takes are listed here.

## Labels

### `label`

Names the two inputs together, as words or a key of the application's catalog. Without it, the range takes its start column's label, so `sale_starts_at` reads **Sale starts at**.

[`label` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.label)

### `helper_text`

Shows text below the range's inputs.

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

Requires both ends on every page. A range over a start column that isn't an `Option` is required already.

[`required` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.required)

### `without_time`

Picks days only, for both ends. On two `Timestamp` columns, each day is stored as midnight UTC.

[`without_time` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.without_time)

### `without_seconds`

Picks hours and minutes only. The panel's [form defaults](field-basics.md) may leave seconds out already, as Shop's do.

[`without_seconds` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.without_seconds)

### `seconds`

Shows the seconds on a panel whose form defaults leave them out.

[`seconds` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.seconds)

### `timezone`

Shows both instants in this IANA zone rather than the panel's. A zone the IANA database doesn't know, a second zone, or a zone on columns of days or wall times stop the panel's boot, as on a [`DateTimePicker`](date-time-picker.md#timezone).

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

Rejects days before this one at either end.

[`min_date` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.min_date)

### `max_date`

Rejects days after this one at either end.

[`max_date` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.max_date)

### `after_date`

Requires a start after the moment the server validates: `Date::Now` a later moment, `Date::Today` a later day in the range's zone. The end follows, since it falls on or after the start.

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

Strikes these days out of the calendar at either end, and the server refuses them. Each call adds days.

[`disabled_dates` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.disabled_dates)

## Steps and calendar

### `hours_step`

Allows only the times whose hour is a multiple of the step, from 1 to 23, at either end.

[`hours_step` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.hours_step)

### `minutes_step`

Allows only the times whose minute is a multiple of the step, from 1 to 59. Each time input then lists the times the step allows.

[`minutes_step` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.minutes_step)

### `seconds_step`

Allows only the times whose second is a multiple of the step, from 1 to 59, and shows the seconds. A step outside its range stops the panel's boot.

[`seconds_step` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.seconds_step)

### `first_day_of_week`

Starts the calendar's weeks on this day, such as `Weekday::Monday`.

[`first_day_of_week` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.first_day_of_week)

### `default_focused_date`

Opens an empty range's calendar on this date rather than today.

[`default_focused_date` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.default_focused_date)

## Place and visibility

### `column_span`

How many columns of its grid the range spans: a number at every container size, or `Responsive` values.

[`column_span` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.column_span)

### `column_span_full`

Spans every column of its grid.

[`column_span_full` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.column_span_full)

### `column_start`

Starts the range at a column of its grid.

[`column_start` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.column_start)

### `column_order`

Places the range in its grid's order, as on any field.

[`column_order` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.column_order)

### `hidden_on`

Hides the range, and both its ends, on the create, edit or View page.

[`hidden_on` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.hidden_on)

### `visible_when`

Shows the range only while a [condition](conditions.md) holds over the form's values. A range it hides submits neither end.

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

Hides the range while a condition holds, as `visible_when` shows it.

A user who may see only one end, through a field's [authorization](field-authorization.md), sees no range at all: it shows only while they see both.

[`hidden_when` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.hidden_when)

## Testing

Send both ends with `FormData` and assert the end's error when it falls before the start. [Test forms](../testing/forms.md) covers the helpers.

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
