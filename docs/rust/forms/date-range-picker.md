---
title: DateRangePicker
description: DateRangePicker selects two ordered dates in one calendar and writes each end to its own column.
type: reference
related:
  - forms/form-state
  - forms/field-basics
  - forms/validation
  - testing/forms
prerequisites:
  - forms/form-state
---

`DateRangePicker` selects two ordered dates in one calendar and writes each end to its own column.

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

**Binds to:** two date columns of the same kind: `Timestamp`, `civil::DateTime` or `civil::Date`, with nullable variants allowed.

**Compiles only on:** supported date columns. Different date kinds fail boot. The first pick sets the start and the second sets the end. The server accepts both ends or neither and requires the end at or after the start. Clearing one end clears both; a non-nullable start requires the range.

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

| Option | Method | Takes | Does |
|---|---|---|---|
| [Field label](#label) | `label` | `impl Into<Label>` | Replace the column-derived label with text or a catalog key. |
| [Supporting text](#helper_text) | `helper_text` | `impl Into<String>` | Associate a description below the field with its control. |
| [Required value](#required) | `required` | — | Require a value on Create and Edit. |
| [Calendar days](#without_time) | `without_time` | — | Remove time entry. |
| [Hours and minutes](#without_seconds) | `without_seconds` | — | Omit seconds from entry and write whole minutes. |
| [Visible seconds](#seconds) | `seconds` | — | Show seconds, overriding a panel default that omits them. |
| [Display time zone](#timezone) | `timezone` | `&str` | Interpret and display instants in the supplied IANA zone while submitting UTC. |
| [Earliest day](#min_date) | `min_date` | `civil::Date` | Reject dates before the supplied `civil::Date`. |
| [Latest day](#max_date) | `max_date` | `civil::Date` | Reject dates after the supplied `civil::Date`. |
| [After the server clock](#after_date) | `after_date` | `Date` | Require a value later than `Date::Now`, or a later calendar day than `Date::Today`, evaluated at validation time in the picker’s zone. |
| [Unavailable days](#disabled_dates) | `disabled_dates` | `civil::Date`s | Strike the supplied days from the calendar and reject them on save. |
| [Hour increments](#hours_step) | `hours_step` | `u8` | Require an hour divisible by a step from 1 to 23. |
| [Minute increments](#minutes_step) | `minutes_step` | `u8` | Require a minute divisible by a step from 1 to 59. |
| [Second increments](#seconds_step) | `seconds_step` | `u8` | Show seconds and require them to be divisible by a step from 1 to 59. |
| [Starting weekday](#first_day_of_week) | `first_day_of_week` | `Weekday` | Choose the calendar’s starting `Weekday` instead of the request locale’s default. |
| [Empty calendar position](#default_focused_date) | `default_focused_date` | `civil::Date` | Open an empty calendar on the supplied day instead of today. |
| [Grid span](#column_span) | `column_span` | spans and positions | Choose a fixed or responsive number of parent-grid columns for the component. |
| [Full grid row](#column_span_full) | `column_span_full` | — | Span every column of the parent grid at every container size. |
| [Starting grid column](#column_start) | `column_start` | spans and positions | Choose a one-based starting column, optionally with responsive values. |
| [Visual grid order](#column_order) | `column_order` | spans and positions | Place negative orders before unordered components and positive orders after them. |
| [Excluded operation](#hidden_on) | `hidden_on` | an operation, or an `Expression` | Omit a field on the supplied Create, Edit or View operation. |
| [Visible while an expression holds](#visible_when) | `visible_when` | an operation, or an `Expression` | Evaluate the expression over live values and show the field only while it holds. |
| [Hidden while an expression holds](#hidden_when) | `hidden_when` | an operation, or an `Expression` | Hide the field while the expression holds. |

[Field basics](field-basics.md) lists shared labels, access restrictions and placement. See [Validation rules](validation-rules.md) for constraints.

## Labels

Labels name the control and helper text explains the expected value.

### Field label [#label]

Replace the column-derived label with text or a catalog key. The request locale resolves application catalog keys.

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

### Supporting text [#helper_text]

Associate a description below the field with its control. Plain text and `Text::markdown` are supported; Markdown is sanitized before display.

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

Create uses defaults; Edit loads the stored value. A default supplies an omitted create value only when the field is writable.

### Required value [#required]

`DateRangePicker::required` requires both ends on Create and Edit. A non-nullable start already makes the range required.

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

### Calendar days [#without_time]

Remove time entry. A `Timestamp` stores the selected day at midnight UTC; a civil date-time stores midnight without an offset.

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

### Hours and minutes [#without_seconds]

Omit seconds from entry and write whole minutes. This overrides the panel’s seconds default for the field.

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

### Visible seconds [#seconds]

Show seconds, overriding a panel default that omits them. Seconds appear by default unless the panel opts out.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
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

### Display time zone [#timezone]

Interpret and display instants in the supplied IANA zone while submitting UTC. Invalid names, repeated declarations and use on civil date or wall-time columns stop boot.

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

The server checks these limits when saving. Browser controls guide selection within the same limits.

### Earliest day [#min_date]

Reject dates before the supplied `civil::Date`. Instants use the picker’s zone; date-only instants use UTC. Repeated bounds retain the latest minimum.

[`min_date` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.min_date)

### Latest day [#max_date]

Reject dates after the supplied `civil::Date`. Repeated bounds retain the earliest maximum.

[`max_date` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.max_date)

### After the server clock [#after_date]

`DateRangePicker::after_date` constrains the start against `Date::Now` or `Date::Today`. The end retains its comparison against the start.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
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

### Unavailable days [#disabled_dates]

Strike the supplied days from the calendar and reject them on save. Repeated calls accumulate excluded days.

[`disabled_dates` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.disabled_dates)

## Steps and calendar

Set the permitted time increments and the calendar’s starting position.

### Hour increments [#hours_step]

Require an hour divisible by a step from 1 to 23. Invalid steps stop boot. Without a seconds step, hour and minute steps require whole minutes.

[`hours_step` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.hours_step)

### Minute increments [#minutes_step]

Require a minute divisible by a step from 1 to 59. Invalid steps stop boot. The time control lists permitted whole-minute values.

[`minutes_step` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.minutes_step)

### Second increments [#seconds_step]

Show seconds and require them to be divisible by a step from 1 to 59. Invalid steps stop boot.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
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

### Starting weekday [#first_day_of_week]

Choose the calendar’s starting `Weekday` instead of the request locale’s default.

[`first_day_of_week` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.first_day_of_week)

### Empty calendar position [#default_focused_date]

Open an empty calendar on the supplied day instead of today. This does not set a submitted default value.

[`default_focused_date` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.default_focused_date)

## Place and visibility

Place the pair together and apply visibility to both ends.

### Grid span [#column_span]

Choose a fixed or responsive number of parent-grid columns for the component.

[`column_span` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.column_span)

### Full grid row [#column_span_full]

Span every column of the parent grid at every container size.

[`column_span_full` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.column_span_full)

### Starting grid column [#column_start]

Choose a one-based starting column, optionally with responsive values. Set a span that leaves room for other fields.

[`column_start` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.column_start)

### Visual grid order [#column_order]

Place negative orders before unordered components and positive orders after them. Keyboard and screen-reader order still follows declarations.

[`column_order` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.column_order)

### Excluded operation [#hidden_on]

Omit a field on the supplied Create, Edit or View operation. The server excludes that operation’s hidden field from validation and writes.

[`hidden_on` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.hidden_on)

### Visible while an expression holds [#visible_when]

Evaluate the expression over live values and show the field only while it holds. The server evaluates it again before accepting input.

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

### Hidden while an expression holds [#hidden_when]

Hide the field while the expression holds. A hidden field contributes no submitted value unless `dehydrated_when_hidden` applies.

[`hidden_when` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.hidden_when)

## Testing

Submit an accepted value and a rejected value, then reload the record to check what persisted. The [form testing guide](../testing/forms.md) covers typed data and field-error assertions.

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

- How-to: [Validate input](validation.md)
- Reference: [Field basics](field-basics.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
