---
title: Stats widgets
description: Display scoped counts, aggregates, moments, sizes and lengths of time with comparisons, sparklines and links to the measured records.
type: reference
related:
  - widgets/write-a-widget
  - widgets/charts
  - testing/pages-and-widgets
prerequisites:
  - widgets
filament: StatsOverviewWidget
---

`StatsOverviewWidget` lays out labelled cards for figures such as an order count and the revenue. Each card can carry a comparison, a description and a sparkline.

## Usage

This `ShopOverview` compares the last 30 days with the 30 before them. Both cards leave out cancelled orders, and Revenue also draws a daily trend.

::include[../../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/1]{meta='title="src/admin/widgets/shop_overview.rs"'}

A computed card reads in one shape: `Stat::of` takes the query, `label` and `compare_previous` shape the card, and the aggregate, `count`, `sum`, `avg`, `min` or `max`, ends the chain and runs it. Awaiting it returns a `Stat` to format, color and link. The renderer writes numbers, moments, sizes and lengths of time in the page's locale and time zone, shows text as it is, and a dash for a missing value.

**Binds to** a model's query, or the values that you give `Stat::new`.

**Compiles only on** numeric columns for sums, averages and extrema, optional numbers included. A comparison takes a date or timestamp column.

## Options

| Option | Method | Takes | Effect |
|---|---|---|---|
| [Cards](#cards) | `StatsOverviewWidget::new` | `Stat`s | Arranges the cards in order |
| [Empty content](#empty-content) | `empty_state` | `EmptyState` | Explains an empty overview |
| [Supplied values](#supplied-values) | `Stat::new` | A label and a value | Shows the application's data |
| [Moments, sizes and lengths of time](#formatted-values) | `Formatted::since`, `date`, `date_time`, `time`, `bytes`, `duration` | A timestamp, a count of bytes or a length of time | Writes it in the reader's locale and time zone |
| [Counts](#counts) | `count` | Nothing | Counts rows |
| [Numeric aggregates](#numeric-aggregates) | `sum`, `avg`, `min`, `max` | A numeric column | Computes a figure |
| [Record scope](#record-scope) | `Stat::of` | A query | Chooses the records |
| [Labels](#labels) | `label` | Text | Names an aggregate |
| [Period comparisons](#period-comparisons) | `compare_previous` | A date column and days | Compares adjacent periods |
| [Money](#money) | `money` | A currency code | Formats an amount |
| [Locale](#locale) | `locale` | A language tag | Changes the number's locale |
| [Icons](#icons) | `icon` | `Icon` | Illustrates the label |
| [Descriptions](#descriptions) | `description`, `description_icon` | Text, `Icon` | Explains a figure |
| [Values in a description](#description-values) | `description_value` | A name and a `Formatted` value | Writes a moment, a size or a length of time in the description |
| [Sparklines](#sparklines) | `chart` | `f64`s | Draws a line |
| [Colors](#colors) | `color`, `description_color`, `chart_color` | `Color` | Tints the text and the line |
| [Links](#links) | `url` | A URL | Makes the card a link |

The layout, the loading and the access are set as you [register the widget](write-a-widget.md#place-and-load-a-widget).

## Overview content

### Cards

An overview spans the grid. Give the cards in reading order, here a warehouse count and then the carrier's name.

::include[../../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/2]{meta='preview="Two stat cards, Warehouses showing 2 and Carrier showing Parcelway."'}

### Empty content

On a customer's record page, `CustomerSpend` reads the record's key and scopes the order query by it. Without a key it returns no cards. For a customer without orders, it offers a link to the Create page.

::include[../../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/3]{meta='title="src/admin/widgets/customer_spend.rs"'}

An empty overview without an `EmptyState` draws nothing. A card that shows zero still counts as content.

## Values

### Supplied values

`Stat::new` takes a label and a value: a number or a text that converts to JSON, or a [`Formatted`](#formatted-values) value. Use it for text or a figure that you computed.

::include[../../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/4]{meta='preview="A stat card labelled Carrier that shows Parcelway."'}

### Moments, sizes and lengths of time [#formatted-values]

`Formatted` sends a value with how to write it, and the reader's browser writes it in their locale and a moment in their time zone, so no server words it:

| Constructor | Takes | Shows |
|---|---|---|
| `Formatted::since` | `impl Into<Timestamp>` | How long ago, or how far ahead, as in "3 hours ago" |
| `Formatted::date`, `date_time`, `time` | `impl Into<Timestamp>` | The date, the date and time, or the time, as a `TextColumn` does |
| `Formatted::bytes` | `u64` | The largest unit of 1,000 that keeps it at one or more, as in "1.3 GB" |
| `Formatted::duration` | A length of time, such as a `std::time::Duration` or `31.hours()` | Its largest unit and the one below it, as in "1 day, 7 hr" |

::include[../../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/formatted-values]{meta='preview="Two stat cards, Product images showing 1.3 GB and Time to ship showing 1 day, 7 hr."'}

A `Formatted` value takes no `money` or `locale`, which format a number: either panics.

### Counts

In the overview's array of cards, count the customers whom the user can reach. The label defaults to the model's name in the plural, as its resource's navigation item has it.

::include[../../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/5]

### Numeric aggregates

A closure such as `let orders = || context.scope::<Order>(Order::query())` gives each card its own query. These two entries of the array average the order totals and find the largest. The label defaults to the column's.

::include[../../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/6]

An empty sum is zero, and an empty average, minimum or maximum has no value. Sums and extrema keep the column's kind of number. An integer past JSON's safe range travels as text, and a decimal always does, to keep its precision.

The database averages integers and floats as floats. A decimal's average reads the sum and the count in one query, and Halogen divides them as decimals, rounded to the sum's scale with a tie away from zero. At two decimal places, `10.00` and `10.25` average to `10.13`, and `10.00`, `10.00` and `10.01` to `10.00`. SQLite uses the scale of the stored values.

### Record scope

`Stat::of` takes the query whose rows the card aggregates, and every card names one. `Order::query()` reads all of a model's records, and `context.scope` narrows a query to the resource's scope for the user. This count applies the resource's scope, then keeps the products out of stock.

::include[../../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/7]

The query names its model, so a count needs no column to know what it counts.

### Labels

`label` replaces the model's or the column's label before the aggregate runs the query. **Out of stock** tells the user what the count leaves out.

### Period comparisons

`compare_previous` runs the same aggregate over two adjacent periods. This card compares the customers who signed up in the last 30 days with the 30 days before.

::include[../../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/8]

Zero days count as one. A rise shows in the success color and a fall in the danger color, and a previous value of zero or none shows no comparison. The comparison copies the query, so its builder is `Clone`, as laravel-rust's `Builder` is.

### Money

`money` takes a three-letter ISO 4217 code, which the builder uppercases, and panics on a malformed one.

::include[../../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/9]{meta='preview="A stat card labelled Shipping, this month that shows $1,250.50."'}

### Locale

`locale` writes the number in a BCP 47 tag, such as `vi-VN`, and panics on a malformed one such as `vi_VN`. The comparison keeps the page's locale.

## Appearance

### Icons

`icon` places `Icon::Users` beside the customers' label.

::include[../../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/10]{meta='preview="A stat card labelled Customers with a people icon, showing 60."'}

### Descriptions

`description` puts the reporting period under the value, as words or a catalog's key in the request's locale, and `description_icon` places an icon beside it.

::include[../../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/11]{meta='preview="A stat card labelled Returns showing 4, with Last 30 days under the figure."'}

### Values in a description [#description-values]

`description_value` gives a `:name` of the description its [`Formatted`](#formatted-values) value, which the browser writes in place, as `:placed` here. A catalog's message keeps a `:name` that its own replacements don't give, so the description can come from your catalog. A `:name` without a value shows as it is.

::include[../../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/description-values]

### Sparklines

`chart` takes at least two ordered points. This card counts every scoped order, and its line draws the last 30 daily counts of a [trend](charts.md#trends).

::include[../../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/12]

### Colors

`color` tints the description and the sparkline together, and `description_color` and `chart_color` set them apart. A comparison keeps the colors of its direction.

::include[../../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/13]{meta='preview="A stat card labelled Returns showing 4, with Up from 1 under the figure in red."'}

## Links

`url` takes the user to the records behind the value. This helper links to the pending orders' tab.

::include[../../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/14]{meta='preview="A Pending stat card showing 12 and linking to the pending orders list."'}

For a link that knows the panel, import `ListUrl` from `halogen::widgets`. In a function that returns `laravel::Result<[Stat; 2]>`, these entries link to the pending orders and the archived products.

::include[../../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/15]

`tab` takes a tab's name, which the list reads from `?tab=`. `filter` takes a typed column and a value, and `filter_named` another filter's key. Building the URL needs a registered panel.

## Testing

Request the home page as an admin. `widget_data::<ShopOverview>().await` returns the overview, and loads deferred data when it has to. This assertion checks the first card's label.

::include[../../../rust/examples/shop/docs/widgets/tests/samples/stats.rs#widgets/stats/16]{meta='title="tests/dashboard.rs"'}

Also check the values against known records, and each audience's [visibility](../testing/pages-and-widgets.md).

## See also

- How-to: [Build a dashboard](dashboards.md)
- How-to: [Write a widget](write-a-widget.md)
- Reference: [Chart widgets](charts.md)
- Testing: [Test pages, dashboards and widgets](../testing/pages-and-widgets.md)
