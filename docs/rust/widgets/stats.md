---
title: Stats widgets
description: Display scoped counts, aggregates, moments, sizes and lengths of time with comparisons over a range the user picks, targets, sparklines and links.
type: reference
related:
  - widgets/write-a-widget
  - widgets/charts
  - testing/pages-and-widgets
prerequisites:
  - widgets
filament: StatsOverviewWidget
---

`StatsOverviewWidget` shows labelled figures side by side, such as the order count and the revenue, each in a card with an optional comparison, range picker, target, description and sparkline.

## Usage

This `ShopOverview` widget shows two stats over the orders that aren't cancelled. Each compares the last 30 days with the 30 before them. Revenue adds up the totals in dollars and draws the daily revenue under the figure.

::include[../../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/1]{meta='title="src/admin/widgets/shop_overview.rs"'}

A computed stat reads in one shape. `Stat::of` takes the query, `label`, `compare_previous` and `ranges` shape the stat, and the aggregate ends the chain: `count`, `sum`, `avg`, `min` or `max`. Awaiting it runs the query and returns a `Stat`, whose setters format it, color it and link it.

The browser writes a number, a moment, a size and a length of time in the reader's locale, and a moment in their time zone. A text shows as it is, and a missing value shows a dash.

**Binds to:** a model's query, for a count or an aggregate, or the value that you give `Stat::new`.

**Compiles only on:** a numeric column for `sum`, `avg`, `min` and `max`: an integer, `f32`, `f64` or `Decimal`, or an `Option` of one. `compare_previous` takes a `Timestamp`, `civil::Date` or `civil::DateTime` column, or an `Option` of one.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Cards](#cards) | `StatsOverviewWidget::new` | `Stat`s | Sets the stats and their order. |
| [Empty content](#empty-content) | `empty_state` | `EmptyState` | Replaces an overview without stats. |
| [Supplied values](#supplied-values) | `Stat::new` | A label, and a number, a text or a `Formatted` value | Shows a value that your code has. |
| [Moments, sizes and lengths of time](#formatted-values) | `Formatted::since`, `date`, `date_time`, `time`, `bytes`, `duration` | A timestamp, a count of bytes or a length of time | Writes it in the reader's locale and time zone. |
| [Counts](#counts) | `count` | Nothing | Counts the query's records. |
| [Numeric aggregates](#numeric-aggregates) | `sum`, `avg`, `min`, `max` | A numeric column | Computes a value over the column. |
| [Record scope](#record-scope) | `Stat::of`, `Context::scope` | A query | Chooses the records, those that the user may list. |
| [Labels](#labels) | `label` | `impl Into<Label>` | Replaces the aggregate's label. |
| [Period comparisons](#period-comparisons) | `compare_previous` | A date column and a number of days | Compares two adjacent periods. |
| [Ranges](#ranges) | `ranges` | The widget's `Context` and `StatRange`s | Lets the user pick the period that the stat compares. |
| [Money](#money) | `money` | An ISO 4217 code | Writes the value as an amount. |
| [Locale](#locale) | `locale` | A BCP 47 tag | Writes the number in another locale. |
| [Targets](#targets) | `target` | A number, or the text of an exact one | Fills a bar toward a goal or a limit. |
| [Icons](#icons) | `icon` | `Icon` | Adds an icon beside the label. |
| [Descriptions](#descriptions) | `description`, `description_icon` | `impl Into<Label>`, `Icon` | Adds text and its icon under the value. |
| [Values in a description](#description-values) | `description_value` | A name and a `Formatted` value | Writes a moment, a size or a length of time in the description. |
| [Sparklines](#sparklines) | `chart` | `f64`s | Draws a line under the value. |
| [Colors](#colors) | `color`, `description_color`, `chart_color` | `Color` | Colors the description and the sparkline. |
| [Target colors](#target-colors) | `thresholds`, `lower_is_better` | `(u16, Color)` pairs, nothing | Colors the target's bar by the share that it reaches. |
| [Links](#links) | `url`, `ListUrl` | A URL | Makes the card lead to a page. |

You set the widget's place, span, loading and audience as you [register it](write-a-widget.md#place-and-load-a-widget).

## Overview content

### Cards

`StatsOverviewWidget::new` takes the stats in the order that the user reads them, here a warehouse count and then the carrier's name. An overview spans the full grid unless its registration sets another span.

::include[../../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/2]{meta='preview="Two stat cards, Warehouses showing 2 and Carrier showing Parcelway."'}

### Empty content

`empty_state` takes an `EmptyState`, which shows in place of an overview without stats. `EmptyState::new` takes the heading, and `description`, `icon` and `action` add the rest. Each text is words or a catalog's key, in the request's locale.

On a customer's record page, `CustomerSpend` reads the record's key and narrows the order query to that customer. `context.record_key()` gives `None` on a dashboard, where the widget returns no stats. A customer without orders gets a link to the order Create page.

::include[../../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/3]{meta='title="src/admin/widgets/customer_spend.rs"'}

An overview without stats and without an `EmptyState` draws nothing. A stat whose value is zero is content.

## Values

### Supplied values

`Stat::new` takes a label and a value that your code computed elsewhere: a number, a text, or a [`Formatted`](#formatted-values) value. A `None` shows a dash.

::include[../../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/4]{meta='preview="A stat card labelled Carrier that shows Parcelway."'}

### Moments, sizes and lengths of time [#formatted-values]

A `Formatted` value carries how to write it. The reader's browser writes it in their locale, and a moment in their time zone, so no server words it.

| Constructor | Takes | Shows |
|---|---|---|
| `Formatted::since` | `impl Into<Timestamp>` | How long ago, or how far ahead, as in "3 hours ago" |
| `Formatted::date`, `date_time`, `time` | `impl Into<Timestamp>` | The date, the date and time, or the time, as a `TextColumn` writes them |
| `Formatted::bytes` | `u64` | The largest unit of 1,000 that keeps it at one or more, as in "1.3 GB" |
| `Formatted::duration` | A length of time, such as a `std::time::Duration` or `31.hours()` with `laravel::time::ToSpan` imported | Its largest unit and the one below it, as in "1 day, 7 hr" |

::include[../../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/formatted-values]{meta='preview="Two stat cards, Product images showing 1.3 GB and Time to ship showing 1 day, 7 hr."'}

`money` and `locale` format a number, so a `Formatted` value takes neither. Either one panics:

```text
the `Product images` stat's value is a moment, a size or a length of time, which `money` doesn't write: drop it
```

### Counts

`count` counts the rows of the stat's query. Its label is the model's name in the plural, as a resource's navigation item has it by default, unless `label` sets another. This entry of the overview's array counts the customers whom the user may list.

::include[../../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/5]

### Numeric aggregates

`sum`, `avg`, `min` and `max` take a column of the query's model, whose label is the stat's. A closure such as `let orders = || context.scope::<Order>(Order::query())` gives each stat a query of its own. These two entries of the array average the order totals and find the largest.

::include[../../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/6]

A sum of no records is zero, as Laravel's `sum` is. An average, a minimum or a maximum of no records is a missing value.

A sum, a minimum or a maximum keeps the column's kind of number. An integer travels as a JSON number, and as text past what a JavaScript number holds exactly. A `Decimal` always travels as text, which the card formats as a number with every digit kept.

The database averages an integer or a float column as a float. A `Decimal` column's average is exact: one query reads the column's sum and its count of values, and Halogen divides them as decimals. It rounds to the sum's scale, with a tie away from zero. At two decimal places, `10.00` and `10.25` average to `10.13`, and `10.00`, `10.00` and `10.01` to `10.00`. SQLite stores a decimal as an integer or a float, so there the scale is that of the stored values.

### Record scope

`Stat::of` takes the query whose rows the stat aggregates, and every computed stat names one. `context.scope::<M>(query)` narrows a query to the records that the user may list through `M`'s resource in the panel, which the resource's [scope](../resources/scoping.md) decides. On a page of a nested resource, it keeps the records under the page's parent record. A model without a resource keeps its query.

This count narrows the products to the user's scope, then keeps those out of stock.

::include[../../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/7]

A stat over `Product::query()` alone reads every row of the table, whatever the resource's scope. The query names its model, so a count needs no column to know what it counts.

### Labels

`label` replaces the aggregate's label, the model's or the column's, before the terminal call runs the query. It takes words or a catalog's key, in the request's locale. **Out of stock** above tells the user what the count keeps. Name the period and the unit that a figure measures.

### Period comparisons

`compare_previous` takes a date column and a number of days. The stat aggregates the records of the last days alone, up to the current moment, and runs the same aggregate over the period of the same length before them. This stat counts the customers who signed up in the last 30 days.

::include[../../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/8]

The card shows the change under the value, as in "+12% vs the previous 30 days". Zero days count as one. A rise shows in the success color and a fall in the danger color. A previous value of zero, or none, leaves the comparison out. The direction alone doesn't say whether the result is good for the business, so word the label to make that plain.

The comparison runs a copy of the query, so its builder is `Clone`, as laravel-rust's `Builder` is.

### Ranges

`ranges` puts a picker beside a compared stat's label, from which the user picks the period that the stat covers. It takes the widget's `Context` and the ranges in the picker's order, each a `StatRange` of `halogen::widgets`.

| Range | Covers | The picker shows |
|---|---|---|
| `StatRange::days(7)` | The last 7 days | **Last 7 days** |
| `StatRange::MonthToDate` | The month so far, from midnight UTC on its first day | **Month to date** |
| `StatRange::YearToDate` | The year so far, from midnight UTC on January 1 | **Year to date** |

Each range ends at the current moment. This stat counts the customers of the last 7, 30 or 90 days, the month so far or the year so far.

::include[../../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/ranges]

The stat covers the days of `compare_previous` until the user picks another range, so those days are one of `ranges`. The comparison follows the pick. A range of days compares with as many days before it. The month so far compares with the same stretch of the month before, and the card reads "+12% vs the same period last month". On March 31 that stretch ends on February's last day, and the year so far on February 29 compares with the year before up to February 28.

Picking a range reloads the widget alone, once the panel's writes have finished. The pick travels under the widget's name, as `shop-overview[range]=mtd`, so a reload keeps it, and a widget that caches its content keeps an entry for each range. The stats of one overview that offer ranges share the pick. A missing value, or one that a stat doesn't offer, reads as the stat's default. A stat with a [link](#links) stays a link around its picker.

`StatRange::days(0)` panics. The terminal call returns an error for ranges without `compare_previous`:

```text
the `New customers` stat offers ranges of the date that `compare_previous` names: give it one
```

It returns another when `ranges` leaves out the days of `compare_previous`, here 14:

```text
the `New customers` stat covers 14d until the user picks a range, which isn't one of its `ranges`: add it to them
```

### Money

`money` takes a three-letter ISO 4217 code, which it uppercases. The browser writes the amount in the page's formatting locale.

::include[../../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/9]{meta='preview="A stat card labelled Shipping, this month that shows $1,250.50."'}

A code of another shape panics:

```text
the currency of the `Shipping, this month` stat is an ISO 4217 code, such as "EUR", not "dollars"
```

### Locale

`locale` takes a BCP 47 tag, such as `vi-VN`, which writes the number in place of the page's formatting locale. The comparison keeps the page's locale. A tag of another shape, such as `vi_VN`, panics:

```text
the locale of the `Revenue` stat: "vi_VN" isn't a BCP 47 language tag, such as "vi" or "vi-VN"
```

### Targets

`target` writes a goal or a limit beside the figure, and fills a bar toward it under both. The target takes the value's own format, so this one reads in dollars too. A computed stat sets it after the aggregate, as its other formats.

::include[../../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/targets]

A value above the target fills the bar, and one below zero leaves it empty. The figure stays as it is in both. A target of `None`, zero or less draws no bar, and neither does a missing value or a text that isn't a number. Assistive technology reads the bar by the stat's label, with the value and the target in words.

## Appearance

### Icons

`icon` places an icon beside the label, here `Icon::Users` beside the customers' count.

::include[../../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/10]{meta='preview="A stat card labelled Customers with a people icon, showing 60."'}

### Descriptions

`description` puts text under the value, such as the period that it covers. It takes words or a catalog's key, in the request's locale. `description_icon` draws an icon beside it.

::include[../../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/11]{meta='preview="A stat card labelled Returns showing 4, with Last 30 days under the figure."'}

### Values in a description [#description-values]

`description_value` gives a `:name` of the description its [`Formatted`](#formatted-values) value, which the browser writes in place, as `:placed` here. A catalog's message keeps a `:name` that its own replacements don't give, so the description can come from your catalog. A `:name` without a value shows as it is.

::include[../../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/description-values]

### Sparklines

`chart` takes the points of a line in order, and the card draws one from two points on. This stat counts every order that the user may list, and its line draws the counts of the last 30 days, which a [trend](charts.md#trends) gives.

::include[../../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/12]

### Colors

`color` colors the description and the sparkline together, and a [target](#targets)'s bar. `description_color` and `chart_color` set each apart. A comparison keeps the color of its direction, and so does the sparkline of a compared figure unless `chart_color` sets one.

::include[../../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/13]{meta='preview="A stat card labelled Returns showing 4, with Up from 1 under the figure in red."'}

### Target colors

A target's bar is drawn in the stat's [`color`](#colors). Without one, it is in the primary color, and in the success color once the value reaches the target. `thresholds` takes pairs of a share of the target, in percent, and the color from that share up, as a [progress column](../tables/progress-column.md#thresholds) does.

`lower_is_better` suits a limit rather than a goal. The bar turns to the warning color from 75% and to the danger color at the limit, here of 100 shelves.

::include[../../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/target-colors]{meta='preview="A stat card labelled Shelves in use showing 88 of 100 above an amber bar that is nearly full."'}

## Links

`url` makes the card lead to the records behind its figure. This stat links to the list's pending orders by a path written by hand.

::include[../../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/14]{meta='preview="A Pending stat card showing 12 and linking to the pending orders list."'}

`ListUrl`, from `halogen::widgets`, builds the URL of a resource's list from the resource's type. In a function that returns `laravel::Result<[Stat; 2]>`, these entries link to the pending orders and the archived products.

::include[../../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/15]

`tab` selects a tab, `filter` takes a typed column and its value, and `filter_named` names any other filter, as [Query strings](../../shared/query.md#query-grammar) lists them. `url` gives the absolute URL of the list, and fails when no panel of the resource's users is registered.

## Testing

Request the home page as an admin. `widget_data::<ShopOverview>().await` asserts that the page shows the widget and returns its data, with a reload of the widget's prop when the widget isn't eager. This test checks the first stat's label.

::include[../../../rust/examples/shop/docs/widgets/tests/samples/stats.rs#widgets/stats/16]{meta='title="tests/dashboard.rs"'}

Check the values against records that the test creates, and each audience's [visibility](../testing/pages-and-widgets.md).

## See also

- How-to: [Build a dashboard](dashboards.md)
- How-to: [Write a widget](write-a-widget.md)
- Reference: [Chart widgets](charts.md)
- Testing: [Test pages, dashboards and widgets](../testing/pages-and-widgets.md)
