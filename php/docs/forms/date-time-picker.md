# Date & Time Picker

Let your team pick a date, a time of day or both.

## Introduction

A date and time picker lets your team type a date and time or choose the date from a calendar:

```php title="app/Admin/OrderResource.php" preview="An open calendar under the Shipped at input, with 15 November 2026 chosen."
use App\Models\Order;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\DateTimePicker;
use Halogen\Form\Form;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Order> */
final class OrderResource extends Resource
{
    public function recordTitle(Columns $order): Column
    {
        return $order->number;
    }

    public function form(Columns $order): Form
    {
        return Form::make([
            DateTimePicker::make($order->shipped_at),
        ]);
    }

    public function table(Columns $order): Table
    {
        return Table::make([
            TextColumn::make($order->number),
        ]);
    }
}
```

In your model, cast the column to `datetime` or `date`, or to the immutable form of one.

The picker shows a moment in the user's time zone, with its offset beside the time. The form always sends it in UTC, so two people in different places save the same moment. When several inputs beside each other share a time zone, the form shows it once, after the last of them.

If the user chooses a date without a time, the picker fills in midnight. If they clear the input, a nullable column saves `null`.

Like every field, a picker has methods for its [label, help and required mark](fields.md). For a start and an end, use a [date range picker](date-range-picker.md).

## Picking a date without a time

For a birthday or a due date, use `DatePicker::make`. It returns the same picker without the time:

```php title="app/Admin/CustomerResource.php" preview="A Birthday input holding 04/12/1988, with help text and no time."
use Halogen\Form\DatePicker;

DatePicker::make($customer->birthday)->helperText('The shop sends a coupon on the day.'),
```

In the calendar, your team picks the month and the year from their own lists. The years go from ten years before the one shown to ten years after it. If you set both an [earliest and a latest date](#limiting-the-dates), they go from one to the other instead.

You may also call the `withoutTime` method on a date and time picker:

```php title="app/Admin/ProductResource.php"
use Halogen\Form\DateTimePicker;

DateTimePicker::make($product->sale_starts_at)->withoutTime(),
```

If the column holds a moment, Halogen saves midnight UTC of the chosen date, and the date reads the same in every time zone. A record keeps the time that it has until someone chooses another date. A date column never shows a time, so you don't need this method there.

## Hiding the seconds

By default, the time includes seconds. You may leave them out using the `withoutSeconds` method. A time that the user chooses is then saved with zero seconds:

```php title="app/Admin/OrderResource.php" preview="A Shipped at input whose time reads 04:05 PM, without seconds."
use Halogen\Form\DateTimePicker;

DateTimePicker::make($order->shipped_at)->withoutSeconds(),
```

If your [panel's defaults](fields.md#setting-panel-defaults) hide the seconds everywhere, you may show them on one picker using `seconds`:

```php title="app/Admin/OrderResource.php"
DateTimePicker::make($order->shipped_at)->seconds(),
```

## Working with time zones

### Choosing a time zone

Sometimes the time belongs to a place rather than to the person who reads it. You may show it in that place's time zone by passing the zone's name to the `timezone` method:

```php title="app/Admin/OrderResource.php" preview="A Shipped at input showing 10:05 AM beside the offset GMT-6."
use Halogen\Form\DateTimePicker;

// The warehouse hands parcels to the carrier on Chicago time.
DateTimePicker::make($order->shipped_at)->timezone('America/Chicago'),
```

The form still sends the moment in UTC. The panel doesn't start if the time zone doesn't exist, or if the column holds a date alone.

### Keeping a local time

An appointment at 10 am should stay at 10 am, whatever the reader's time zone. For this, use the `withoutTimezone` method:

```php title="app/Admin/Actions/Pickups.php" preview="A Collect at input holding 10:00 AM on 20 November 2026, with no offset beside it."
DateTimePicker::make($pickup->collect_at)->withoutTimezone()->required(),
```

Halogen saves the date and time as they read, without converting them.

## Limiting the dates

You may set the earliest and latest dates using `minDate` and `maxDate`. Your team may still choose these two dates, and the calendar offers nothing outside them:

```php title="app/Admin/ProductResource.php" preview="A calendar for November 2026 that offers no day of December and no other month."
use Carbon\CarbonImmutable;
use Halogen\Form\DateTimePicker;

DateTimePicker::make($product->sale_starts_at)
    ->minDate(CarbonImmutable::parse('2026-11-01'))
    ->maxDate(CarbonImmutable::parse('2026-11-30')),
```

If some days in between aren't available, pass them to the `disabledDates` method. The calendar crosses them out:

```php title="app/Admin/OrderResource.php" preview="A calendar for December 2026 with 25 December and 1 January crossed out."
// The carrier doesn't collect on public holidays.
DateTimePicker::make($order->shipped_at)
    ->disabledDates(CarbonImmutable::parse('2026-12-25'), CarbonImmutable::parse('2027-01-01')),
```

The server checks all of these limits too. If the picker shows a time, each day starts at midnight in the time zone it shows.

### Comparing with today or now

The `afterDate` method requires a date after today or a time after now. The server checks it when the user saves the form:

```php title="app/Admin/ProductResource.php"
use Halogen\Form\RelativeDate;

DateTimePicker::make($product->sale_starts_at)->afterDate(RelativeDate::Now),
```

To accept only the past, use `beforeDate`:

```php title="app/Admin/OrderResource.php"
DateTimePicker::make($order->placed_at)->beforeDate(RelativeDate::Now)->required(),
```

`RelativeDate::Now` compares the exact moment, and `RelativeDate::Today` compares whole days. With `RelativeDate::Today`, both methods refuse any time today.

If the picker has no time, today counts as before now, because the day has already begun.

### Comparing with another picker

You may compare a picker with another field of the same form. In this example, a sale can't end before it starts, but it may end at the same moment:

```php title="app/Admin/ProductResource.php"
DateTimePicker::make($product->sale_starts_at),
DateTimePicker::make($product->sale_ends_at)->afterOrEqual($product->sale_starts_at),
```

If the two can't be equal, use `after`. For the opposite direction, use `before` or `beforeOrEqual`:

```php title="app/Admin/ProductResource.php"
DateTimePicker::make($product->sale_starts_at)->before($product->sale_ends_at),
DateTimePicker::make($product->sale_ends_at),
```

The error appears on the field that has the method. Compare a date with a date and a moment with a moment.

## Choosing times at intervals

You may offer only some times using `minutesStep`. Your team then chooses the time from a list:

```php title="app/Admin/ProductResource.php" preview="An open list of times every 15 minutes, starting at 12:00 AM."
use Halogen\Form\DateTimePicker;

DateTimePicker::make($product->sale_starts_at)->minutesStep(15),
```

The step goes from 1 to 59 minutes, and the list starts again with each hour. For example, a step of 25 offers 9:00, 9:25, 9:50 and then 10:00.

A time from the list has no seconds, even if you call `seconds`.

## Adjusting the calendar

By default, a week starts on the day that is usual in your panel's [date format](../panels/languages.md#write-numbers-in-the-readers-locale). You may choose another day using `firstDayOfWeek`:

```php title="app/Admin/OrderResource.php" preview="A calendar for November 2026 whose weeks start on Monday."
use Carbon\WeekDay;
use Halogen\Form\DateTimePicker;

DateTimePicker::make($order->shipped_at)->firstDayOfWeek(WeekDay::Monday),
```

## Adding an icon

You may show an icon before the date using `prefixIcon`:

```php title="app/Admin/OrderResource.php" preview="A Shipped at input with a truck before the date."
use Halogen\Form\DateTimePicker;
use Halogen\Schema\Icon;

DateTimePicker::make($order->shipped_at)->prefixIcon(Icon::Truck),
```

To put it after the date, use `suffixIcon`:

```php title="app/Admin/OrderResource.php" preview="A Shipped at input with a truck between the date and the calendar button."
DateTimePicker::make($order->shipped_at)->suffixIcon(Icon::Truck),
```

## Using the browser's picker

You may use the date input that comes with the browser or phone by calling the `native` method:

```php title="app/Admin/OrderResource.php" preview="A Shipped at input drawn by the browser, with the date and time in one box."
use Halogen\Form\DateTimePicker;

DateTimePicker::make($order->shipped_at)->native(),
```

The browser follows the earliest and latest dates. It doesn't cross out disabled dates, list the times at your interval or start the week on the day you chose. The server still checks the disabled dates and the interval.

## Setting a default value

You may fill in the date on the create page using the `default` method:

```php title="app/Admin/ProductResource.php"
use Carbon\CarbonImmutable;
use Halogen\Form\DateTimePicker;

DateTimePicker::make($product->sale_starts_at)->withoutTime()->default(CarbonImmutable::parse('2027-11-26')),
```

If the value isn't known until someone opens the form, pass a function to `defaultUsing`:

```php title="app/Admin/OrderResource.php"
// A phone order is placed as the call ends.
DateTimePicker::make($order->placed_at)->defaultUsing(fn () => now()),
```

A [default](fields.md#setting-a-default) never changes a record that already exists.

## Picking a time of day

When there is no date at all, use a time picker. A time of day has no time zone, so everyone sees the same time:

```php title="app/Admin/OrderResource.php" preview="A Deliver after input holding 06:30:00 PM, with help text below."
use Halogen\Form\TimePicker;

TimePicker::make($order->deliver_after)->helperText('When the customer is home to take the parcel.'),
```

The column may hold a time or text. Halogen saves the time as text such as `18:30:00`.

### Setting the opening hours

The `minTime` and `maxTime` methods set the earliest and latest times, and your team may choose both of them. Together with `minutesStep`, they give a short list:

```php title="app/Admin/OrderResource.php" preview="An open list of times every 30 minutes, starting at 08:00 AM."
// Couriers deliver from 8 am to 8 pm.
TimePicker::make($order->deliver_after)->minTime('08:00')->maxTime('20:00')->minutesStep(30),
```

The step goes from 1 to 59 minutes, and no time in the list has seconds. You may also use the step alone, which lists the whole day:

```php title="app/Admin/OrderResource.php"
TimePicker::make($order->deliver_after)->minutesStep(15),
```

### Hiding the time's seconds

By default, a time picker shows seconds too. You may leave them out using `withoutSeconds`:

```php title="app/Admin/OrderResource.php" preview="A Deliver after input whose time reads 06:30 PM, without seconds."
TimePicker::make($order->deliver_after)->withoutSeconds(),
```

If your panel's defaults hide the seconds, `seconds` shows them again:

```php title="app/Admin/OrderResource.php"
TimePicker::make($order->deliver_after)->seconds(),
```

### Using the browser's time input

You may use the time input that comes with the browser or phone by calling `native`:

```php title="app/Admin/OrderResource.php" preview="A Deliver after input drawn by the browser, holding 18:30."
TimePicker::make($order->deliver_after)->withoutSeconds()->native(),
```

### Setting a default time

You may start the create page with a time using `default`:

```php title="app/Admin/OrderResource.php" preview="A Deliver after input filled with 05:00:00 PM on the create page."
TimePicker::make($order->deliver_after)->default('17:00'),
```

If the time depends on who opens the form, pass a function to `defaultUsing`.

## Available methods

The pickers also have the [methods fields share](fields.md).

| Option | Method | Does |
|---|---|---|
| Date and time | `DateTimePicker::make` | Pick a date and a time. |
| Date alone | `DatePicker::make`, `withoutTime` | Pick a date without a time. |
| Seconds | `withoutSeconds`, `seconds` | Hide the seconds, or show them again. |
| Time zone | `timezone` | Show the moment on another clock. |
| Local time | `withoutTimezone` | Keep the time as it reads everywhere. |
| Dates | `minDate`, `maxDate`, `disabledDates` | Limit the dates on offer. |
| Relative dates | `afterDate`, `beforeDate` | Compare with today or now. |
| Other pickers | `after`, `afterOrEqual`, `before`, `beforeOrEqual` | Compare with another field. |
| Intervals | `minutesStep` | Offer the times at a step of minutes. |
| First weekday | `firstDayOfWeek` | Choose the calendar's first column. |
| Icons | `prefixIcon`, `suffixIcon` | Show an icon before or after the date. |
| Browser input | `native` | Use the browser's own picker. |
| Initial value | `default`, `defaultUsing` | Prefill the create page. |

A time picker has these methods of its own:

| Option | Method | Does |
|---|---|---|
| Time of day | `TimePicker::make` | Pick a time without a date. |
| Seconds | `withoutSeconds`, `seconds` | Hide the seconds, or show them again. |
| Times | `minTime`, `maxTime` | Set the earliest and latest times. |
| Interval | `minutesStep` | List a time every few minutes. |
| Browser input | `native` | Use the browser's own input. |
| Initial value | `default`, `defaultUsing` | Prefill the create page. |
