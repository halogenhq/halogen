# Charts

Draw lines, bars, shares and points, from your own numbers or straight from your records.

## Introduction

A chart draws your figures, so your team can see a change or a difference at a glance. You may pass the names below the bars to `labels`, and the values to `dataset`:

```rs preview="A bar chart of orders on Mon, Tue and Wed, at 12, 9 and 15."
use halogen::widgets::{ChartWidget, Dataset};
pub fn chart() -> ChartWidget {
    ChartWidget::bar()
        .labels(["Mon", "Tue", "Wed"])
        .dataset(Dataset::new("Orders", [12.0, 9.0, 15.0]))
}
```

A dataset has a name and one value for each label. You create it with `Dataset::new`.

You return a chart from the `content` method of a [widget](index.md). Most charts don't need their numbers written out like this. Halogen can count your records [over time](#trends) or [by group](#partitions).

Below each chart, the user may open **Show the data** to read the same figures in a table, where a figure may [link to its records](#links). This also makes the chart usable with a screen reader.

## Choosing the kind of chart

Each kind has a constructor of its own, such as `ChartWidget::bar` in the last example. If the kind comes from a variable, pass it to `ChartWidget::new` instead:

```rs
ChartWidget::new(chart_type)
    .labels(["Oct", "Nov", "Dec"])
    .dataset(Dataset::new("Orders", [210.0, 244.0, 301.0]))
```

### Lines and areas

A `line` chart shows how values change. In this example, two datasets share the same labels, and the chart adds a legend:

```rs preview="A line chart with a legend. From October to December, orders rise from 210 to 244 to 301. Returns are 9, 12 and 11."
ChartWidget::line()
    .labels(["Oct", "Nov", "Dec"])
    .dataset(Dataset::new("Orders", [210.0, 244.0, 301.0]).color(Color::Primary))
    .dataset(Dataset::new("Returns", [9.0, 12.0, 11.0]).color(Color::Danger))
```

Halogen gives each dataset its own color. You may set another one using the `color` method, as the example does for the returns.

To fill the area below the line, use `area`:

```rs preview="An area chart of orders rising from 210 in October to 301 in December."
ChartWidget::area()
    .labels(["Oct", "Nov", "Dec"])
    .dataset(Dataset::new("Orders", [210.0, 244.0, 301.0]))
```

### Shares of a whole

When the values add up to a whole, you may draw them as slices using `pie`. A `doughnut` is the same with a hole in the middle:

```rs preview="A pie chart of orders by shipping method, with Standard the largest slice, then Express and Pickup."
ChartWidget::pie()
    .labels(["Standard", "Express", "Pickup"])
    .dataset(Dataset::new("Orders", [182.0, 74.0, 45.0]))
```

A `polar_area` chart gives every slice the same angle, and a larger value reaches further out:

```rs preview="A polar area chart of the same three shipping methods, with Standard reaching furthest."
ChartWidget::polar_area()
    .labels(["Standard", "Express", "Pickup"])
    .dataset(Dataset::new("Orders", [182.0, 74.0, 45.0]))
```

These three kinds draw one dataset. If you pass more, only the first appears.

### Several scores at once

A `radar` chart has one axis for each label. It works well when you compare two things on the same scores:

```rs preview="A radar chart of five customer ratings, this year against last year."
ChartWidget::radar()
    .labels(["Price", "Quality", "Delivery", "Packaging", "Support"])
    .dataset(Dataset::new("This year", [4.1, 4.6, 3.8, 4.4, 4.7]))
    .dataset(Dataset::new("Last year", [4.3, 4.2, 3.1, 4.0, 4.5]))
```

### Points and bubbles

To see how two values vary together, use a `scatter` chart. It has no labels. Its dataset comes from `Dataset::points`, and each point has two numbers, here a price and the units sold:

```rs preview="A scatter chart of two products, one priced at 49 with 120 units sold and one at 199 with 31."
// Each product: its price, and the units sold last month.
ChartWidget::scatter()
    .dataset(Dataset::points("Products", [(49.0, 120.0), (199.0, 31.0)]))
```

A `bubble` chart adds a third number, which sets the size of the bubble. Its dataset comes from `Dataset::bubbles`:

```rs preview="A bubble chart of three categories by price, units sold and size."
// Each category: its average price, the units sold and the products in it.
ChartWidget::bubble().dataset(Dataset::bubbles(
    "Categories",
    [(49.0, 120.0, 6.0), (89.0, 74.0, 3.0), (199.0, 31.0, 9.0)],
))
```

### Stacking the bars

If the datasets are parts of one total, you may stack them using the `stacked` method. The height of each bar is then the total:

```rs preview="A stacked bar chart of Standard and Express orders from October to December."
ChartWidget::bar()
    .labels(["Oct", "Nov", "Dec"])
    .dataset(Dataset::new("Standard", [141.0, 158.0, 182.0]))
    .dataset(Dataset::new("Express", [69.0, 86.0, 119.0]))
    .stacked()
```

### Turning the bars

If the labels are long, you may turn the bars on their side using the `horizontal` method. Each label then has a line of its own:

```rs preview="A horizontal bar chart of units sold for three products with long names."
ChartWidget::bar()
    .labels([
        "Aria Wireless Headphones",
        "Ceramic Travel Mug",
        "Felt Desk Mat",
    ])
    .dataset(Dataset::new("Units", [120.0, 96.0, 71.0]))
    .horizontal()
```

This method only works on a bar chart.

## Showing change over time

You don't need to group your records by date. A trend does it for you. In this example, the chart shows the new customers of the last 12 months:

```rs preview="A bar chart of new customers for each month from January to December."
let customers = context.scope::<Customer>(Customer::query());
let months = Trend::of(customers, Customer::created_at)
    .per(Interval::Month)
    .last(12)
    .count()
    .await?;
Ok(ChartWidget::bar().trend("New customers", &months))
```

You pass a query and a date column to `Trend::of`. Then, choose the steps:

- `per` sets the length of a step. It may be a minute, an hour, a day, a week, a month or a year. By default, it is a day.
- `last` sets how many steps to show, with the current one included. By default, there are 30.

Pass your query through `context.scope` first, so each user only sees [their own records](index.md#reading-the-right-records). A trend runs one query, however many steps it has.

Finally, choose what to calculate. Use `count` for the number of records, or `sum`, `avg`, `min` or `max` for a numeric column. Here is a whole widget, which adds up the revenue of each week:

```rs title="src/admin/widgets/revenue_per_week.rs" preview="An area chart of revenue per week over 16 weeks, with a smooth line and dollar amounts on the axis."
use halogen::schema::NumberFormat;
use halogen::widgets::{ChartWidget, Context, Curve, Interval, Trend, Widget};

use crate::models::{Order, OrderStatus, User};

/// The revenue of each of the last 16 weeks.
#[derive(Widget)]
pub struct RevenuePerWeek;

impl Widget for RevenuePerWeek {
    type User = User;
    type Filters = ();
    type Content = ChartWidget;

    const HEADING: Option<&'static str> = Some("Revenue per week");
    const DESCRIPTION: Option<&'static str> =
        Some("The last 16 weeks, cancelled orders excluded.");

    async fn content(context: &Context<'_, Self>) -> laravel::Result<ChartWidget> {
        let paid = context
            .scope::<Order>(Order::query())
            .filter(Order::status.ne(OrderStatus::Cancelled));
        let weeks = Trend::of(paid, Order::placed_at)
            .per(Interval::Week)
            .last(16)
            .sum(Order::total)
            .await?;
        Ok(ChartWidget::area()
            .trend("Revenue", &weeks)
            .curve(Curve::Smooth)
            .y_axis(NumberFormat {
                currency: Some("USD".into()),
                decimal_places: Some(0),
                ..NumberFormat::default()
            }))
    }
}
```

The `trend` method takes a name and the result, and sets both the labels and the values of the chart. A step without records shows 0.

The current step isn't over yet, so the chart draws a lighter bar, or a dashed line to an open dot. The table and the tooltip add "(so far)" to its label.

You may also use the result without a chart. Each item has its value in `aggregate`, and its `label()` method returns the date, such as `2026-12-03`. For an hour or a minute, it returns the time in UTC, such as `2026-12-03T10:00:00Z`.

A day, a week, a month and a year start at midnight in the [user's time zone](../panels/languages.md#time-zones), as the ranges of a stat do. A chart per month and a stat beside it therefore count the same records for this month. Two users in different zones may see different figures for the same day.

When the clocks change, a day has 23 or 25 hours, and each record still counts once. A column that holds a date without a time isn't converted.

### Choosing the dates

To show a fixed period, use the `between` method in place of `last`. Both days are included, and you may pass them in either order:

```rs
// The weeks of the winter sale, each from Sunday to Saturday.
let orders = context.scope::<Order>(Order::query());
let weeks = Trend::of(orders, Order::placed_at)
    .per(Interval::Week)
    .first_day_of_week(Weekday::Sunday)
    .between(civil::date(2026, 11, 29), civil::date(2026, 12, 26))
    .count()
    .await?;
Ok(ChartWidget::bar().trend("Orders", &weeks))
```

If the first day falls inside a step, the chart starts at the beginning of that step. A week starts on Monday, unless you choose another day using `first_day_of_week`.

### Drawing several trends

You may add more than one trend to a chart. Give them the same steps and the same period, because each one replaces the labels of the last:

```rs preview="A stacked bar chart of new customers per week, in Germany and in France."
let mut chart = ChartWidget::bar().stacked();
for country in ["Germany", "France"] {
    let customers = context
        .scope::<Customer>(Customer::query())
        .filter(Customer::country.eq(country));
    let weeks = Trend::of(customers, Customer::created_at)
        .per(Interval::Week)
        .last(8)
        .count()
        .await?;
    chart = chart.trend(country, &weeks);
}
Ok(chart)
```

## Comparing groups

A partition counts your records by the value of a column. In this example, the chart shows how many orders are in each status:

```rs title="src/admin/widgets/orders_by_status.rs" preview="A doughnut of orders by status with a legend, with Delivered the largest slice."
use halogen::widgets::{ChartWidget, Context, Partition, Widget};
use laravel::time::ToSpan;

use crate::models::{Order, User};

/// How the orders of the last 30 days stand, one slice per status.
#[derive(Widget)]
pub struct OrdersByStatus;

impl Widget for OrdersByStatus {
    type User = User;
    type Filters = ();
    type Content = ChartWidget;

    const HEADING: Option<&'static str> = Some("Orders by status");
    const DESCRIPTION: Option<&'static str> = Some("Placed in the last 30 days.");

    async fn content(context: &Context<'_, Self>) -> laravel::Result<ChartWidget> {
        let since = laravel::now() - 30.days();
        let orders = context
            .scope::<Order>(Order::query())
            .filter(Order::placed_at.ge(&since));
        let statuses = Partition::of(orders, Order::status).count().await?;
        Ok(ChartWidget::doughnut().partition("Orders", &statuses))
    }
}
```

Pass the query and the column to `Partition::of`. If the column is an [enum](../resources/enums.md), each variant is a group, with its label.

Like a trend, a partition ends with `count`, `sum`, `avg`, `min` or `max`. The `partition` method takes a name and the result, and it replaces the labels of the chart.

The groups follow the order of your options, and a value that no record has shows 0. Records with another value, or with none, are counted together under **Other**, which only appears when it isn't 0. A chart shows up to 49 groups besides **Other**, and further options go there too.

Any enum with options works, such as the shipping method of the orders:

```rs
let orders = context.scope::<Order>(Order::query());
let methods = Partition::of(orders, Order::shipping_method)
    .count()
    .await?;
Ok(ChartWidget::pie().partition("Orders", &methods))
```

A boolean column has two groups, "Yes" and "No", so you don't need to name them:

```rs
let orders = context.scope::<Order>(Order::query());
let wrapped = Partition::of(orders, Order::gift_wrap).count().await?;
Ok(ChartWidget::pie().partition("Gift wrap", &wrapped))
```

### Grouping by a related record

You may also group by a relationship, such as the product of each order line. Pass the foreign key to `Partition::of`, and the column to show to `labels`. In this example, the bars carry the names of the products:

```rs title="src/admin/widgets/units_by_product.rs" preview="A horizontal bar chart of the units sold of 16 products, sorted by name."
use halogen::widgets::{ChartWidget, Context, Partition, Widget};

use crate::models::{OrderItem, Product, User};

/// The units of each product that the shop has sold.
#[derive(Widget)]
pub struct UnitsByProduct;

impl Widget for UnitsByProduct {
    type User = User;
    type Filters = ();
    type Content = ChartWidget;

    const HEADING: Option<&'static str> = Some("Units sold");

    async fn content(context: &Context<'_, Self>) -> laravel::Result<ChartWidget> {
        let items = context.scope::<OrderItem>(OrderItem::query());
        let products = Partition::of(items, OrderItem::product_id)
            .labels(Product::name)
            .sum(OrderItem::quantity)
            .await?;
        Ok(ChartWidget::bar()
            .horizontal()
            .partition("Units", &products))
    }
}
```

The column to show must hold text. Records without a related record are left out.

These groups are sorted by name, and there is no limit to their number, so narrow the query if there are many.

## Opening the records behind a value

A figure often raises the next question: which records are these? You may answer it with a link to the list of the records. The user opens it with a click on the bar or the slice. On a touch screen, the first tap shows the value and the second one opens the list. Every kind of chart also has the links in **Show the data**, where the keyboard reaches them. For a line or a point, that is the only place.

For a trend, use the `url_with` method. It gives you the days of each step, ready for a [date filter](../tables/filters.md) of the list:

```rs
let orders = context.scope::<Order>(Order::query());
let days = Trend::of(orders, Order::placed_at)
    .last(14)
    .url_with(|days| {
        ListUrl::<OrderResource>::new().filter(Order::placed_at, days)
    })
    .count()
    .await?;
Ok(ChartWidget::bar().trend("Orders", &days))
```

You build the link with the same `ListUrl` as [the link of a stat](stats.md#linking-to-the-records), and you don't need to turn it into text. The days read as `2026-12-01..2026-12-07`, with both days included. For an hour or a minute, they are times in the user's time zone, such as `2026-12-01T09:00..2026-12-01T09:59`, so the filter must keep the time too.

A partition has the same method. It gives you the value of each group, which is what a select filter on the column takes:

```rs
let products = context.scope::<Product>(Product::query());
let statuses = Partition::of(products, Product::status)
    .url_with(|status| {
        ListUrl::<ProductResource>::new().filter(Product::status, status)
    })
    .count()
    .await?;
Ok(ChartWidget::pie().partition("Products", &statuses))
```

If you group by a relationship, you receive the key of the related record. For a boolean column, you receive `true` or `false`. **Other** holds several values, so it has no link.

If you write the numbers yourself, pass a link for each value to the `urls` method of the dataset, in the order of the values. Leave out a value that has no list with `None`:

```rs
ChartWidget::bar().labels(["Pending", "Lost"]).dataset(
    Dataset::new("Orders", [12.0, 3.0])
        .urls([Some(ListUrl::<OrderResource>::new().tab("pending")), None]),
)
```

The user only sees a link to a list that they may open. For everyone else, the value is plain text. If the chart counts fewer records than the list shows, add the same limits as filters, or leave out the link.

## Filtering one chart

You may let the user choose what a single chart shows, such as the period:

```rs title="src/admin/widgets/revenue.rs" preview="A line chart of revenue with a select set to Last 13 weeks above it."
use halogen::widgets::{ChartWidget, Context, Interval, Trend, Widget};
use serde::{Deserialize, Serialize};

use crate::models::{Order, User};

/// The revenue of each week of the last quarter, or each month of the last year.
#[derive(Widget)]
pub struct Revenue;

/// How far back the revenue goes.
#[derive(
    Clone,
    Copy,
    Default,
    Serialize,
    Deserialize,
    halogen::HasLabel,
    halogen::HasOptions,
)]
#[serde(rename_all = "snake_case")]
pub enum Period {
    #[default]
    #[label("Last 13 weeks")]
    Quarter,
    #[label("Last 12 months")]
    Year,
}

impl Widget for Revenue {
    type User = User;
    type Filters = ();
    type Content = ChartWidget;

    const HEADING: Option<&'static str> = Some("Revenue");

    async fn content(context: &Context<'_, Self>) -> laravel::Result<ChartWidget> {
        let period = context.chart_filter::<Period>();
        let orders = context.scope::<Order>(Order::query());
        let revenue = Trend::of(orders, Order::placed_at);
        let buckets = match period {
            Period::Quarter => revenue.per(Interval::Week).last(13),
            Period::Year => revenue.per(Interval::Month).last(12),
        }
        .sum(Order::total)
        .await?;
        Ok(ChartWidget::line()
            .trend("Revenue", &buckets)
            .filter(&period))
    }
}
```

The choices are an enum. Read the current one using `context.chart_filter`, then pass it to the `filter` method. If the user hasn't chosen yet, or the address holds an unknown choice, you receive the default variant.

Only this chart reloads when the choice changes. The choice goes into the address, such as `revenue[filter]=year`, so your team may share it. To filter several widgets at once, use the [filters of the dashboard](dashboards.md#sharing-filters-between-widgets).

## Customizing the chart

### Formatting the values

You may format the values on the axis using the `y_axis` method. The same format applies when the user points at a value, and in the table:

```rs preview="A bar chart of revenue whose axis reads in short dollar amounts, such as $10K."
use halogen::schema::NumberFormat;
use halogen::widgets::{ChartWidget, Dataset};

pub fn chart() -> ChartWidget {
    ChartWidget::bar()
        .labels(["Oct", "Nov", "Dec"])
        .dataset(Dataset::new("Revenue", [12500.0, 9800.0, 14300.0]))
        .y_axis(NumberFormat {
            currency: Some("USD".into()),
            compact: true,
            ..NumberFormat::default()
        })
}
```

The format has these settings, and you may leave any of them out:

- `currency` shows amounts in a currency, such as `USD`.
- `decimal_places` sets the number of decimals.
- `divide_by` divides each value first, for example by 1000 to count in thousands.
- `minor_units` reads amounts that you store in cents, or in the smallest unit of their currency. It replaces the divisor.
- `compact` shortens large numbers, such as "10K".
- `locale` writes the numbers by the rules of one place, such as `de-DE`.

### Choosing the language

A chart writes dates and numbers in the language of the user. To keep one language for everyone, pass a language tag to the `locale` method:

```rs preview="A bar chart of Umsatz whose axis and values use German number formatting."
ChartWidget::bar()
    .labels(["Oct", "Nov", "Dec"])
    .dataset(Dataset::new("Umsatz", [12500.0, 9800.0, 14300.0]))
    .locale("de-DE")
```

If the format of the values has a locale of its own, the numbers follow that one.

### Changing the line

By default, straight lines join the points of a line or an area. You may draw a smooth curve using the `curve` method:

```rs preview="A smooth line of visitors from Monday to Friday."
ChartWidget::line()
    .labels(["Mon", "Tue", "Wed", "Thu", "Fri"])
    .dataset(Dataset::new(
        "Visitors",
        [320.0, 410.0, 380.0, 520.0, 470.0],
    ))
    .curve(Curve::Smooth)
```

If a value stays the same until it changes, such as a price, use `Curve::Step`.

### Limiting the height

If a chart takes too much of the page, set the most pixels it may use with the `max_height` method:

```rs preview="A low line chart of orders from October to December."
ChartWidget::line()
    .labels(["Oct", "Nov", "Dec"])
    .dataset(Dataset::new("Orders", [210.0, 244.0, 301.0]))
    .max_height(140)
```

This only makes a chart smaller. A chart is 256 pixels high, and 160 above a [list](dashboards.md#resource-widgets). A higher limit has no effect, except on horizontal bars, which take more room when they have many labels.

### Letting the user hide the chart

The `collapsible` method adds a button that hides the chart and its table:

```rs preview="A bar chart headed Orders with a button in its header that hides it."
ChartWidget::bar()
    .labels(["Mon", "Tue", "Wed"])
    .dataset(Dataset::new("Orders", [12.0, 9.0, 15.0]))
    .collapsible()
```

### Changing the empty message

A chart without values says "No data to show". You may say more using the `empty_state` method:

```rs preview="An empty chart card with a box icon, the heading Nothing sold yet and the line Units show here once an order holds the product."
ChartWidget::bar().empty_state(
    EmptyState::new("Nothing sold yet")
        .description("Units show here once an order holds the product.")
        .icon(Icon::Package),
)
```

It has the same parts as the [empty state of stats](stats.md#empty-state), so you may add a button too. A chart whose values are all 0 still counts as a chart with data.

## Available methods

### Chart

These methods choose the kind of chart and how it looks.

| Option | Method | Does |
|---|---|---|
| Kind | `ChartWidget::new` | Takes the kind of chart from a value. |
| Lines and bars | `line`, `area`, `bar` | Draw one value for each label. |
| Slices | `pie`, `doughnut`, `polar_area` | Draw the shares of one dataset. |
| Radar | `radar` | Draws one axis for each label. |
| Points | `scatter`, `bubble` | Place points by their own numbers. |
| Labels | `labels` | Name the values of the datasets. |
| Data | `dataset` | Adds a dataset. |
| Trend | `trend` | Adds a dataset over time, with its labels. |
| Partition | `partition` | Adds a dataset by group, with its labels. |
| Stacked | `stacked` | Puts the datasets on top of each other. |
| Horizontal | `horizontal` | Turns the bars on their side. |
| Filter | `filter` | Adds a choice above the chart. |
| Values | `y_axis` | Formats the values. |
| Locale | `locale` | Writes dates and numbers in one language. |
| Line | `curve` | Draws straight, smooth or stepped lines. |
| Height | `max_height` | Limits the height, in pixels. |
| Hiding | `collapsible` | Lets the user hide the chart. |
| Empty state | `empty_state` | Replaces the message of a chart without values. |

### Data

These methods give the chart its values.

| Option | Method | Does |
|---|---|---|
| Dataset | `Dataset::new` | Holds a name and one value for each label. |
| Points | `Dataset::points`, `Dataset::bubbles` | Hold two or three numbers for each point. |
| Color | `color` | Sets the color of a dataset. |
| Links | `urls`, `url_with` | Link the values of a dataset, a trend or a partition to their records. |
| Trend's query | `Trend::of` | Groups records by a date column. |
| Step | `per` | Sets the length of each step. |
| Period | `last`, `between` | Show the last steps or a fixed period. |
| Week | `first_day_of_week` | Sets the day a week starts on. |
| Partition's query | `Partition::of` | Groups records by a column or a relationship. |
| Group names | `labels` | Name the groups. |
| Result | `count`, `sum`, `avg`, `min`, `max` | Calculates a value for each step or group. |
| Step's label | `TrendValue::label` | Returns the date or time that a step starts. |
