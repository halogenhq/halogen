# Stats

Show single figures side by side, with a comparison, a small line, a goal or a link to the records.

## Introduction

A stats overview shows a few figures side by side, each on a card of its own. You may pass the cards to `StatsOverviewWidget::new`:

```rs preview="Two stat cards, Warehouses showing 2 and Carrier showing Parcelway."
use halogen::widgets::{Stat, StatsOverviewWidget};
pub fn overview() -> StatsOverviewWidget {
    StatsOverviewWidget::new([
        Stat::new("Warehouses", 2),
        Stat::new("Carrier", "Parcelway"),
    ])
}
```

Each stat has a label and a value. They appear in the order you pass them.

You return an overview from the `content` method of a [widget](index.md). Here is a whole widget, which compares the last 30 days with the 30 days before:

```rs title="src/admin/widgets/shop_overview.rs"
use halogen::widgets::{Context, Interval, Stat, StatsOverviewWidget, Trend, Widget};
use halogen::{Color, Icon};

use crate::models::{Order, OrderStatus, User};

/// The last 30 days' revenue and orders, against the 30 days before.
#[derive(Widget)]
pub struct ShopOverview;

impl Widget for ShopOverview {
    type User = User;
    type Filters = ();
    type Content = StatsOverviewWidget;

    async fn content(
        context: &Context<'_, Self>,
    ) -> laravel::Result<StatsOverviewWidget> {
        let paid = || {
            context
                .scope::<Order>(Order::query())
                .filter(Order::status.ne(OrderStatus::Cancelled))
        };
        let revenue = Trend::of(paid(), Order::placed_at)
            .per(Interval::Day)
            .last(30)
            .sum(Order::total)
            .await?;

        Ok(StatsOverviewWidget::new([
            Stat::of(paid())
                .label("Revenue")
                .compare_previous(Order::placed_at, 30)
                .sum(Order::total)
                .await?
                .money("USD")
                .icon(Icon::DollarSign)
                .chart_color(Color::Success)
                .chart(revenue.iter().map(|day| day.aggregate)),
            Stat::of(paid())
                .label("New orders")
                .compare_previous(Order::placed_at, 30)
                .count()
                .await?
                .icon(Icon::ShoppingCart),
        ]))
    }
}
```

The figure covers the last 30 days up to this minute, and the line has a point for each of the last 30 dates. The sum of the points may therefore differ a little from the figure.

## Counting records

You don't need to count the records yourself. `Stat::of` takes a query, and `count` runs it:

```rs preview="A stat card labelled Customers showing 60."
Stat::of(context.scope::<Customer>(Customer::query()))
    .count()
    .await?,
```

The label comes from the model, so a count of the `Customer` model says "Customers". You may set your own using the `label` method, which goes before the count:

```rs preview="A stat card labelled Out of stock showing 3."
Stat::of(
    context
        .scope::<Product>(Product::query())
        .filter(Product::stock.eq(0)),
)
.label("Out of stock")
.count()
.await?,
```

These examples use `context.scope`, so each user only counts the [records they may reach](index.md#reading-the-right-records).

### Totals and averages

For a numeric column, you may use `sum`, `avg`, `min` or `max`. In this example, the team sees the size of an order:

```rs preview="Two stat cards, Average order showing $222.00 and Largest order showing $882.00."
let orders = || context.scope::<Order>(Order::query());
Ok(StatsOverviewWidget::new([
    Stat::of(orders())
        .label("Average order")
        .avg(Order::total)
        .await?
        .money("USD"),
    Stat::of(orders())
        .label("Largest order")
        .max(Order::total)
        .await?
        .money("USD"),
]))
```

If you don't set a label, the stat uses the label of the column. When there are no records, a sum shows 0, and the others show a dash.

For a decimal column, the average keeps the same number of decimal places as the sum. Halogen rounds ties away from zero. For example, the average of 10.00 and 10.25 is 10.13.

## Formatting a value

### Text and numbers

If you already have the value, pass it to `Stat::new`. It may be text or a number:

```rs preview="A stat card labelled Carrier showing Parcelway."
Stat::new("Carrier", "Parcelway")
```

Numbers follow the language of the user. For example, `1250` appears as "1,250" in English.

### Money

The `money` method shows a number as an amount. Pass the code of the currency, such as `USD`:

```rs preview="A stat card labelled Shipping, this month showing $1,250.50."
Stat::new("Shipping, this month", 1250.5).money("USD")
```

If a figure should always follow the rules of one place, set it using the `locale` method:

```rs preview="A stat card labelled Shipping, Germany showing 1.250,50 €."
Stat::new("Shipping, Germany", 1250.5)
    .money("EUR")
    .locale("de-DE")
```

Both methods also accept a number written as text, such as `"1250.50"`. A currency is a code of three letters, and a locale is a language tag such as `de-DE`. If you pass something else, the widget fails when it loads.

If your column stores amounts in cents, or in the smallest unit of another currency, add `minor_units`. A sum of `1999` is then $19.99 in dollars and ¥1,999 in yen. The [goal](#targets) is read the same way, so write it in cents too.

### Dates

You may show a date or a time. Halogen writes it in the language and time zone of the user:

```rs preview="Two stat cards, Last stocktake showing Dec 1, 2026 and Next pickup showing a date and a time."
[
    Stat::new("Last stocktake", Formatted::date(stocktake)),
    Stat::new("Next pickup", Formatted::date_time(pickup)),
]
```

There are four ways to show a moment:

- `Formatted::date` shows the day.
- `Formatted::date_time` shows the day and the time.
- `Formatted::time` shows only the time.
- `Formatted::since` shows how long ago it was, such as "2 hours ago". If the moment is more than 30 days away, it shows the day.

For example, you may show when the last order came in:

```rs preview="A stat card labelled Last order showing when the order was placed."
Stat::new("Last order", Formatted::since(placed_at))
```

### Sizes and durations

For the size of a file or the length of a task, use `Formatted::bytes` and `Formatted::duration`. The user sees units that are easy to read:

```rs preview="Two stat cards, Product images showing 1.3 GB and Time to ship showing 1 day, 7 hr."
[
    Stat::new("Product images", Formatted::bytes(1_250_000_000)),
    Stat::new("Time to ship", Formatted::duration(31.hours())),
]
```

## Explaining a figure

### Adding an icon

You may put an icon beside the label using the `icon` method:

```rs preview="A stat card labelled Customers with a people icon, showing 60."
Stat::new("Customers", 60).icon(Icon::Users)
```

### Adding a description

You may add a line below the figure using the `description` method, such as the days it covers:

```rs preview="A stat card labelled Returns showing 4, with Last 30 days under the figure."
Stat::new("Returns", 4).description("Last 30 days")
```

The description may have an icon too. Set it using the `description_icon` method:

```rs preview="A stat card labelled Orders showing 318, with 12 more than last month in green beside a rising arrow."
Stat::new("Orders", 318)
    .description("12 more than last month")
    .description_icon(Icon::TrendingUp)
    .description_color(Color::Success)
```

If the description has a time, a size or a duration in it, write a placeholder and fill it using `description_value`. It takes the values from [the sections above](#dates), and each user sees them in their own language and time zone:

```rs preview="A stat card labelled Orders today showing 18, with the time of the last one below it."
Stat::new("Orders today", 18)
    .description("The last one at :placed")
    .description_value("placed", Formatted::time(placed_at))
```

### Choosing colors

The `color` method sets the color of the description, the line and the bar of a goal. In this example, more returns are bad news:

```rs preview="A stat card labelled Returns showing 4, with Up from 1 in red under the figure."
Stat::new("Returns", 4)
    .description("Up from 1")
    .color(Color::Danger)
```

To give only the description or only the line another color, use `description_color` and `chart_color`.

## Comparing with the days before

You may show how a figure has changed using the `compare_previous` method. It takes a date column and a number of days. In this example, the stat counts the customers of the last 30 days, and compares them with the 30 days before:

```rs preview="A stat card labelled New customers showing 9, with +12.5% vs the previous 30 days."
Stat::of(context.scope::<Customer>(Customer::query()))
    .label("New customers")
    .compare_previous(Customer::created_at, 30)
    .count()
    .await?,
```

Set the comparison before you count. Halogen adds the dates to your query, so don't limit it to a period yourself. The query runs twice, once for each period.

If the days before gave zero or no value, there is nothing to compare with, and the change doesn't appear. The shortest period is one day.

### Comparing the days you name

To cover two dates instead of a number of days, use the `compare_between` method. It takes the date column, the first day and the last day. In this example, the stat counts the customers of a sale that ran for 11 days, and compares them with the 11 days before it:

```rs title="src/admin/widgets/shop_overview.rs"
let first = civil::date(2026, 11, 20);
let last = civil::date(2026, 11, 30);

let stat = Stat::of(context.scope::<Customer>(Customer::query()))
    .label("New customers during the sale")
    .compare_between(Customer::created_at, first, last)
    .count()
    .await?;
```

Both days count in full, from midnight to midnight in the [user's time zone](../panels/languages.md#time-zones). If the last day is today or later, both figures stop at the current time of day, so a morning is compared with a morning. A [trend](charts.md#trends) between the same dates covers the same days.

The dates may come from the [filters of a dashboard](dashboards.md#period). A stat with two dates can't offer ranges, because the dates already say what it covers.

### Letting the user choose the days

You may offer several periods using the `ranges` method. The user picks one in the corner of the card:

```rs preview="A stat card labelled New customers showing 9, with a select set to Last 30 days."
Stat::of(context.scope::<Customer>(Customer::query()))
    .label("New customers")
    .compare_previous(Customer::created_at, 30)
    .ranges(
        context,
        [
            StatRange::days(7),
            StatRange::days(30),
            StatRange::days(90),
            StatRange::MonthToDate,
            StatRange::YearToDate,
        ],
    )
    .count()
    .await?,
```

A period may be one of these:

- `StatRange::days` covers a number of days.
- `StatRange::MonthToDate` covers the month so far.
- `StatRange::QuarterToDate` covers the quarter so far.
- `StatRange::YearToDate` covers the year so far.

The ranges need `compare_previous`, and its number of days must be one of them. That one is chosen at first.

The month, the quarter and the year start at midnight in the [user's time zone](../panels/languages.md#time-zones). Halogen compares each with the same part of the one before. A [trend](charts.md#trends) per month or per year starts its steps at the same moments, so its last step shows the same figure as the stat. A number of days counts back from the current time, 24 hours for each day.

The choice goes into the address, such as `shop-overview[range]=mtd`, and only this widget reloads. If several stats of an overview have ranges, they share the choice. A stat that doesn't offer the chosen range keeps its own.

## Showing a line of recent values

A small line below the figure shows where it is going. Pass at least two values to the `chart` method, oldest first:

```rs preview="A stat card labelled Orders, last 7 days showing 318 above a rising green line."
Stat::new("Orders, last 7 days", 318)
    .chart([38.0, 41.0, 36.0, 44.0, 52.0, 49.0, 58.0])
    .chart_color(Color::Success)
```

If the stat has a comparison, the line takes the color of the change, unless you set `chart_color`.

To read the values from your database, use a [trend](charts.md#trends), which gives you one value for each day:

```rs
let orders = context.scope::<Order>(Order::query());
let days = Trend::of(orders.clone(), Order::placed_at)
    .per(Interval::Day)
    .last(30)
    .count()
    .await?;
let stat = Stat::of(orders)
    .count()
    .await?
    .chart(days.iter().map(|day| day.aggregate));
```

## Showing a goal

If your team works toward a number, pass it to the `target` method. A bar then shows how far they are:

```rs preview="A stat card labelled Revenue, last 30 days showing $21,100.00 of $25,000.00 above a bar that is mostly full."
Stat::of(context.scope::<Order>(Order::query()))
    .label("Revenue, last 30 days")
    .compare_previous(Order::placed_at, 30)
    .sum(Order::total)
    .await?
    .money("USD")
    .target(25_000),
```

The bar stops when the goal is reached, but the figure keeps counting. A goal of zero or less shows no bar.

### Changing the color on the way

The `thresholds` method changes the color of the bar at each percentage you name. In this example, the bar starts red, turns orange at 50% and green at 90%:

```rs preview="A stat card labelled Packed today showing 34 of 60 above an orange bar that is just over half full."
Stat::new("Packed today", 34)
    .target(60)
    .color(Color::Danger)
    .thresholds([(50, Color::Warning), (90, Color::Success)])
```

Below the first threshold, the bar uses the color of the stat.

Sometimes the number is a limit rather than a goal, such as the space in your warehouse. The `lower_is_better` method warns at 75% and turns red at 100%:

```rs preview="A stat card labelled Shelves in use showing 88 of 100 above a nearly full orange bar."
Stat::new("Shelves in use", 88)
    .target(100)
    .lower_is_better()
```

## Linking to the records

You may turn a card into a link using the `url` method, so the user can open the records behind a figure:

```rs preview="A Pending stat card showing 12, which links to the pending orders."
use halogen::widgets::Stat;

pub fn stat() -> Stat {
    Stat::new("Pending", 12).url("/admin/orders?tab=pending")
}
```

You don't need to write the address by hand. `ListUrl` builds the URL of a resource's list with a tab or filter already selected:

```rs
Stat::new("Pending", 12)
    .url(ListUrl::<OrderResource>::new().tab("pending").url()?),
Stat::new("Archived", 3).url(
    ListUrl::<ProductResource>::new()
        .filter(Product::status, "archived")
        .url()?,
),
Stat::new("Low on stock", 4).url(
    ListUrl::<ProductResource>::new()
        .filter_named("low_stock", "true")
        .url()?,
),
```

Use `tab` for a [tab](../tables/tabs-and-saved-views.md) and `filter` for the filter of a column. If a filter has a name of its own, use `filter_named`. End with `url()`, which returns the address. It fails if no panel has the resource, so return that error from your widget.

## Showing something when there are no figures

An overview without stats shows nothing at all. You may tell your team why it is empty, and what to do next, using the `empty_state` method:

```rs preview="An empty card with a cart icon, the heading No orders yet, a line of text and a New order button."
StatsOverviewWidget::new([]).empty_state(
    EmptyState::new("No orders yet")
        .description("What the customer spends shows here.")
        .icon(Icon::ShoppingCart)
        .action("New order", "/admin/orders/create"),
)
```

You pass the heading to `EmptyState::new`. The `description`, `icon` and `action` methods add the rest.

A stat that shows 0 is still a figure, so it doesn't bring up the empty state. If you want it there, return an overview without stats, as this widget does for a customer who has no orders:

```rs title="src/admin/widgets/customer_spend.rs"
use halogen::widgets::{Context, EmptyState, Stat, StatsOverviewWidget, Widget};
use halogen::{Icon, ResourcePage};

use crate::admin::resources::OrderResource;
use crate::models::{Order, User};

/// What the customer whose page shows it has spent.
#[derive(Widget)]
pub struct CustomerSpend;

impl Widget for CustomerSpend {
    type User = User;
    type Filters = ();
    type Content = StatsOverviewWidget;

    async fn content(
        context: &Context<'_, Self>,
    ) -> laravel::Result<StatsOverviewWidget> {
        let Some(key) = context.record_key() else {
            return Ok(StatsOverviewWidget::new([]));
        };
        let customer_id: i64 = key.parse()?;
        let orders = context
            .scope::<Order>(Order::query())
            .filter(Order::customer_id.eq(customer_id));
        if orders.clone().count().await? == 0 {
            return Ok(StatsOverviewWidget::new([]).empty_state(
                EmptyState::new("No orders yet")
                    .description("What the customer spends shows here.")
                    .icon(Icon::ShoppingCart)
                    .action("New order", OrderResource::url(ResourcePage::Create)?),
            ));
        }
        Ok(StatsOverviewWidget::new([
            Stat::of(orders.clone()).label("Orders").count().await?,
            Stat::of(orders)
                .label("Spent")
                .sum(Order::total)
                .await?
                .money("USD"),
        ]))
    }
}
```

## Available methods

### Overview

These methods build the overview.

| Option | Method | Does |
|---|---|---|
| Overview | `StatsOverviewWidget::new` | Shows the stats, in order. |
| Empty state | `empty_state` | Takes the place of an overview without stats. |

| Empty state's parts | `EmptyState::new`, `description`, `icon`, `action` | Set its heading, text, icon and button. |

### Reading a figure

These methods read a figure from your records.

| Option | Method | Does |
|---|---|---|
| Query | `Stat::of` | Starts from the records of a query. |
| Label | `label` | Replaces the label of the model or column. |
| Comparison | `compare_previous` | Compares with the same number of days before. |
| Days you name | `compare_between` | Covers the days between two dates, and compares with as many days before. |
| Ranges | `ranges` | Lets the user choose the period. |
| Range choices | `StatRange::days`, `MonthToDate`, `QuarterToDate`, `YearToDate` | Name a period. |
| Count | `count` | Counts the records. |
| Aggregates | `sum`, `avg`, `min`, `max` | Calculate over a numeric column. |

### Stat

These methods change what a card shows.

| Option | Method | Does |
|---|---|---|
| Value | `Stat::new` | Shows a value you already have. |
| Money | `money` | Shows an amount in a currency. |
| Minor units | `minor_units` | Reads an amount and its goal in cents. |
| Locale | `locale` | Formats the number for one place. |
| Moments | `Formatted::date`, `date_time`, `time`, `since` | Show a date, a time or how long ago. |
| Size and duration | `Formatted::bytes`, `duration` | Show a size or a length of time. |
| Icon | `icon` | Puts an icon beside the label. |
| Description | `description`, `description_icon` | Add a line and its icon below the figure. |
| Description's values | `description_value` | Fills a placeholder with a formatted value. |
| Color | `color` | Colors the description, the line and the bar. |
| Separate colors | `description_color`, `chart_color` | Color only the description or the line. |
| Line | `chart` | Draws recent values. |
| Goal | `target` | Fills a bar toward a number. |
| Bar colors | `thresholds`, `lower_is_better` | Change the bar's color by percentage. |
| Link | `url` | Opens an address on a click. |
| List address | `ListUrl::new`, `tab`, `filter`, `filter_named`, `url` | Builds the address of a resource's list. |
