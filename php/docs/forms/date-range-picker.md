# Date Range Picker

Let your team choose a start and an end from one calendar.

## Introduction

A date range picker fills in a start and an end from one calendar, and saves them in two columns. Pass the start column and then the end column to `DateRangePicker::make`:

```php title="app/Admin/ProductResource.php" preview="A calendar under the Sale starts at and Sale ends at inputs, with 27 to 30 November 2026 chosen."
use App\Models\Product;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\DateRangePicker;
use Halogen\Form\Form;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Product> */
final class ProductResource extends Resource
{
    public function recordTitle(Columns $product): Column
    {
        return $product->name;
    }

    public function form(Columns $product): Form
    {
        return Form::make([
            DateRangePicker::make($product->sale_starts_at, $product->sale_ends_at),
        ]);
    }

    public function table(Columns $product): Table
    {
        return Table::make([
            TextColumn::make($product->name),
        ]);
    }
}
```

Your team picks the start and then the end. They may also type each one in its own input.

Both columns must hold the same kind of value, such as two moments or two dates, or the panel doesn't start.

You don't need a rule to compare the two. The server checks that the end isn't earlier than the start.

If you don't require the range, your team may leave it empty or clear it. They can't save only one of the two dates.

## Labeling the range

By default, the range takes the label of its start column. You may name the whole range using the `label` method:

```php title="app/Admin/ProductResource.php" preview="A range named Sale window, with inputs for its start and end."
use Halogen\Form\DateRangePicker;

DateRangePicker::make($product->sale_starts_at, $product->sale_ends_at)->label('Sale window'),
```

To rename the two inputs, use `startLabel` and `endLabel`:

```php title="app/Admin/ProductResource.php" preview="A range named Sale whose inputs are named Starts and Ends."
DateRangePicker::make($product->sale_starts_at, $product->sale_ends_at)
    ->label('Sale')
    ->startLabel('Starts')
    ->endLabel('Ends'),
```

If the names of the inputs say enough, you may hide the range's own label using `hiddenLabel`. Screen readers still read it.

You may also explain the range below its inputs using `helperText`:

```php title="app/Admin/ProductResource.php" preview="A range named Sale with a sentence below it about the sale price."
DateRangePicker::make($product->sale_starts_at, $product->sale_ends_at)
    ->label('Sale')
    ->helperText('The store shows the sale price between these times.'),
```

## Requiring the range

The `required` method asks for both ends:

```php title="app/Admin/ProductResource.php" preview="A range whose start and end are both marked as required."
use Halogen\Form\DateRangePicker;

DateRangePicker::make($product->sale_starts_at, $product->sale_ends_at)->required(),
```

## Picking days without times

If the hours don't matter, you may hide the times using `withoutTime`:

```php title="app/Admin/ProductResource.php" preview="Two date inputs side by side, 11/27/2026 and 11/30/2026, without times."
use Halogen\Form\DateRangePicker;

DateRangePicker::make($product->sale_starts_at, $product->sale_ends_at)->withoutTime(),
```

If the columns hold moments, Halogen saves midnight UTC of each day. If they hold dates, the range never shows a time.

## Hiding the seconds

By default, both times include seconds. You may leave them out using `withoutSeconds`:

```php title="app/Admin/ProductResource.php" preview="A range from 12:00 AM to 11:45 PM, without seconds."
use Halogen\Form\DateRangePicker;

DateRangePicker::make($product->sale_starts_at, $product->sale_ends_at)->withoutSeconds(),
```

If your [panel's defaults](fields.md#setting-panel-defaults) hide the seconds, you may show them on this range using `seconds`.

## Choosing a time zone

By default, the range shows both times in the user's time zone. To show them in the time zone of a place, pass the zone's name to `timezone`:

```php title="app/Admin/ProductResource.php" preview="A range from midnight on 27 November to 11:45 PM on 30 November, beside the offset GMT-5."
use Halogen\Form\DateRangePicker;

// Black Friday runs on New York time, wherever your team works.
DateRangePicker::make($product->sale_starts_at, $product->sale_ends_at)->timezone('America/New_York'),
```

The form still sends both moments in UTC.

If the two times should read the same everywhere, such as the opening and closing of an event, call `withoutTimezone` instead. Halogen then saves them as they read.

## Limiting the dates

You may limit both ends using `minDate` and `maxDate`. The `disabledDates` method crosses out single days:

```php title="app/Admin/ProductResource.php" preview="A calendar limited to November 2026, with 26 November crossed out."
use Carbon\CarbonImmutable;
use Halogen\Form\DateRangePicker;

DateRangePicker::make($product->sale_starts_at, $product->sale_ends_at)
    ->minDate(CarbonImmutable::parse('2026-11-01'))
    ->maxDate(CarbonImmutable::parse('2026-11-30'))
    ->disabledDates(CarbonImmutable::parse('2026-11-26')),
```

In the calendar, nobody can start or end the range on a disabled date, or choose a range that goes over one. The server only checks the start and the end.

To require a start in the future, use the `afterDate` method. The server checks it when someone saves the form:

```php title="app/Admin/ProductResource.php"
use Halogen\Form\RelativeDate;

DateRangePicker::make($product->sale_starts_at, $product->sale_ends_at)->afterDate(RelativeDate::Now),
```

To require a day after today, pass `RelativeDate::Today`. The end needs no rule of its own because it can't be earlier than the start.

To require a range that is already over, use `beforeDate`. Its end must then come before today or before now, depending on the value you pass.

## Choosing times at intervals

You may turn each time into a list using `minutesStep`:

```php title="app/Admin/ProductResource.php" preview="An open list of times every 15 minutes for the start of the range."
use Halogen\Form\DateRangePicker;

DateRangePicker::make($product->sale_starts_at, $product->sale_ends_at)->minutesStep(15),
```

The step works as it does for a [date and time picker](date-time-picker.md#choosing-times-at-intervals).

## Adjusting the calendar

By default, a week starts on the day that is usual in your panel's [date format](../panels/languages.md#write-numbers-in-the-readers-locale). You may choose another day using `firstDayOfWeek`:

```php title="app/Admin/ProductResource.php" preview="An empty range whose calendar has weeks starting on Monday."
use Carbon\WeekDay;
use Halogen\Form\DateRangePicker;

DateRangePicker::make($product->sale_starts_at, $product->sale_ends_at)->firstDayOfWeek(WeekDay::Monday),
```

## Showing the range when it applies

You may show the range only while a [condition](conditional-fields.md) holds. In this example, it appears once the product has a sale price:

```php title="app/Admin/ProductResource.php" preview="A Sale price of 199.00 with the date range below it."
use Halogen\Form\DateRangePicker;
use Halogen\Form\TextInput;

use function Halogen\Form\field;

TextInput::make($product->sale_price)->nullable()->prefix('$'),
DateRangePicker::make($product->sale_starts_at, $product->sale_ends_at)
    ->visibleWhen(field($product->sale_price)->filled()),
```

The `hiddenWhen` method does the opposite. Both methods act on the two dates together, and a hidden range saves neither of them.

To leave the range out of the create or edit page, use `hiddenOn` as you would for [any field](fields.md#showing-a-field-on-particular-pages).

A range also has the `visibleOn`, `visibleFor`, `editableFor`, `requiredWhen`, `disabled` and `disabledWhen` methods. They work as they do for [any field](fields.md) and act on both dates.

## Placing the range in the form

A range takes one place in the form's columns, as a single field does. It has the same `columnSpan`, `columnSpanFull`, `columnStart` and `columnOrder` methods as [other fields](fields.md#arranging-fields-in-columns).

## Available methods

A range only has the methods in this table, not all of those that other fields share.

| Option | Method | Does |
|---|---|---|
| Range | `DateRangePicker::make` | Fill two columns from one calendar. |
| Range label | `label` | Name the whole range. |
| Hidden label | `hiddenLabel` | Show the names of the inputs alone. |
| End labels | `startLabel`, `endLabel` | Name each input. |
| Help | `helperText` | Explain the range below its inputs. |
| Required | `required`, `requiredWhen` | Ask for both ends. |
| Days alone | `withoutTime` | Pick dates without times. |
| Seconds | `withoutSeconds`, `seconds` | Hide the seconds, or show them again. |
| Time zone | `timezone` | Show both times in another time zone. |
| Local times | `withoutTimezone` | Keep both times as they read everywhere. |
| Dates | `minDate`, `maxDate`, `disabledDates` | Limit the dates on offer. |
| Relative start | `afterDate` | Require a start after today or now. |
| Relative end | `beforeDate` | Require an end before today or now. |
| Intervals | `minutesStep` | Offer the times at a step of minutes. |
| Calendar | `firstDayOfWeek` | Choose the first weekday. |
| Conditions | `visibleWhen`, `hiddenWhen` | Follow another field's value. |
| Pages | `hiddenOn`, `visibleOn` | Choose the pages that show the range. |
| People | `visibleFor`, `editableFor` | Show or edit the range by a policy. |
| Locking | `disabled`, `disabledWhen` | Show the range without letting anyone change it. |
| Width | `columnSpan`, `columnSpanFull` | Span more of the form's columns. |
| Position | `columnStart`, `columnOrder` | Choose the column and order. |
