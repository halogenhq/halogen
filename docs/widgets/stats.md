---
title: Stats
description: Show single figures side by side, with a comparison, a small line, a goal or a link to the records.
---

## Introduction

A stats overview shows a few figures side by side, each on a card of its own. You may pass the cards to :rust[`StatsOverviewWidget::new`]:go[`widgets.NewStatsOverview`]:php[`StatsOverview::make`]:

::include[../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/2]{meta='preview="Two stat cards, Warehouses showing 2 and Carrier showing Parcelway."'}

::include[../../go/examples/shop/docs/widgets/stats/widgets/warehouses.go#widgets/stats/2]{meta='title="admin/widgets/warehouses.go"'}

::include[../../php/examples/shop/docs/app/Widgets/Written/Warehouses.php#widgets/stats/2]{meta='title="app/Admin/Widgets/Warehouses.php"'}

Each stat has a label and a value. They appear in the order you pass them.

You return an overview from the :rust[`content`]:go[`Content`]:php[`content`] method of a [widget](index.md).:php[ The widget extends `StatsOverviewWidget`.] Here is a whole widget, which compares the last 30 days with the 30 days before:

::include[../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/1]{meta='title="src/admin/widgets/shop_overview.rs"'}

::include[../../go/examples/shop/docs/widgets/stats/widgets/shop_overview.go#widgets/stats/1]{meta='title="admin/widgets/shop_overview.go"'}

::include[../../php/examples/shop/app/Admin/Widgets/ShopOverview.php#widgets/stats/1]{meta='title="app/Admin/Widgets/ShopOverview.php"'}

:::php
`new Columns(Order::class)` gives you the columns of a model, as `$order` does in a form or a table.
:::

The figure covers the last 30 days up to this minute, and the line has a point for each of the last 30 dates. The sum of the points may therefore differ a little from the figure.

## Counting records [#numeric-aggregates]

You don't need to count the records yourself. :rust[`Stat::of` takes a query, and `count` runs it:]:go[`widgets.NewStatAggregate` takes a query, and `Count` runs it:]:php[Pass a label and a query to `Stat::count`:]

::include[../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/5]{meta='preview="A stat card labelled Customers showing 60."'}

::include[../../go/examples/shop/docs/widgets/stats/widgets/stats.go#widgets/stats/5]{meta='title="admin/widgets/stats.go"'}

::include[../../php/examples/shop/docs/widgets/stats.php#widgets/stats/5]

:rust[The label comes from the model, so a count of the `Customer` model says "Customers". You may set your own using the `label` method, which goes before the count:]:go[The label comes from the model, so a count of the `Customer` model says "Customers". You may set your own using the `Label` method, which goes before the count:]:php[To count only some of the records, add conditions to the query:]

::include[../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/7]{meta='preview="A stat card labelled Out of stock showing 3."'}

::include[../../go/examples/shop/docs/widgets/stats/widgets/stats.go#widgets/stats/7]{meta='title="admin/widgets/stats.go"'}

::include[../../php/examples/shop/docs/widgets/stats.php#widgets/stats/7]

These examples use :rust[`context.scope`]:go[`c.Scope`]:php[`$context->scope`], so each user only counts the [records they may reach](index.md#reading-the-right-records).

### Totals and averages

For a numeric column, you may use :rust[`sum`, `avg`, `min` or `max`]:go[`Sum`, `Avg`, `Min` or `Max`]:php[`Stat::sum`, `Stat::avg`, `Stat::min` or `Stat::max`. The column goes last]. In this example, the team sees the size of an order:

::include[../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/6]{meta='preview="Two stat cards, Average order showing $222.00 and Largest order showing $882.00."'}

::include[../../go/examples/shop/docs/widgets/stats/widgets/stats.go#widgets/stats/6]{meta='title="admin/widgets/stats.go"'}

::include[../../php/examples/shop/docs/widgets/stats.php#widgets/stats/6]

:rust[If you don't set a label, the stat uses the label of the column. ]:go[If you don't set a label, the stat uses the label of the column. ]When there are no records, a sum shows 0, and the others show a dash.

For a decimal column, the average keeps the same number of decimal places as the sum. Halogen rounds ties away from zero. For example, the average of 10.00 and 10.25 is 10.13.

## Formatting a value [#values]

### Text and numbers

If you already have the value, pass it to :rust[`Stat::new`]:go[`widgets.NewStat`]:php[`Stat::make`]. It may be text or a number:

::include[../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/4]{meta='preview="A stat card labelled Carrier showing Parcelway."'}

::include[../../go/examples/shop/docs/widgets/stats/widgets/stats.go#widgets/stats/4]{meta='title="admin/widgets/stats.go"'}

::include[../../php/examples/shop/docs/widgets/stats.php#widgets/stats/4]

Numbers follow the language of the user. For example, `1250` appears as "1,250" in English.

### Money

The :rust[`money`]:go[`Money`]:php[`money`] method shows a number as an amount. Pass the code of the currency, such as `USD`:

::include[../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/9]{meta='preview="A stat card labelled Shipping, this month showing $1,250.50."'}

::include[../../go/examples/shop/docs/widgets/stats/widgets/stats.go#widgets/stats/9]{meta='title="admin/widgets/stats.go"'}

::include[../../php/examples/shop/docs/widgets/stats.php#widgets/stats/9]

If a figure should always follow the rules of one place, :rust[set it using the `locale` method:]:go[set it using the `Locale` method:]:php[pass its locale after the currency:]

::include[../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/locale]{meta='preview="A stat card labelled Shipping, Germany showing 1.250,50 €."'}

::include[../../go/examples/shop/docs/widgets/stats/widgets/stats.go#widgets/stats/locale]{meta='title="admin/widgets/stats.go"'}

::include[../../php/examples/shop/docs/widgets/stats.php#widgets/stats/locale]

:rust[Both methods]:go[Both methods]:php[The method] also :rust[accept]:go[accept]:php[accepts] a number written as text, such as `"1250.50"`. :rust[A currency is a code of three letters, and a locale is a language tag such as `de-DE`. If you pass something else, the widget fails when it loads.]:go[A currency is a code of three letters, and a locale is a language tag such as `de-DE`. If you pass something else, the widget fails when it loads.]:php[A currency is a code of three letters, and a locale is a language tag such as `de-DE`. If the currency doesn't exist, the widget fails when it loads.]

If your column stores amounts in cents, or in the smallest unit of another currency, add :rust[`minor_units`]:go[`MinorUnits`]:php[`minorUnits`]. A sum of `1999` is then $19.99 in dollars and ¥1,999 in yen. The [goal](#targets) is read the same way, so write it in cents too.

### Dates

You may show a date or a time. Halogen writes it in the language and time zone of the user:

::include[../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/dates]{meta='preview="Two stat cards, Last stocktake showing Dec 1, 2026 and Next pickup showing a date and a time."'}

::include[../../go/examples/shop/docs/widgets/stats/widgets/stats.go#widgets/stats/dates]{meta='title="admin/widgets/stats.go"'}

::include[../../php/examples/shop/docs/widgets/stats.php#widgets/stats/dates]

There are four ways to show a moment:

- :rust[`Formatted::date`]:go[`widgets.Date`]:php[`Formatted::date`] shows the day.
- :rust[`Formatted::date_time`]:go[`widgets.DateTime`]:php[`Formatted::dateTime`] shows the day and the time.
- :rust[`Formatted::time`]:go[`widgets.Time`]:php[`Formatted::time`] shows only the time.
- :rust[`Formatted::since`]:go[`widgets.Since`]:php[`Formatted::since`] shows how long ago it was, such as "2 hours ago". If the moment is more than 30 days away, it shows the day.

For example, you may show when the last order came in:

::include[../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/since]{meta='preview="A stat card labelled Last order showing when the order was placed."'}

::include[../../go/examples/shop/docs/widgets/stats/widgets/stats.go#widgets/stats/since]{meta='title="admin/widgets/stats.go"'}

::include[../../php/examples/shop/docs/widgets/stats.php#widgets/stats/since]

### Sizes and durations

For the size of a file or the length of a task, use :rust[`Formatted::bytes`]:go[`widgets.Bytes`]:php[`Formatted::bytes`] and :rust[`Formatted::duration`]:go[`widgets.Duration`]:php[`Formatted::duration`]. The user sees units that are easy to read:

::include[../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/formatted-values]{meta='preview="Two stat cards, Product images showing 1.3 GB and Time to ship showing 1 day, 7 hr."'}

::include[../../go/examples/shop/docs/widgets/stats/widgets/stats.go#widgets/stats/formatted-values]{meta='title="admin/widgets/stats.go"'}

::include[../../php/examples/shop/docs/widgets/stats.php#widgets/stats/formatted-values]

## Explaining a figure

### Adding an icon

You may put an icon beside the label using the :rust[`icon`]:go[`Icon`]:php[`icon`] method:

::include[../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/10]{meta='preview="A stat card labelled Customers with a people icon, showing 60."'}

::include[../../go/examples/shop/docs/widgets/stats/widgets/stats.go#widgets/stats/10]{meta='title="admin/widgets/stats.go"'}

::include[../../php/examples/shop/docs/widgets/stats.php#widgets/stats/10]

### Adding a description

You may add a line below the figure using the :rust[`description`]:go[`Description`]:php[`description`] method, such as the days it covers:

::include[../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/11]{meta='preview="A stat card labelled Returns showing 4, with Last 30 days under the figure."'}

::include[../../go/examples/shop/docs/widgets/stats/widgets/stats.go#widgets/stats/11]{meta='title="admin/widgets/stats.go"'}

::include[../../php/examples/shop/docs/widgets/stats.php#widgets/stats/11]

The description may have an icon too. Set it using the :rust[`description_icon`]:go[`DescriptionIcon`]:php[`descriptionIcon`] method:

::include[../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/description-icon]{meta='preview="A stat card labelled Orders showing 318, with 12 more than last month in green beside a rising arrow."'}

::include[../../go/examples/shop/docs/widgets/stats/widgets/stats.go#widgets/stats/description-icon]{meta='title="admin/widgets/stats.go"'}

::include[../../php/examples/shop/docs/widgets/stats.php#widgets/stats/description-icon]

If the description has a time, a size or a duration in it, write a placeholder and fill it using :rust[`description_value`]:go[`DescriptionValue`]:php[`descriptionValue`]. It takes the values from [the sections above](#dates), and each user sees them in their own language and time zone:

::include[../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/description-values]{meta='preview="A stat card labelled Orders today showing 18, with the time of the last one below it."'}

::include[../../go/examples/shop/docs/widgets/stats/widgets/stats.go#widgets/stats/description-values]{meta='title="admin/widgets/stats.go"'}

::include[../../php/examples/shop/docs/widgets/stats.php#widgets/stats/description-values]

### Choosing colors

The :rust[`color`]:go[`Color`]:php[`color`] method sets the color of the description, the line and the bar of a goal. In this example, more returns are bad news:

::include[../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/13]{meta='preview="A stat card labelled Returns showing 4, with Up from 1 in red under the figure."'}

::include[../../go/examples/shop/docs/widgets/stats/widgets/stats.go#widgets/stats/13]{meta='title="admin/widgets/stats.go"'}

::include[../../php/examples/shop/docs/widgets/stats.php#widgets/stats/13]

To give only the description or only the line another color, use :rust[`description_color`]:go[`DescriptionColor`]:php[`descriptionColor`] and :rust[`chart_color`]:go[`ChartColor`]:php[`chartColor`].

## Comparing with the days before [#comparing-periods]

You may show how a figure has changed using the :rust[`compare_previous`]:go[`ComparePrevious`]:php[`comparePrevious`] method. It takes a date column and a number of days. In this example, the stat counts the customers of the last 30 days, and compares them with the 30 days before:

::include[../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/8]{meta='preview="A stat card labelled New customers showing 9, with +12.5% vs the previous 30 days."'}

::include[../../go/examples/shop/docs/widgets/stats/widgets/stats.go#widgets/stats/8]{meta='title="admin/widgets/stats.go"'}

::include[../../php/examples/shop/docs/widgets/stats.php#widgets/stats/8]

:rust[Set the comparison before you count. ]:go[Set the comparison before you count. ]Halogen adds the dates to your query, so don't limit it to a period yourself. The query runs twice, once for each period.

If the days before gave zero or no value, there is nothing to compare with, and the change doesn't appear. The shortest period is one day.:go[ A negative number makes the widget fail when it loads.]

### Comparing the days you name [#given-days]

To cover two dates instead of a number of days, use the :rust[`compare_between`]:go[`CompareBetween`]:php[`compareBetween`] method. It takes the date column, the first day and the last day. In this example, the stat counts the customers of a sale that ran for 11 days, and compares them with the 11 days before it:

::include[../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/given-days]{meta='title="src/admin/widgets/shop_overview.rs"'}

::include[../../go/examples/shop/docs/widgets/stats/widgets/stats.go#widgets/stats/given-days]{meta='title="admin/widgets/stats.go"'}

::include[../../php/examples/shop/docs/widgets/stats.php#widgets/stats/given-days]{meta='title="app/Admin/Widgets/ShopOverview.php"'}

Both days count in full, from midnight to midnight in the [user's time zone](../panels/languages.md#time-zones). If the last day is today or later, both figures stop at the current time of day, so a morning is compared with a morning. A [trend](charts.md#trends) between the same dates covers the same days.

The dates may come from the [filters of a dashboard](dashboards.md#period). A stat with two dates can't offer ranges, because the dates already say what it covers.

### Letting the user choose the days [#ranges]

You may offer several periods using the :rust[`ranges`]:go[`Ranges`]:php[`ranges`] method. The user picks one in the corner of the card:

::include[../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/ranges]{meta='preview="A stat card labelled New customers showing 9, with a select set to Last 30 days."'}

::include[../../go/examples/shop/docs/widgets/stats/widgets/stats.go#widgets/stats/ranges]{meta='title="admin/widgets/stats.go"'}

::include[../../php/examples/shop/docs/widgets/stats.php#widgets/stats/ranges]

A period may be one of these:

- :rust[`StatRange::days`]:go[`schema.StatRangeDays`]:php[`StatRange::days`] covers a number of days.
- :rust[`StatRange::MonthToDate`]:go[`schema.StatRangeMonthToDate`]:php[`StatRange::monthToDate`] covers the month so far.
- :rust[`StatRange::QuarterToDate`]:go[`schema.StatRangeQuarterToDate`]:php[`StatRange::quarterToDate`] covers the quarter so far.
- :rust[`StatRange::YearToDate`]:go[`schema.StatRangeYearToDate`]:php[`StatRange::yearToDate`] covers the year so far.

The ranges need :rust[`compare_previous`]:go[`ComparePrevious`]:php[`comparePrevious`], and its number of days must be one of them. That one is chosen at first.

The month, the quarter and the year start at midnight in the [user's time zone](../panels/languages.md#time-zones). Halogen compares each with the same part of the one before. A [trend](charts.md#trends) per month or per year starts its steps at the same moments, so its last step shows the same figure as the stat. A number of days counts back from the current time, 24 hours for each day.

The choice goes into the address, such as `shop-overview[range]=mtd`, and only this widget reloads. If several stats of an overview have ranges, they share the choice. A stat that doesn't offer the chosen range keeps its own.

## Showing a line of recent values [#sparklines]

A small line below the figure shows where it is going. Pass at least two values to the :rust[`chart`]:go[`Chart`]:php[`chart`] method, oldest first:

::include[../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/sparkline]{meta='preview="A stat card labelled Orders, last 7 days showing 318 above a rising green line."'}

::include[../../go/examples/shop/docs/widgets/stats/widgets/stats.go#widgets/stats/sparkline]{meta='title="admin/widgets/stats.go"'}

::include[../../php/examples/shop/docs/widgets/stats.php#widgets/stats/sparkline]

If the stat has a comparison, the line takes the color of the change, unless you set :rust[`chart_color`]:go[`ChartColor`]:php[`chartColor`].

To read the values from your database, use a [trend](charts.md#trends), which gives you one value for each day:

::include[../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/12]

::include[../../go/examples/shop/docs/widgets/stats/widgets/stats.go#widgets/stats/12]{meta='title="admin/widgets/stats.go"'}

::include[../../php/examples/shop/docs/widgets/stats.php#widgets/stats/12]

## Showing a goal [#targets]

If your team works toward a number, pass it to the :rust[`target`]:go[`Target`]:php[`target`] method. A bar then shows how far they are:

::include[../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/targets]{meta='preview="A stat card labelled Revenue, last 30 days showing $21,100.00 of $25,000.00 above a bar that is mostly full."'}

::include[../../go/examples/shop/docs/widgets/stats/widgets/stats.go#widgets/stats/targets]{meta='title="admin/widgets/stats.go"'}

::include[../../php/examples/shop/docs/widgets/stats.php#widgets/stats/targets]

The bar stops when the goal is reached, but the figure keeps counting. A goal of zero or less shows no bar.

### Changing the color on the way

The :rust[`thresholds`]:go[`Thresholds`]:php[`thresholds`] method changes the color of the bar at each percentage you name. In this example, the bar starts red, turns orange at 50% and green at 90%:

::include[../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/thresholds]{meta='preview="A stat card labelled Packed today showing 34 of 60 above an orange bar that is just over half full."'}

::include[../../go/examples/shop/docs/widgets/stats/widgets/stats.go#widgets/stats/thresholds]{meta='title="admin/widgets/stats.go"'}

::include[../../php/examples/shop/docs/widgets/stats.php#widgets/stats/thresholds]

Below the first threshold, the bar uses the color of the stat.

Sometimes the number is a limit rather than a goal, such as the space in your warehouse. The :rust[`lower_is_better`]:go[`LowerIsBetter`]:php[`lowerIsBetter`] method warns at 75% and turns red at 100%:

::include[../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/target-colors]{meta='preview="A stat card labelled Shelves in use showing 88 of 100 above a nearly full orange bar."'}

::include[../../go/examples/shop/docs/widgets/stats/widgets/stats.go#widgets/stats/target-colors]{meta='title="admin/widgets/stats.go"'}

::include[../../php/examples/shop/docs/widgets/stats.php#widgets/stats/target-colors]

## Linking to the records

You may turn a card into a link using the :rust[`url`]:go[`URL`]:php[`url`] method, so the user can open the records behind a figure:

::include[../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/14]{meta='preview="A Pending stat card showing 12, which links to the pending orders."'}

::include[../../go/examples/shop/docs/widgets/stats/widgets/pending.go#widgets/stats/14]{meta='title="admin/widgets/stats.go"'}

::include[../../php/examples/shop/docs/widgets/stats.php#widgets/stats/14]

You don't need to write the address by hand. :rust[`ListUrl`]:go[`widgets.NewListURL`]:php[`ListUrl`] builds the [address of a list](../resources/labels-and-urls.md#filtered-list) with a tab or filter already selected:

::include[../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/15]

::include[../../go/examples/shop/docs/widgets/stats/admin/list_links.go#widgets/stats/15]{meta='title="admin/list_links.go"'}

::include[../../php/examples/shop/docs/widgets/stats.php#widgets/stats/15]

Use :rust[`tab`]:go[`Tab`]:php[`tab`] for a [tab](../tables/tabs-and-saved-views.md) and :rust[`filter`]:go[`Filter`]:php[`filter`] for the filter of a column. :rust[If a filter has a name of its own, use `filter_named`. End with `url()`, which returns the address. It fails if no panel has the resource, so return that error from your widget.]:go[If a filter has a name of its own, use `FilterNamed`. End with `URL(ctx)`, which returns the address. It fails if the panel doesn't have the resource, or a filter's column can't be found, so return that error from your widget.]:php[If a filter has a name of its own, pass the name as text instead of the column. If the panel doesn't have the resource, the widget fails when it loads.]

## Showing something when there are no figures [#empty-state]

An overview without stats shows nothing at all. You may tell your team why it is empty, and what to do next, using the :rust[`empty_state`]:go[`EmptyState`]:php[`emptyState`] method:

::include[../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/empty-state]{meta='preview="An empty card with a cart icon, the heading No orders yet, a line of text and a New order button."'}

::include[../../go/examples/shop/docs/widgets/stats/widgets/stats.go#widgets/stats/empty-state]{meta='title="admin/widgets/stats.go"'}

::include[../../php/examples/shop/docs/widgets/stats.php#widgets/stats/empty-state]

You pass the heading to :rust[`EmptyState::new`]:go[`widgets.NewEmptyState`]:php[`EmptyState::make`]. The :rust[`description`, `icon` and `action`]:go[`Description`, `Icon` and `Action`]:php[`description`, `icon` and `action`] methods add the rest.

A stat that shows 0 is still a figure, so it doesn't bring up the empty state. If you want it there, return an overview without stats, as this widget does for a customer who has no orders:

::include[../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/3]{meta='title="src/admin/widgets/customer_spend.rs"'}

::include[../../go/examples/shop/docs/widgets/stats/admin/customer_spend.go#widgets/stats/3]{meta='title="admin/customer_spend.go"'}

::include[../../php/examples/shop/docs/app/Widgets/CustomerSpend.php#widgets/stats/3]{meta='title="app/Admin/Widgets/CustomerSpend.php"'}

## Available methods

:::go
In a test, `Schema(ctx)` returns the overview as the browser receives it.
:::

### Overview

These methods build the overview.

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Overview | `StatsOverviewWidget::new` | `NewStatsOverview` | `StatsOverview::make` | Shows the stats, in order. |
| Empty state | `empty_state` | `EmptyState` | `emptyState` | Takes the place of an overview without stats. |
| Schema | | `Schema` | | Returns the overview as the browser receives it, for a test. |
| Empty state's parts | `EmptyState::new`, `description`, `icon`, `action` | `NewEmptyState`, `Description`, `Icon`, `Action` | `EmptyState::make`, `description`, `icon`, `action` | Set its heading, text, icon and button. |

### Reading a figure

These methods read a figure from your records.

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Query | `Stat::of` | `NewStatAggregate` | Second argument of `Stat::count` | Starts from the records of a query. |
| Label | `label` | `Label` | First argument of `Stat::count` | Replaces the label of the model or column. |
| Comparison | `compare_previous` | `ComparePrevious` | `comparePrevious` | Compares with the same number of days before. |
| Days you name | `compare_between` | `CompareBetween` | `compareBetween` | Covers the days between two dates, and compares with as many days before. |
| Ranges | `ranges` | `Ranges` | `ranges` | Lets the user choose the period. |
| Range choices | `StatRange::days`, `MonthToDate`, `QuarterToDate`, `YearToDate` | `schema.StatRangeDays`, `StatRangeMonthToDate`, `StatRangeQuarterToDate`, `StatRangeYearToDate` | `StatRange::days`, `monthToDate`, `quarterToDate`, `yearToDate` | Name a period. |
| Count | `count` | `Count` | `Stat::count` | Counts the records. |
| Aggregates | `sum`, `avg`, `min`, `max` | `Sum`, `Avg`, `Min`, `Max` | `Stat::sum`, `avg`, `min`, `max` | Calculate over a numeric column. |

### Stat

These methods change what a card shows.

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Value | `Stat::new` | `NewStat` | `Stat::make` | Shows a value you already have. |
| Money | `money` | `Money` | `money` | Shows an amount in a currency. |
| Minor units | `minor_units` | `MinorUnits` | `minorUnits` | Reads an amount and its goal in cents. |
| Locale | `locale` | `Locale` | `money`, `numeric` | Formats the number for one place. |
| Moments | `Formatted::date`, `date_time`, `time`, `since` | `Date`, `DateTime`, `Time`, `Since` | `Formatted::date`, `dateTime`, `time`, `since` | Show a date, a time or how long ago. |
| Size and duration | `Formatted::bytes`, `duration` | `Bytes`, `Duration` | `Formatted::bytes`, `duration` | Show a size or a length of time. |
| Icon | `icon` | `Icon` | `icon` | Puts an icon beside the label. |
| Description | `description`, `description_icon` | `Description`, `DescriptionIcon` | `description`, `descriptionIcon` | Add a line and its icon below the figure. |
| Description's values | `description_value` | `DescriptionValue` | `descriptionValue` | Fills a placeholder with a formatted value. |
| Color | `color` | `Color` | `color` | Colors the description, the line and the bar. |
| Separate colors | `description_color`, `chart_color` | `DescriptionColor`, `ChartColor` | `descriptionColor`, `chartColor` | Color only the description or the line. |
| Line | `chart` | `Chart` | `chart` | Draws recent values. |
| Goal | `target` | `Target` | `target` | Fills a bar toward a number. |
| Bar colors | `thresholds`, `lower_is_better` | `Thresholds`, `LowerIsBetter` | `thresholds`, `lowerIsBetter` | Change the bar's color by percentage. |
| Link | `url` | `URL` | `url` | Opens an address on a click. |
| List address | `ListUrl::new`, `tab`, `filter`, `filter_named`, `url` | `NewListURL`, `Tab`, `Filter`, `FilterNamed`, `URL` | `ListUrl::to`, `tab`, `filter` | Builds the address of a resource's list. |
