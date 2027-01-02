# Date & Time Picker

Let your team pick a date, a time of day or both.

## Introduction

A date and time picker lets your team type a date and time or choose the date from a calendar:

```rs title="src/admin/resources/orders.rs" preview="An open calendar under the Shipped at input, with 15 November 2026 chosen."
use halogen::form::{DateTimePicker, Form};
use halogen::table::{Table, TextColumn};

use crate::models::{Order, OrderPolicy};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl halogen::ResourceHooks for OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components([DateTimePicker::new(Order::shipped_at)])
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns([TextColumn::new(Order::number)])
    }
}
```

The column may be a `Timestamp`, a `civil::Date` or a `civil::DateTime`, or an `Option` of one.

The picker shows a moment in the user's time zone, with its offset beside the time. The form always sends it in UTC, so two people in different places save the same moment. When several inputs beside each other share a time zone, the form shows it once, after the last of them.

If the user chooses a date without a time, the picker fills in midnight. If they clear the input, a nullable column saves `null`.

Like every field, a picker has methods for its [label, help and required mark](fields.md). For a start and an end, use a [date range picker](date-range-picker.md).

## Picking a date without a time

For a birthday or a due date, use `DatePicker::new`. It returns the same picker without the time:

```rs title="src/admin/resources/customers.rs" preview="A Birthday input holding 04/12/1988, with help text and no time."
DatePicker::new(Customer::birthday)
    .helper_text("The shop sends a coupon on the day."),
```

In the calendar, your team picks the month and the year from their own lists. The years go from ten years before the one shown to ten years after it. If you set both an [earliest and a latest date](#limiting-the-dates), they go from one to the other instead.

You may also call the `without_time` method on a date and time picker:

```rs title="src/admin/resources/products.rs"
DateTimePicker::new(Product::sale_starts_at).without_time(),
```

If the column holds a moment, Halogen saves midnight UTC of the chosen date, and the date reads the same in every time zone. A record keeps the time that it has until someone chooses another date. A date column never shows a time, so you don't need this method there.

## Hiding the seconds

By default, the time includes seconds. You may leave them out using the `without_seconds` method. A time that the user chooses is then saved with zero seconds:

```rs title="src/admin/resources/orders.rs" preview="A Shipped at input whose time reads 04:05 PM, without seconds."
DateTimePicker::new(Order::shipped_at).without_seconds(),
```

If your [panel's defaults](fields.md#setting-panel-defaults) hide the seconds everywhere, you may show them on one picker using `seconds`:

```rs title="src/admin/resources/orders.rs"
DateTimePicker::new(Order::shipped_at).seconds(),
```

## Working with time zones

### Choosing a time zone

Sometimes the time belongs to a place rather than to the person who reads it. You may show it in that place's time zone by passing the zone's name to the `timezone` method:

```rs title="src/admin/resources/orders.rs" preview="A Shipped at input showing 10:05 AM beside the offset GMT-6."
// The warehouse hands parcels to the carrier on Chicago time.
DateTimePicker::new(Order::shipped_at).timezone("America/Chicago"),
```

The form still sends the moment in UTC. The panel doesn't start if the time zone doesn't exist, or if the column holds a date alone or a local time.

### Keeping a local time

An appointment at 10 am should stay at 10 am, whatever the reader's time zone. For this, use a `civil::DateTime` column:

```rs title="src/admin/actions/pickups.rs" preview="A Collect at input holding 10:00 AM on 20 November 2026, with no offset beside it."
use halogen::form::{DateTimePicker, Form};
use laravel::time::civil;
use serde::{Deserialize, Serialize};

#[derive(halogen::Input, Serialize, Deserialize)]
pub struct PickupInput {
    collect_at: civil::DateTime,
}

pub fn form(form: Form<PickupInput>) -> Form<PickupInput> {
    form.components([DateTimePicker::new(PickupInput::collect_at).required()])
}
```

Halogen saves the date and time as they read, without converting them.

## Limiting the dates

You may set the earliest and latest dates using `min_date` and `max_date`. Your team may still choose these two dates, and the calendar offers nothing outside them:

```rs title="src/admin/resources/products.rs" preview="A calendar for November 2026 that offers no day of December and no other month."
DateTimePicker::new(Product::sale_starts_at)
    .min_date(civil::date(2026, 11, 1))
    .max_date(civil::date(2026, 11, 30)),
```

If some days in between aren't available, pass them to the `disabled_dates` method. The calendar crosses them out:

```rs title="src/admin/resources/orders.rs" preview="A calendar for December 2026 with 25 December and 1 January crossed out."
// The carrier doesn't collect on public holidays.
DateTimePicker::new(Order::shipped_at)
    .disabled_dates([civil::date(2026, 12, 25), civil::date(2027, 1, 1)]),
```

The server checks all of these limits too. If the picker shows a time, each day starts at midnight in the time zone it shows.

### Comparing with today or now

The `after_date` method requires a date after today or a time after now. The server checks it when the user saves the form:

```rs title="src/admin/resources/products.rs"
DateTimePicker::new(Product::sale_starts_at).after_date(Date::Now),
```

To accept only the past, use `before_date`:

```rs title="src/admin/resources/orders.rs"
DateTimePicker::new(Order::placed_at).before_date(Date::Now),
```

`Date::Now` compares the exact moment, and `Date::Today` compares whole days. With `Date::Today`, both methods refuse any time today.

If the picker has no time, today counts as before now, because the day has already begun.

### Comparing with another picker

You may compare a picker with another field of the same form. In this example, a sale can't end before it starts, but it may end at the same moment:

```rs title="src/admin/resources/products.rs"
DateTimePicker::new(Product::sale_starts_at),
DateTimePicker::new(Product::sale_ends_at)
    .after_or_equal(Product::sale_starts_at),
```

If the two can't be equal, use `after`. For the opposite direction, use `before` or `before_or_equal`:

```rs title="src/admin/resources/products.rs"
DateTimePicker::new(Product::sale_starts_at).before(Product::sale_ends_at),
DateTimePicker::new(Product::sale_ends_at),
```

The error appears on the field that has the method. Compare a date with a date and a moment with a moment.

## Choosing times at intervals

You may offer only some times using `minutes_step`. Your team then chooses the time from a list:

```rs title="src/admin/resources/products.rs" preview="An open list of times every 15 minutes, starting at 12:00 AM."
DateTimePicker::new(Product::sale_starts_at).minutes_step(15),
```

The step goes from 1 to 59 minutes, and the list starts again with each hour. For example, a step of 25 offers 9:00, 9:25, 9:50 and then 10:00.

A time from the list has no seconds, even if you call `seconds`.

## Adjusting the calendar

By default, a week starts on the day that is usual in your panel's [date format](../panels/languages.md#write-numbers-in-the-readers-locale). You may choose another day using `first_day_of_week`:

```rs title="src/admin/resources/orders.rs" preview="A calendar for November 2026 whose weeks start on Monday."
DateTimePicker::new(Order::shipped_at).first_day_of_week(Weekday::Monday),
```

## Adding an icon

You may show an icon before the date using `prefix_icon`:

```rs title="src/admin/resources/orders.rs" preview="A Shipped at input with a truck before the date."
DateTimePicker::new(Order::shipped_at).prefix_icon(Icon::Truck),
```

To put it after the date, use `suffix_icon`:

```rs title="src/admin/resources/orders.rs" preview="A Shipped at input with a truck between the date and the calendar button."
DateTimePicker::new(Order::shipped_at).suffix_icon(Icon::Truck),
```

## Using the browser's picker

You may use the date input that comes with the browser or phone by calling the `native` method:

```rs title="src/admin/resources/orders.rs" preview="A Shipped at input drawn by the browser, with the date and time in one box."
DateTimePicker::new(Order::shipped_at).native(),
```

The browser follows the earliest and latest dates. It doesn't cross out disabled dates, list the times at your interval or start the week on the day you chose. The server still checks the disabled dates and the interval.

## Setting a default value

You may fill in the date on the create page using the `default` method:

```rs title="src/admin/resources/products.rs"
DateTimePicker::new(Product::sale_starts_at)
    .without_time()
    .default(civil::date(2027, 11, 26)),
```

If the value isn't known until someone opens the form, pass a function to `default_with`:

```rs title="src/admin/resources/orders.rs"
// A phone order is placed as the call ends.
DateTimePicker::new(Order::placed_at)
    .default_with(async |_: &User| Ok(Timestamp::now())),
```

A [default](fields.md#setting-a-default) never changes a record that already exists.

## Picking a time of day

When there is no date at all, use a time picker. A time of day has no time zone, so everyone sees the same time:

```rs title="src/admin/resources/orders.rs" preview="A Deliver after input holding 06:30:00 PM, with help text below."
TimePicker::new(Order::deliver_after)
    .helper_text("When the customer is home to take the parcel."),
```

The column's type is `civil::Time`.

### Setting the opening hours

The `min_time` and `max_time` methods set the earliest and latest times, and your team may choose both of them. Together with `minutes_step`, they give a short list:

```rs title="src/admin/resources/orders.rs" preview="An open list of times every 30 minutes, starting at 08:00 AM."
// Couriers deliver from 8 am to 8 pm.
TimePicker::new(Order::deliver_after)
    .min_time(civil::time(8, 0, 0, 0))
    .max_time(civil::time(20, 0, 0, 0))
    .minutes_step(30),
```

The step goes from 1 to 59 minutes, and no time in the list has seconds. You may also use the step alone, which lists the whole day:

```rs title="src/admin/resources/orders.rs"
TimePicker::new(Order::deliver_after).minutes_step(15),
```

### Hiding the time's seconds

By default, a time picker shows seconds too. You may leave them out using `without_seconds`:

```rs title="src/admin/resources/orders.rs" preview="A Deliver after input whose time reads 06:30 PM, without seconds."
TimePicker::new(Order::deliver_after).without_seconds(),
```

If your panel's defaults hide the seconds, `seconds` shows them again:

```rs title="src/admin/resources/orders.rs"
TimePicker::new(Order::deliver_after).seconds(),
```

### Using the browser's time input

You may use the time input that comes with the browser or phone by calling `native`:

```rs title="src/admin/resources/orders.rs" preview="A Deliver after input drawn by the browser, holding 18:30."
TimePicker::new(Order::deliver_after)
    .without_seconds()
    .native(),
```

### Setting a default time

You may start the create page with a time using `default`:

```rs title="src/admin/resources/orders.rs" preview="A Deliver after input filled with 05:00:00 PM on the create page."
TimePicker::new(Order::deliver_after).default(civil::time(17, 0, 0, 0)),
```

If the time depends on who opens the form, pass a function to `default_with`.

## Available methods

The pickers also have the [methods fields share](fields.md).

| Option | Method | Does |
|---|---|---|
| Date and time | `DateTimePicker::new` | Pick a date and a time. |
| Date alone | `DatePicker::new`, `without_time` | Pick a date without a time. |
| Seconds | `without_seconds`, `seconds` | Hide the seconds, or show them again. |
| Time zone | `timezone` | Show the moment on another clock. |
| Local time | A `civil::DateTime` column | Keep the time as it reads everywhere. |
| Dates | `min_date`, `max_date`, `disabled_dates` | Limit the dates on offer. |
| Relative dates | `after_date`, `before_date` | Compare with today or now. |
| Other pickers | `after`, `after_or_equal`, `before`, `before_or_equal` | Compare with another field. |
| Intervals | `minutes_step` | Offer the times at a step of minutes. |
| First weekday | `first_day_of_week` | Choose the calendar's first column. |
| Icons | `prefix_icon`, `suffix_icon` | Show an icon before or after the date. |
| Browser input | `native` | Use the browser's own picker. |
| Initial value | `default`, `default_with` | Prefill the create page. |

A time picker has these methods of its own:

| Option | Method | Does |
|---|---|---|
| Time of day | `TimePicker::new` | Pick a time without a date. |
| Seconds | `without_seconds`, `seconds` | Hide the seconds, or show them again. |
| Times | `min_time`, `max_time` | Set the earliest and latest times. |
| Interval | `minutes_step` | List a time every few minutes. |
| Browser input | `native` | Use the browser's own input. |
| Initial value | `default`, `default_with` | Prefill the create page. |
