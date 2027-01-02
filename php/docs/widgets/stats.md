# Stats

Show single figures side by side, with a comparison, a small line, a goal or a link to the records.

## Introduction

A stats overview shows a few figures side by side, each on a card of its own. You may pass the cards to `StatsOverview::make`:

```php title="app/Admin/Widgets/Warehouses.php" preview="Two stat cards, Warehouses showing 2 and Carrier showing Parcelway."
use Halogen\Widgets\Context;
use Halogen\Widgets\Stat;
use Halogen\Widgets\StatsOverview;
use Halogen\Widgets\StatsOverviewWidget;

final class Warehouses extends StatsOverviewWidget
{
    public function content(Context $context): StatsOverview
    {
        return StatsOverview::make([
            Stat::make('Warehouses', 2),
            Stat::make('Carrier', 'Parcelway'),
        ]);
    }
}
```

Each stat has a label and a value. They appear in the order you pass them.

You return an overview from the `content` method of a [widget](index.md). The widget extends `StatsOverviewWidget`. Here is a whole widget, which compares the last 30 days with the 30 days before:

```php title="app/Admin/Widgets/ShopOverview.php"
use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Eloquent\Columns;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;
use Halogen\Schema\Interval;
use Halogen\Widgets\Context;
use Halogen\Widgets\Stat;
use Halogen\Widgets\StatsOverview;
use Halogen\Widgets\StatsOverviewWidget;
use Halogen\Widgets\Trend;

final class ShopOverview extends StatsOverviewWidget
{
    public function content(Context $context): StatsOverview
    {
        $order = new Columns(Order::class);
        $paid = $context->scope(Order::query())->whereNot('status', OrderStatus::Cancelled);
        $revenue = Trend::of($paid, $order->placed_at)->per(Interval::Day)->last(30)->sum($order->total);

        return StatsOverview::make([
            Stat::sum('Revenue', $paid, $order->total)
                ->comparePrevious($order->placed_at, 30)
                ->money('USD')
                ->icon(Icon::DollarSign)
                ->chartColor(Color::Success)
                ->chart($revenue),
            Stat::count('New orders', $paid)
                ->comparePrevious($order->placed_at, 30)
                ->icon(Icon::ShoppingCart),
        ]);
    }
}
```

`new Columns(Order::class)` gives you the columns of a model, as `$order` does in a form or a table.

The figure covers the last 30 days up to this minute, and the line has a point for each of the last 30 dates. The sum of the points may therefore differ a little from the figure.

## Counting records

You don't need to count the records yourself. Pass a label and a query to `Stat::count`:

```php preview="A stat card labelled Customers showing 60."
use App\Models\Customer;
use Halogen\Widgets\Stat;

Stat::count('Customers', $context->scope(Customer::query())),
```

To count only some of the records, add conditions to the query:

```php preview="A stat card labelled Out of stock showing 3."
use App\Models\Product;

Stat::count('Out of stock', $context->scope(Product::query())->where('stock', 0)),
```

These examples use `$context->scope`, so each user only counts the [records they may reach](index.md#reading-the-right-records).

### Totals and averages

For a numeric column, you may use `Stat::sum`, `Stat::avg`, `Stat::min` or `Stat::max`. The column goes last. In this example, the team sees the size of an order:

```php preview="Two stat cards, Average order showing $222.00 and Largest order showing $882.00."
use App\Models\Order;
use Halogen\Eloquent\Columns;
use Halogen\Widgets\StatsOverview;

$order = new Columns(Order::class);
$orders = $context->scope(Order::query());

return StatsOverview::make([
    Stat::avg('Average order', $orders, $order->total)->money('USD'),
    Stat::max('Largest order', $orders, $order->total)->money('USD'),
]);
```

When there are no records, a sum shows 0, and the others show a dash.

For a decimal column, the average keeps the same number of decimal places as the sum. Halogen rounds ties away from zero. For example, the average of 10.00 and 10.25 is 10.13.

## Formatting a value

### Text and numbers

If you already have the value, pass it to `Stat::make`. It may be text or a number:

```php preview="A stat card labelled Carrier showing Parcelway."
use Halogen\Widgets\Stat;

Stat::make('Carrier', 'Parcelway'),
```

Numbers follow the language of the user. For example, `1250` appears as "1,250" in English.

### Money

The `money` method shows a number as an amount. Pass the code of the currency, such as `USD`:

```php preview="A stat card labelled Shipping, this month showing $1,250.50."
Stat::make('Shipping, this month', 1250.5)->money('USD'),
```

If a figure should always follow the rules of one place, pass its locale after the currency:

```php preview="A stat card labelled Shipping, Germany showing 1.250,50 €."
Stat::make('Shipping, Germany', 1250.5)->money('EUR', 'de-DE'),
```

The method also accepts a number written as text, such as `"1250.50"`. A currency is a code of three letters, and a locale is a language tag such as `de-DE`. If the currency doesn't exist, the widget fails when it loads.

If your column stores amounts in cents, or in the smallest unit of another currency, add `minorUnits`. A sum of `1999` is then $19.99 in dollars and ¥1,999 in yen. The [goal](#targets) is read the same way, so write it in cents too.

### Dates

You may show a date or a time. Halogen writes it in the language and time zone of the user:

```php preview="Two stat cards, Last stocktake showing Dec 1, 2026 and Next pickup showing a date and a time."
use Halogen\Widgets\Formatted;

Stat::make('Last stocktake', Formatted::date($stocktake)),
Stat::make('Next pickup', Formatted::dateTime($pickup)),
```

There are four ways to show a moment:

- `Formatted::date` shows the day.
- `Formatted::dateTime` shows the day and the time.
- `Formatted::time` shows only the time.
- `Formatted::since` shows how long ago it was, such as "2 hours ago". If the moment is more than 30 days away, it shows the day.

For example, you may show when the last order came in:

```php preview="A stat card labelled Last order showing when the order was placed."
Stat::make('Last order', Formatted::since($order->placed_at)),
```

### Sizes and durations

For the size of a file or the length of a task, use `Formatted::bytes` and `Formatted::duration`. The user sees units that are easy to read:

```php preview="Two stat cards, Product images showing 1.3 GB and Time to ship showing 1 day, 7 hr."
use Carbon\CarbonInterval;

Stat::make('Product images', Formatted::bytes(1_250_000_000)),
Stat::make('Time to ship', Formatted::duration(CarbonInterval::hours(31))),
```

## Explaining a figure

### Adding an icon

You may put an icon beside the label using the `icon` method:

```php preview="A stat card labelled Customers with a people icon, showing 60."
use Halogen\Schema\Icon;
use Halogen\Widgets\Stat;

Stat::make('Customers', 60)->icon(Icon::Users),
```

### Adding a description

You may add a line below the figure using the `description` method, such as the days it covers:

```php preview="A stat card labelled Returns showing 4, with Last 30 days under the figure."
Stat::make('Returns', 4)->description('Last 30 days'),
```

The description may have an icon too. Set it using the `descriptionIcon` method:

```php preview="A stat card labelled Orders showing 318, with 12 more than last month in green beside a rising arrow."
use Halogen\Schema\Color;

Stat::make('Orders', 318)
    ->description('12 more than last month')
    ->descriptionIcon(Icon::TrendingUp)
    ->descriptionColor(Color::Success),
```

If the description has a time, a size or a duration in it, write a placeholder and fill it using `descriptionValue`. It takes the values from [the sections above](#dates), and each user sees them in their own language and time zone:

```php preview="A stat card labelled Orders today showing 18, with the time of the last one below it."
use Halogen\Widgets\Formatted;

Stat::make('Orders today', 18)
    ->description('The last one at :placed')
    ->descriptionValue('placed', Formatted::time($order->placed_at)),
```

### Choosing colors

The `color` method sets the color of the description, the line and the bar of a goal. In this example, more returns are bad news:

```php preview="A stat card labelled Returns showing 4, with Up from 1 in red under the figure."
Stat::make('Returns', 4)->description('Up from 1')->color(Color::Danger),
```

To give only the description or only the line another color, use `descriptionColor` and `chartColor`.

## Comparing with the days before

You may show how a figure has changed using the `comparePrevious` method. It takes a date column and a number of days. In this example, the stat counts the customers of the last 30 days, and compares them with the 30 days before:

```php preview="A stat card labelled New customers showing 9, with +12.5% vs the previous 30 days."
use App\Models\Customer;
use Halogen\Widgets\Stat;

Stat::count('New customers', $context->scope(Customer::query()))
    ->comparePrevious($customer->created_at, 30),
```

Halogen adds the dates to your query, so don't limit it to a period yourself. The query runs twice, once for each period.

If the days before gave zero or no value, there is nothing to compare with, and the change doesn't appear. The shortest period is one day.

### Comparing the days you name

To cover two dates instead of a number of days, use the `compareBetween` method. It takes the date column, the first day and the last day. In this example, the stat counts the customers of a sale that ran for 11 days, and compares them with the 11 days before it:

```php title="app/Admin/Widgets/ShopOverview.php"
use Illuminate\Support\Carbon;

Stat::count('New customers during the sale', $context->scope(Customer::query()))
    ->compareBetween($customer->created_at, Carbon::parse('2026-11-20'), Carbon::parse('2026-11-30')),
```

Both days count in full, from midnight to midnight in the [user's time zone](../panels/languages.md#time-zones). If the last day is today or later, both figures stop at the current time of day, so a morning is compared with a morning. A [trend](charts.md#trends) between the same dates covers the same days.

The dates may come from the [filters of a dashboard](dashboards.md#period). A stat with two dates can't offer ranges, because the dates already say what it covers.

### Letting the user choose the days

You may offer several periods using the `ranges` method. The user picks one in the corner of the card:

```php preview="A stat card labelled New customers showing 9, with a select set to Last 30 days."
use Halogen\Widgets\StatRange;

Stat::count('New customers', $context->scope(Customer::query()))
    ->comparePrevious($customer->created_at, 30)
    ->ranges(
        StatRange::days(7),
        StatRange::days(30),
        StatRange::days(90),
        StatRange::monthToDate(),
        StatRange::yearToDate(),
    ),
```

A period may be one of these:

- `StatRange::days` covers a number of days.
- `StatRange::monthToDate` covers the month so far.
- `StatRange::quarterToDate` covers the quarter so far.
- `StatRange::yearToDate` covers the year so far.

The ranges need `comparePrevious`, and its number of days must be one of them. That one is chosen at first.

The month, the quarter and the year start at midnight in the [user's time zone](../panels/languages.md#time-zones). Halogen compares each with the same part of the one before. A [trend](charts.md#trends) per month or per year starts its steps at the same moments, so its last step shows the same figure as the stat. A number of days counts back from the current time, 24 hours for each day.

The choice goes into the address, such as `shop-overview[range]=mtd`, and only this widget reloads. If several stats of an overview have ranges, they share the choice. A stat that doesn't offer the chosen range keeps its own.

## Showing a line of recent values

A small line below the figure shows where it is going. Pass at least two values to the `chart` method, oldest first:

```php preview="A stat card labelled Orders, last 7 days showing 318 above a rising green line."
use Halogen\Schema\Color;
use Halogen\Widgets\Stat;

Stat::make('Orders, last 7 days', 318)
    ->chart([38, 41, 36, 44, 52, 49, 58])
    ->chartColor(Color::Success),
```

If the stat has a comparison, the line takes the color of the change, unless you set `chartColor`.

To read the values from your database, use a [trend](charts.md#trends), which gives you one value for each day:

```php
use App\Models\Order;
use Halogen\Eloquent\Columns;
use Halogen\Schema\Interval;
use Halogen\Widgets\Trend;

$orders = $context->scope(Order::query());
$days = Trend::of($orders, (new Columns(Order::class))->placed_at)
    ->per(Interval::Day)
    ->last(30)
    ->count();

$stat = Stat::count('Orders', $orders)->chart($days);
```

## Showing a goal

If your team works toward a number, pass it to the `target` method. A bar then shows how far they are:

```php preview="A stat card labelled Revenue, last 30 days showing $21,100.00 of $25,000.00 above a bar that is mostly full."
use App\Models\Order;
use Halogen\Widgets\Stat;

Stat::sum('Revenue, last 30 days', $context->scope(Order::query()), $order->total)
    ->comparePrevious($order->placed_at, 30)
    ->money('USD')
    ->target(25_000),
```

The bar stops when the goal is reached, but the figure keeps counting. A goal of zero or less shows no bar.

### Changing the color on the way

The `thresholds` method changes the color of the bar at each percentage you name. In this example, the bar starts red, turns orange at 50% and green at 90%:

```php preview="A stat card labelled Packed today showing 34 of 60 above an orange bar that is just over half full."
use Halogen\Schema\Color;

Stat::make('Packed today', 34)
    ->target(60)
    ->color(Color::Danger)
    ->thresholds([50 => Color::Warning, 90 => Color::Success]),
```

Below the first threshold, the bar uses the color of the stat.

Sometimes the number is a limit rather than a goal, such as the space in your warehouse. The `lowerIsBetter` method warns at 75% and turns red at 100%:

```php preview="A stat card labelled Shelves in use showing 88 of 100 above a nearly full orange bar."
Stat::make('Shelves in use', 88)->target(100)->lowerIsBetter(),
```

## Linking to the records

You may turn a card into a link using the `url` method, so the user can open the records behind a figure:

```php preview="A Pending stat card showing 12, which links to the pending orders."
use Halogen\Widgets\Stat;

Stat::make('Pending', 12)->url('/admin/orders?tab=pending'),
```

You don't need to write the address by hand. `ListUrl` builds the URL of a resource's list with a tab or filter already selected:

```php
use App\Admin\OrderResource;
use App\Admin\ProductResource;
use App\Enums\ProductStatus;
use Halogen\Widgets\ListUrl;

Stat::make('Pending', 12)
    ->url(ListUrl::to(OrderResource::class)->tab('pending')),
Stat::make('Archived', 3)
    ->url(ListUrl::to(ProductResource::class)->filter($product->status, ProductStatus::Archived)),
```

Use `tab` for a [tab](../tables/tabs-and-saved-views.md) and `filter` for the filter of a column. If a filter has a name of its own, pass the name as text instead of the column. If the panel doesn't have the resource, the widget fails when it loads.

## Showing something when there are no figures

An overview without stats shows nothing at all. You may tell your team why it is empty, and what to do next, using the `emptyState` method:

```php preview="An empty card with a cart icon, the heading No orders yet, a line of text and a New order button."
use Halogen\Schema\Icon;
use Halogen\Widgets\EmptyState;
use Halogen\Widgets\StatsOverview;

return StatsOverview::make([])->emptyState(
    EmptyState::make('No orders yet')
        ->description('What the customer spends shows here.')
        ->icon(Icon::ShoppingCart)
        ->action('New order', '/admin/orders/create'),
);
```

You pass the heading to `EmptyState::make`. The `description`, `icon` and `action` methods add the rest.

A stat that shows 0 is still a figure, so it doesn't bring up the empty state. If you want it there, return an overview without stats, as this widget does for a customer who has no orders:

```php title="app/Admin/Widgets/CustomerSpend.php"
use App\Admin\OrderResource;
use App\Models\Customer;
use App\Models\Order;
use Halogen\Eloquent\Columns;
use Halogen\Schema\Icon;
use Halogen\Widgets\Context;
use Halogen\Widgets\EmptyState;
use Halogen\Widgets\Stat;
use Halogen\Widgets\StatsOverview;
use Halogen\Widgets\StatsOverviewWidget;

final class CustomerSpend extends StatsOverviewWidget
{
    public function content(Context $context): StatsOverview
    {
        $customer = $context->record(Customer::class);
        $orders = $context->scope(Order::query())->whereBelongsTo($customer);

        if ($orders->doesntExist()) {
            return StatsOverview::make([])->emptyState(
                EmptyState::make('No orders yet')
                    ->description('What the customer spends shows here.')
                    ->icon(Icon::ShoppingCart)
                    ->action('New order', OrderResource::createUrl()),
            );
        }

        return StatsOverview::make([
            Stat::count('Orders', $orders),
            Stat::sum('Spent', $orders, (new Columns(Order::class))->total)->money('USD'),
        ]);
    }
}
```

## Available methods

### Overview

These methods build the overview.

| Option | Method | Does |
|---|---|---|
| Overview | `StatsOverview::make` | Shows the stats, in order. |
| Empty state | `emptyState` | Takes the place of an overview without stats. |

| Empty state's parts | `EmptyState::make`, `description`, `icon`, `action` | Set its heading, text, icon and button. |

### Reading a figure

These methods read a figure from your records.

| Option | Method | Does |
|---|---|---|
| Query | Second argument of `Stat::count` | Starts from the records of a query. |
| Label | First argument of `Stat::count` | Replaces the label of the model or column. |
| Comparison | `comparePrevious` | Compares with the same number of days before. |
| Days you name | `compareBetween` | Covers the days between two dates, and compares with as many days before. |
| Ranges | `ranges` | Lets the user choose the period. |
| Range choices | `StatRange::days`, `monthToDate`, `quarterToDate`, `yearToDate` | Name a period. |
| Count | `Stat::count` | Counts the records. |
| Aggregates | `Stat::sum`, `avg`, `min`, `max` | Calculate over a numeric column. |

### Stat

These methods change what a card shows.

| Option | Method | Does |
|---|---|---|
| Value | `Stat::make` | Shows a value you already have. |
| Money | `money` | Shows an amount in a currency. |
| Minor units | `minorUnits` | Reads an amount and its goal in cents. |
| Locale | `money`, `numeric` | Formats the number for one place. |
| Moments | `Formatted::date`, `dateTime`, `time`, `since` | Show a date, a time or how long ago. |
| Size and duration | `Formatted::bytes`, `duration` | Show a size or a length of time. |
| Icon | `icon` | Puts an icon beside the label. |
| Description | `description`, `descriptionIcon` | Add a line and its icon below the figure. |
| Description's values | `descriptionValue` | Fills a placeholder with a formatted value. |
| Color | `color` | Colors the description, the line and the bar. |
| Separate colors | `descriptionColor`, `chartColor` | Color only the description or the line. |
| Line | `chart` | Draws recent values. |
| Goal | `target` | Fills a bar toward a number. |
| Bar colors | `thresholds`, `lowerIsBetter` | Change the bar's color by percentage. |
| Link | `url` | Opens an address on a click. |
| List address | `ListUrl::to`, `tab`, `filter` | Builds the address of a resource's list. |
