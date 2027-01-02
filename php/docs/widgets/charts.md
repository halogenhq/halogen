# Charts

Draw lines, bars, shares and points, from your own numbers or straight from your records.

## Introduction

A chart draws your figures, so your team can see a change or a difference at a glance. You may pass the names below the bars to `labels`, and the values to `dataset`:

```php title="app/Admin/Widgets/OrdersPerDay.php" preview="A bar chart of orders on Mon, Tue and Wed, at 12, 9 and 15."
use Halogen\Widgets\Chart;
use Halogen\Widgets\ChartWidget;
use Halogen\Widgets\Context;
use Halogen\Widgets\Dataset;

final class OrdersPerDay extends ChartWidget
{
    public function content(Context $context): Chart
    {
        return Chart::bar()
            ->labels(['Mon', 'Tue', 'Wed'])
            ->dataset(Dataset::make('Orders', [12, 9, 15]));
    }
}
```

A dataset has a name and one value for each label. You create it with `Dataset::make`.

You return a chart from the `content` method of a [widget](index.md). The widget extends `ChartWidget`. Most charts don't need their numbers written out like this. Halogen can count your records [over time](#trends) or [by group](#partitions).

Below each chart, the user may open **Show the data** to read the same figures in a table, where a figure may [link to its records](#links). This also makes the chart usable with a screen reader.

## Choosing the kind of chart

Each kind has a constructor of its own, such as `Chart::bar` in the last example. If the kind comes from a variable, pass it to `Chart::make` instead:

```php
use Halogen\Widgets\Chart;
use Halogen\Widgets\Dataset;

return Chart::make($type)
    ->labels(['Oct', 'Nov', 'Dec'])
    ->dataset(Dataset::make('Orders', [210, 244, 301]));
```

### Lines and areas

A `line` chart shows how values change. In this example, two datasets share the same labels, and the chart adds a legend:

```php preview="A line chart with a legend. From October to December, orders rise from 210 to 244 to 301. Returns are 9, 12 and 11."
use Halogen\Schema\Color;

return Chart::line()
    ->labels(['Oct', 'Nov', 'Dec'])
    ->dataset(Dataset::make('Orders', [210, 244, 301])->color(Color::Primary))
    ->dataset(Dataset::make('Returns', [9, 12, 11])->color(Color::Danger));
```

Halogen gives each dataset its own color. You may set another one using the `color` method, as the example does for the returns.

To fill the area below the line, use `area`:

```php preview="An area chart of orders rising from 210 in October to 301 in December."
return Chart::area()
    ->labels(['Oct', 'Nov', 'Dec'])
    ->dataset(Dataset::make('Orders', [210, 244, 301]));
```

### Shares of a whole

When the values add up to a whole, you may draw them as slices using `pie`. A `doughnut` is the same with a hole in the middle:

```php preview="A pie chart of orders by shipping method, with Standard the largest slice, then Express and Pickup."
return Chart::pie()
    ->labels(['Standard', 'Express', 'Pickup'])
    ->dataset(Dataset::make('Orders', [182, 74, 45]));
```

A `polarArea` chart gives every slice the same angle, and a larger value reaches further out:

```php preview="A polar area chart of the same three shipping methods, with Standard reaching furthest."
return Chart::polarArea()
    ->labels(['Standard', 'Express', 'Pickup'])
    ->dataset(Dataset::make('Orders', [182, 74, 45]));
```

These three kinds draw one dataset. If you pass more, only the first appears.

### Several scores at once

A `radar` chart has one axis for each label. It works well when you compare two things on the same scores:

```php preview="A radar chart of five customer ratings, this year against last year."
return Chart::radar()
    ->labels(['Price', 'Quality', 'Delivery', 'Packaging', 'Support'])
    ->dataset(Dataset::make('This year', [4.1, 4.6, 3.8, 4.4, 4.7]))
    ->dataset(Dataset::make('Last year', [4.3, 4.2, 3.1, 4.0, 4.5]));
```

### Points and bubbles

To see how two values vary together, use a `scatter` chart. It has no labels. Its dataset comes from `Dataset::points`, and each point has two numbers, here a price and the units sold:

```php preview="A scatter chart of two products, one priced at 49 with 120 units sold and one at 199 with 31."
// Each product: its price, and the units sold last month.
return Chart::scatter()->dataset(Dataset::points('Products', [[49, 120], [199, 31]]));
```

A `bubble` chart adds a third number, which sets the size of the bubble. Its dataset comes from `Dataset::bubbles`:

```php preview="A bubble chart of three categories by price, units sold and size."
// Each category: its average price, the units sold and the products in it.
return Chart::bubble()
    ->dataset(Dataset::bubbles('Categories', [[49, 120, 6], [89, 74, 3], [199, 31, 9]]));
```

### Stacking the bars

If the datasets are parts of one total, you may stack them using the `stacked` method. The height of each bar is then the total:

```php preview="A stacked bar chart of Standard and Express orders from October to December."
return Chart::bar()
    ->labels(['Oct', 'Nov', 'Dec'])
    ->dataset(Dataset::make('Standard', [141, 158, 182]))
    ->dataset(Dataset::make('Express', [69, 86, 119]))
    ->stacked();
```

### Turning the bars

If the labels are long, you may turn the bars on their side using the `horizontal` method. Each label then has a line of its own:

```php preview="A horizontal bar chart of units sold for three products with long names."
return Chart::bar()
    ->labels(['Aria Wireless Headphones', 'Ceramic Travel Mug', 'Felt Desk Mat'])
    ->dataset(Dataset::make('Units', [120, 96, 71]))
    ->horizontal();
```

This method only works on a bar chart.

## Showing change over time

You don't need to group your records by date. A trend does it for you. In this example, the chart shows the new customers of the last 12 months:

```php preview="A bar chart of new customers for each month from January to December."
use App\Models\Customer;
use Halogen\Eloquent\Columns;
use Halogen\Schema\Interval;
use Halogen\Widgets\Chart;
use Halogen\Widgets\Trend;

$customers = $context->scope(Customer::query());
$months = Trend::of($customers, (new Columns(Customer::class))->created_at)
    ->per(Interval::Month)
    ->last(12)
    ->count();

return Chart::bar()->trend('New customers', $months);
```

You pass a query and a date column to `Trend::of`. Then, choose the steps:

- `per` sets the length of a step. It may be a minute, an hour, a day, a week, a month or a year. By default, it is a day.
- `last` sets how many steps to show, with the current one included. By default, there are 30.

Pass your query through `$context->scope` first, so each user only sees [their own records](index.md#reading-the-right-records). A trend runs one query, however many steps it has.

Finally, choose what to calculate. Use `count` for the number of records, or `sum`, `avg`, `min` or `max` for a numeric column. Here is a whole widget, which adds up the revenue of each week:

```php title="app/Admin/Widgets/RevenuePerWeek.php" preview="An area chart of revenue per week over 16 weeks, with a smooth line and dollar amounts on the axis."
use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Eloquent\Columns;
use Halogen\Schema\Curve;
use Halogen\Schema\Interval;
use Halogen\Schema\NumberFormat;
use Halogen\Widgets\Chart;
use Halogen\Widgets\ChartWidget;
use Halogen\Widgets\Context;
use Halogen\Widgets\Trend;

final class RevenuePerWeek extends ChartWidget
{
    public function heading(Context $context): string
    {
        return 'Revenue per week';
    }

    public function description(Context $context): string
    {
        return 'The last 16 weeks, cancelled orders excluded.';
    }

    public function content(Context $context): Chart
    {
        $order = new Columns(Order::class);
        $paid = $context->scope(Order::query())->whereNot('status', OrderStatus::Cancelled);
        $weeks = Trend::of($paid, $order->placed_at)->per(Interval::Week)->last(16)->sum($order->total);

        return Chart::area()
            ->trend('Revenue', $weeks)
            ->curve(Curve::Smooth)
            ->yAxis(new NumberFormat(currency: 'USD', decimalPlaces: 0));
    }
}
```

The `trend` method takes a name and the result, and sets both the labels and the values of the chart. A step without records shows 0.

The current step isn't over yet, so the chart draws a lighter bar, or a dashed line to an open dot. The table and the tooltip add "(so far)" to its label.

You may also use the result without a chart. Each item has its value in `value`, and its `label()` method returns the date, such as `2026-12-03`. For an hour or a minute, it returns the time in UTC, such as `2026-12-03T10:00:00Z`.

A day, a week, a month and a year start at midnight in the [user's time zone](../panels/languages.md#time-zones), as the ranges of a stat do. A chart per month and a stat beside it therefore count the same records for this month. Two users in different zones may see different figures for the same day.

When the clocks change, a day has 23 or 25 hours, and each record still counts once. A column that holds a date without a time isn't converted.

### Choosing the dates

To show a fixed period, use the `between` method in place of `last`. Both days are included, and you may pass them in either order:

```php
use Carbon\CarbonImmutable;
use Carbon\WeekDay;

$orders = $context->scope(Order::query());
// The weeks of the winter sale, each from Sunday to Saturday.
$weeks = Trend::of($orders, (new Columns(Order::class))->placed_at)
    ->per(Interval::Week)
    ->firstDayOfWeek(WeekDay::Sunday)
    ->between(CarbonImmutable::parse('2026-11-29'), CarbonImmutable::parse('2026-12-26'))
    ->count();

return Chart::bar()->trend('Orders', $weeks);
```

If the first day falls inside a step, the chart starts at the beginning of that step. A week starts on Monday, unless you choose another day using `firstDayOfWeek`.

### Drawing several trends

You may add more than one trend to a chart. Give them the same steps and the same period, because each one replaces the labels of the last:

```php preview="A stacked bar chart of new customers per week, in Germany and in France."
$chart = Chart::bar()->stacked();
$customer = new Columns(Customer::class);

foreach (['Germany', 'France'] as $country) {
    $customers = $context->scope(Customer::query())->where('country', $country);
    $weeks = Trend::of($customers, $customer->created_at)->per(Interval::Week)->last(8)->count();
    $chart->trend($country, $weeks);
}

return $chart;
```

## Comparing groups

A partition counts your records by the value of a column. In this example, the chart shows how many orders are in each status:

```php title="app/Admin/Widgets/OrdersByStatus.php" preview="A doughnut of orders by status with a legend, with Delivered the largest slice."
use App\Models\Order;
use Halogen\Eloquent\Columns;
use Halogen\Widgets\Chart;
use Halogen\Widgets\ChartWidget;
use Halogen\Widgets\Context;
use Halogen\Widgets\Partition;

final class OrdersByStatus extends ChartWidget
{
    public function heading(Context $context): string
    {
        return 'Orders by status';
    }

    public function description(Context $context): string
    {
        return 'Placed in the last 30 days.';
    }

    public function content(Context $context): Chart
    {
        $orders = $context->scope(Order::query())->where('placed_at', '>=', now()->subDays(30));
        $statuses = Partition::by($orders, (new Columns(Order::class))->status)->count();

        return Chart::doughnut()->partition('Orders', $statuses);
    }
}
```

Pass the query and the column to `Partition::by`. If the model casts the column to an [enum](../resources/enums.md), each case is a group, with its label.

Like a trend, a partition ends with `count`, `sum`, `avg`, `min` or `max`. The `partition` method takes a name and the result, and it replaces the labels of the chart.

The groups follow the order of your options, and a value that no record has shows 0. Records with another value, or with none, are counted together under **Other**, which only appears when it isn't 0. A chart shows up to 49 groups besides **Other**, and further options go there too.

Any column that is cast to an enum works, such as the shipping method of the orders:

```php
$order = new Columns(Order::class);
$methods = Partition::by($context->scope(Order::query()), $order->shipping_method)->count();

return Chart::pie()->partition('Orders', $methods);
```

For other values, name the groups yourself with `options`, as in `->options(['card' => 'Card', 'cash' => 'Cash'])`.

A boolean column has two groups, "Yes" and "No", so you don't need to name them:

```php
$order = new Columns(Order::class);
$wrapped = Partition::by($context->scope(Order::query()), $order->gift_wrap)->count();

return Chart::pie()->partition('Gift wrap', $wrapped);
```

### Grouping by a related record

You may also group by a relationship, such as the product of each order line. Pass the related column to `Partition::by`. In this example, the bars carry the names of the products:

```php title="app/Admin/Widgets/UnitsByProduct.php" preview="A horizontal bar chart of the units sold of 16 products, sorted by name."
use App\Models\OrderItem;
use Halogen\Eloquent\Columns;
use Halogen\Widgets\Chart;
use Halogen\Widgets\ChartWidget;
use Halogen\Widgets\Context;
use Halogen\Widgets\Partition;

final class UnitsByProduct extends ChartWidget
{
    public function heading(Context $context): string
    {
        return 'Units sold';
    }

    public function content(Context $context): Chart
    {
        $item = new Columns(OrderItem::class);
        $products = Partition::by($context->scope(OrderItem::query()), $item->product->name)->sum($item->quantity);

        return Chart::bar()->horizontal()->partition('Units', $products);
    }
}
```

The column to show must hold text. The relationship must be a `BelongsTo`. Records without a related record are left out.

These groups are sorted by name, and there is no limit to their number, so narrow the query if there are many.

## Opening the records behind a value

A figure often raises the next question: which records are these? You may answer it with a link to the list of the records. The user opens it with a click on the bar or the slice. On a touch screen, the first tap shows the value and the second one opens the list. Every kind of chart also has the links in **Show the data**, where the keyboard reaches them. For a line or a point, that is the only place.

For a trend, use the `urlUsing` method. It gives you the days of each step, ready for a [date filter](../tables/filters.md) of the list:

```php
use App\Admin\OrderResource;
use App\Models\Order;
use Halogen\Eloquent\Columns;
use Halogen\Widgets\Chart;
use Halogen\Widgets\ListUrl;
use Halogen\Widgets\Trend;

$order = new Columns(Order::class);
$days = Trend::of($context->scope(Order::query()), $order->placed_at)
    ->last(14)
    ->urlUsing(fn (string $days): ListUrl => ListUrl::to(OrderResource::class)->filter($order->placed_at, $days))
    ->count();

return Chart::bar()->trend('Orders', $days);
```

You build the link with the same `ListUrl` as [the link of a stat](stats.md#linking-to-the-records), and you don't need to turn it into text. The days read as `2026-12-01..2026-12-07`, with both days included. For an hour or a minute, they are times in the user's time zone, such as `2026-12-01T09:00..2026-12-01T09:59`, so the filter must keep the time too.

A partition has the same method. It gives you the value of each group, which is what a select filter on the column takes:

```php
use App\Admin\ProductResource;
use App\Models\Product;
use Halogen\Widgets\Partition;

$product = new Columns(Product::class);
$statuses = Partition::by($context->scope(Product::query()), $product->status)
    ->urlUsing(fn (string $status): ListUrl => ListUrl::to(ProductResource::class)->filter($product->status, $status))
    ->count();

return Chart::pie()->partition('Products', $statuses);
```

If you group by a relationship, you receive the key of the related record. For a boolean column, you receive `true` or `false`. **Other** holds several values, so it has no link.

If you write the numbers yourself, pass a link for each value to the `urls` method of the dataset, in the order of the values. Leave out a value that has no list with `null`:

```php
use Halogen\Widgets\Dataset;

return Chart::bar()
    ->labels(['Pending', 'Lost'])
    ->dataset(Dataset::make('Orders', [12, 3])->urls([ListUrl::to(OrderResource::class)->tab('pending'), null]));
```

The user only sees a link to a list that they may open. For everyone else, the value is plain text. If the chart counts fewer records than the list shows, add the same limits as filters, or leave out the link.

## Filtering one chart

You may let the user choose what a single chart shows, such as the period:

```php title="app/Admin/Widgets/Revenue.php" preview="A line chart of revenue with a select set to Last 13 weeks above it."
use App\Models\Order;
use Halogen\Eloquent\Columns;
use Halogen\Schema\Interval;
use Halogen\Widgets\Chart;
use Halogen\Widgets\ChartWidget;
use Halogen\Widgets\Context;
use Halogen\Widgets\Trend;

final class Revenue extends ChartWidget
{
    public function heading(Context $context): string
    {
        return 'Revenue';
    }

    public function filters(): array
    {
        return ['quarter' => 'Last 13 weeks', 'year' => 'Last 12 months'];
    }

    public function content(Context $context): Chart
    {
        $order = new Columns(Order::class);
        $revenue = Trend::of($context->scope(Order::query()), $order->placed_at);
        $revenue = $context->filter === 'year'
            ? $revenue->per(Interval::Month)->last(12)
            : $revenue->per(Interval::Week)->last(13);

        return Chart::line()->trend('Revenue', $revenue->sum($order->total));
    }
}
```

Return the choices from `filters`, each with its label. `$context->filter` holds the current one. If the user hasn't chosen yet, or the address holds an unknown choice, you receive the first one.

Only this chart reloads when the choice changes. The choice goes into the address, such as `revenue[filter]=year`, so your team may share it. To filter several widgets at once, use the [filters of the dashboard](dashboards.md#sharing-filters-between-widgets).

## Customizing the chart

### Formatting the values

You may format the values on the axis using the `yAxis` method. The same format applies when the user points at a value, and in the table:

```php preview="A bar chart of revenue whose axis reads in short dollar amounts, such as $10K."
use Halogen\Schema\NumberFormat;
use Halogen\Widgets\Chart;
use Halogen\Widgets\Dataset;

return Chart::bar()
    ->labels(['Oct', 'Nov', 'Dec'])
    ->dataset(Dataset::make('Revenue', [12500, 9800, 14300]))
    ->yAxis(new NumberFormat(compact: true, currency: 'USD'));
```

The format has these settings, and you may leave any of them out:

- `currency` shows amounts in a currency, such as `USD`.
- `decimalPlaces` sets the number of decimals.
- `divideBy` divides each value first, for example by 1000 to count in thousands.
- `minorUnits` reads amounts that you store in cents, or in the smallest unit of their currency. It replaces the divisor.
- `compact` shortens large numbers, such as "10K".
- `locale` writes the numbers by the rules of one place, such as `de-DE`.

### Choosing the language

A chart writes dates and numbers in the language of the user. To keep one language for everyone, pass a language tag to the `locale` method:

```php preview="A bar chart of Umsatz whose axis and values use German number formatting."
return Chart::bar()
    ->labels(['Oct', 'Nov', 'Dec'])
    ->dataset(Dataset::make('Umsatz', [12500, 9800, 14300]))
    ->locale('de-DE');
```

If the format of the values has a locale of its own, the numbers follow that one.

### Changing the line

By default, straight lines join the points of a line or an area. You may draw a smooth curve using the `curve` method:

```php preview="A smooth line of visitors from Monday to Friday."
use Halogen\Schema\Curve;

return Chart::line()
    ->labels(['Mon', 'Tue', 'Wed', 'Thu', 'Fri'])
    ->dataset(Dataset::make('Visitors', [320, 410, 380, 520, 470]))
    ->curve(Curve::Smooth);
```

If a value stays the same until it changes, such as a price, use `Curve::Step`.

### Limiting the height

If a chart takes too much of the page, set the most pixels it may use with the `maxHeight` method:

```php preview="A low line chart of orders from October to December."
return Chart::line()
    ->labels(['Oct', 'Nov', 'Dec'])
    ->dataset(Dataset::make('Orders', [210, 244, 301]))
    ->maxHeight(140);
```

This only makes a chart smaller. A chart is 256 pixels high, and 160 above a [list](dashboards.md#resource-widgets). A higher limit has no effect, except on horizontal bars, which take more room when they have many labels.

### Letting the user hide the chart

The `collapsible` method adds a button that hides the chart and its table:

```php preview="A bar chart headed Orders with a button in its header that hides it."
return Chart::bar()
    ->labels(['Mon', 'Tue', 'Wed'])
    ->dataset(Dataset::make('Orders', [12, 9, 15]))
    ->collapsible();
```

### Changing the empty message

A chart without values says "No data to show". You may say more using the `emptyState` method:

```php preview="An empty chart card with a box icon, the heading Nothing sold yet and the line Units show here once an order holds the product."
use Halogen\Schema\Icon;
use Halogen\Widgets\EmptyState;

return Chart::bar()->emptyState(
    EmptyState::make('Nothing sold yet')
        ->description('Units show here once an order holds the product.')
        ->icon(Icon::Package),
);
```

It has the same parts as the [empty state of stats](stats.md#empty-state), so you may add a button too. A chart whose values are all 0 still counts as a chart with data.

## Available methods

### Chart

These methods choose the kind of chart and how it looks.

| Option | Method | Does |
|---|---|---|
| Kind | `Chart::make` | Takes the kind of chart from a value. |
| Lines and bars | `line`, `area`, `bar` | Draw one value for each label. |
| Slices | `pie`, `doughnut`, `polarArea` | Draw the shares of one dataset. |
| Radar | `radar` | Draws one axis for each label. |
| Points | `scatter`, `bubble` | Place points by their own numbers. |
| Labels | `labels` | Name the values of the datasets. |
| Data | `dataset` | Adds a dataset. |
| Trend | `trend` | Adds a dataset over time, with its labels. |
| Partition | `partition` | Adds a dataset by group, with its labels. |
| Stacked | `stacked` | Puts the datasets on top of each other. |
| Horizontal | `horizontal` | Turns the bars on their side. |
| Filter | `filters` | Adds a choice above the chart. |
| Values | `yAxis` | Formats the values. |
| Locale | `locale` | Writes dates and numbers in one language. |
| Line | `curve` | Draws straight, smooth or stepped lines. |
| Height | `maxHeight` | Limits the height, in pixels. |
| Hiding | `collapsible` | Lets the user hide the chart. |
| Empty state | `emptyState` | Replaces the message of a chart without values. |

### Data

These methods give the chart its values.

| Option | Method | Does |
|---|---|---|
| Dataset | `Dataset::make` | Holds a name and one value for each label. |
| Points | `Dataset::points`, `Dataset::bubbles` | Hold two or three numbers for each point. |
| Color | `color` | Sets the color of a dataset. |
| Links | `urls`, `urlUsing` | Link the values of a dataset, a trend or a partition to their records. |
| Trend's query | `Trend::of` | Groups records by a date column. |
| Step | `per` | Sets the length of each step. |
| Period | `last`, `between` | Show the last steps or a fixed period. |
| Week | `firstDayOfWeek` | Sets the day a week starts on. |
| Partition's query | `Partition::by` | Groups records by a column or a relationship. |
| Group names | `options` | Name the groups. |
| Result | `count`, `sum`, `avg`, `min`, `max` | Calculates a value for each step or group. |
| Step's label | `TrendValue::label` | Returns the date or time that a step starts. |
