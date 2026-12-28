# Date Range Picker

Let your team choose a start and an end from one calendar.

## Introduction

A date range picker fills in a start and an end from one calendar, and saves them in two columns. Pass the start column and then the end column to `DateRangePicker::new`:

```rs title="src/admin/resources/products.rs" preview="A calendar under the Sale starts at and Sale ends at inputs, with 27 to 30 November 2026 chosen."
use halogen::form::{DateRangePicker, Form};
use halogen::table::{Table, TextColumn};

use crate::models::{Product, ProductPolicy};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl halogen::ResourceHooks for ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components([DateRangePicker::new(
            Product::sale_starts_at,
            Product::sale_ends_at,
        )])
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns([TextColumn::new(Product::name)])
    }
}
```

Your team picks the start and then the end. They may also type each one in its own input.

Both columns must hold the same kind of value, such as two moments or two dates, or the panel doesn't start.

You don't need a rule to compare the two. The server checks that the end isn't earlier than the start.

If the columns are nullable, your team may leave it empty or clear it. They can't save only one of the two dates.

## Labeling the range

By default, the range takes the label of its start column. You may name the whole range using the `label` method:

```rs title="src/admin/resources/products.rs" preview="A range named Sale window, with inputs for its start and end."
DateRangePicker::new(Product::sale_starts_at, Product::sale_ends_at)
    .label("Sale window"),
```

To rename the two inputs, use `start_label` and `end_label`:

```rs title="src/admin/resources/products.rs" preview="A range named Sale whose inputs are named Starts and Ends."
DateRangePicker::new(Product::sale_starts_at, Product::sale_ends_at)
    .label("Sale")
    .start_label("Starts")
    .end_label("Ends"),
```

If the names of the inputs say enough, you may hide the range's own label using `hidden_label`. Screen readers still read it.

You may also explain the range below its inputs using `helper_text`:

```rs title="src/admin/resources/products.rs" preview="A range named Sale with a sentence below it about the sale price."
DateRangePicker::new(Product::sale_starts_at, Product::sale_ends_at)
    .label("Sale")
    .helper_text("The store shows the sale price between these times."),
```

## Requiring the range

The `required` method asks for both ends:

```rs title="src/admin/resources/products.rs" preview="A range whose start and end are both marked as required."
DateRangePicker::new(Product::sale_starts_at, Product::sale_ends_at)
    .required(),
```

If the columns can't hold `null`, the range is already required.

## Picking days without times

If the hours don't matter, you may hide the times using `without_time`:

```rs title="src/admin/resources/products.rs" preview="Two date inputs side by side, 11/27/2026 and 11/30/2026, without times."
DateRangePicker::new(Product::sale_starts_at, Product::sale_ends_at)
    .without_time(),
```

If the columns hold moments, Halogen saves midnight UTC of each day. If they hold dates, the range never shows a time.

## Hiding the seconds

By default, both times include seconds. You may leave them out using `without_seconds`:

```rs title="src/admin/resources/products.rs" preview="A range from 12:00 AM to 11:45 PM, without seconds."
DateRangePicker::new(Product::sale_starts_at, Product::sale_ends_at)
    .without_seconds(),
```

If your [panel's defaults](fields.md#setting-panel-defaults) hide the seconds, you may show them on this range using `seconds`:

```rs title="src/admin/resources/products.rs"
DateRangePicker::new(Product::sale_starts_at, Product::sale_ends_at)
    .seconds(),
```

## Choosing a time zone

By default, the range shows both times in the user's time zone. To show them in the time zone of a place, pass the zone's name to `timezone`:

```rs title="src/admin/resources/products.rs" preview="A range from midnight on 27 November to 11:45 PM on 30 November, beside the offset GMT-5."
// Black Friday runs on New York time, wherever your team works.
DateRangePicker::new(Product::sale_starts_at, Product::sale_ends_at)
    .timezone("America/New_York"),
```

The form still sends both moments in UTC.

## Limiting the dates

You may limit both ends using `min_date` and `max_date`. The `disabled_dates` method crosses out single days:

```rs title="src/admin/resources/products.rs" preview="A calendar limited to November 2026, with 26 November crossed out."
DateRangePicker::new(Product::sale_starts_at, Product::sale_ends_at)
    .min_date(civil::date(2026, 11, 1))
    .max_date(civil::date(2026, 11, 30))
    .disabled_dates([civil::date(2026, 11, 26)]),
```

In the calendar, nobody can start or end the range on a disabled date, or choose a range that goes over one. The server only checks the start and the end.

To require a start in the future, use the `after_date` method. The server checks it when someone saves the form:

```rs title="src/admin/resources/products.rs"
DateRangePicker::new(Product::sale_starts_at, Product::sale_ends_at)
    .after_date(Date::Now),
```

To require a day after today, pass `Date::Today`. The end needs no rule of its own because it can't be earlier than the start.

## Choosing times at intervals

You may turn each time into a list using `minutes_step`:

```rs title="src/admin/resources/products.rs" preview="An open list of times every 15 minutes for the start of the range."
DateRangePicker::new(Product::sale_starts_at, Product::sale_ends_at)
    .minutes_step(15),
```

The step works as it does for a [date and time picker](date-time-picker.md#choosing-times-at-intervals).

## Adjusting the calendar

By default, a week starts on the day that is usual in your panel's [date format](../panels/languages.md#write-numbers-in-the-readers-locale). You may choose another day using `first_day_of_week`:

```rs title="src/admin/resources/products.rs" preview="An empty range whose calendar has weeks starting on Monday."
DateRangePicker::new(Product::sale_starts_at, Product::sale_ends_at)
    .first_day_of_week(Weekday::Monday),
```

## Showing the range when it applies

You may show the range only while a [condition](conditional-fields.md) holds. In this example, it appears once the product has a sale price:

```rs title="src/admin/resources/products.rs" preview="A Sale price of 199.00 with the date range below it."
TextInput::new(Product::sale_price).prefix("$"),
DateRangePicker::new(Product::sale_starts_at, Product::sale_ends_at)
    .visible_when(field(Product::sale_price).filled()),
```

The `hidden_when` method does the opposite. Both methods act on the two dates together, and a hidden range saves neither of them.

To leave the range out of the create or edit page, use `hidden_on` as you would for [any field](fields.md#showing-a-field-on-particular-pages).

## Placing the range in the form

A range takes one place in the form's columns, as a single field does. It has the same `column_span`, `column_span_full`, `column_start` and `column_order` methods as [other fields](fields.md#arranging-fields-in-columns).

## Available methods

A range only has the methods in this table, not all of those that other fields share.

| Option | Method | Does |
|---|---|---|
| Range | `DateRangePicker::new` | Fill two columns from one calendar. |
| Range label | `label` | Name the whole range. |
| Hidden label | `hidden_label` | Show the names of the inputs alone. |
| End labels | `start_label`, `end_label` | Name each input. |
| Help | `helper_text` | Explain the range below its inputs. |
| Required | `required` | Ask for both ends. |
| Days alone | `without_time` | Pick dates without times. |
| Seconds | `without_seconds`, `seconds` | Hide the seconds, or show them again. |
| Time zone | `timezone` | Show both times in another time zone. |

| Dates | `min_date`, `max_date`, `disabled_dates` | Limit the dates on offer. |
| Relative start | `after_date` | Require a start after today or now. |

| Intervals | `minutes_step` | Offer the times at a step of minutes. |
| Calendar | `first_day_of_week` | Choose the first weekday. |
| Conditions | `visible_when`, `hidden_when` | Follow another field's value. |
| Pages | `hidden_on` | Choose the pages that show the range. |


| Width | `column_span`, `column_span_full` | Span more of the form's columns. |
| Position | `column_start`, `column_order` | Choose the column and order. |
