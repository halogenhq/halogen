---
title: Stats widgets
description: Display scoped counts and aggregates with comparisons, sparklines, formatting and links to the measured records.
type: reference
related:
  - widgets/write-a-widget
  - widgets/charts
  - testing/pages-and-widgets
prerequisites:
  - widgets
filament: StatsOverviewWidget
---

`StatsOverviewWidget` lays out labelled cards for figures such as order count and revenue. Each card can include a comparison, description and sparkline.

## Usage

This `ShopOverview` compares the last 30 days with the preceding 30. Both cards exclude cancelled orders. Revenue also plots a daily trend.

::include[../../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/1]{meta='title="src/admin/widgets/shop_overview.rs"'}

A computed card reads in one shape: `Stat::of` takes the query, `label` and `compare_previous` shape the card, and the aggregate, `count`, `sum`, `avg`, `min` or `max`, ends the chain and runs it. Awaiting it returns a `Stat` you can format, color and link. The renderer formats numbers in the page locale, preserves text and shows a dash for a missing value.

**Binds to** a model's query, or values you supply to `Stat::new`.

**Compiles only on** numeric columns for sums, averages and extrema, including optional numbers. Comparisons require a date or timestamp column.

## Options

| Option | Method | Takes | Effect |
|---|---|---|---|
| [Cards](#cards) | `StatsOverviewWidget::new` | Iterable of `Stat` | Arrange cards in order |
| [Empty content](#empty-content) | `empty_state` | `EmptyState` | Explain an empty overview |
| [Supplied values](#supplied-values) | `Stat::new` | Label, value | Display application data |
| [Counts](#counts) | `count` | No argument | Count rows |
| [Numeric aggregates](#numeric-aggregates) | `sum`, `avg`, `min`, `max` | Numeric column | Compute a figure |
| [Record scope](#record-scope) | `Stat::of` | Builder | Choose the records |
| [Labels](#labels) | `label` | Text | Name an aggregate |
| [Period comparisons](#period-comparisons) | `compare_previous` | Date column, days | Compare adjacent periods |
| [Money](#money) | `money` | Currency code | Format an amount |
| [Locale](#locale) | `locale` | Language tag | Change number formatting |
| [Icons](#icons) | `icon` | `Icon` | Illustrate the label |
| [Descriptions](#descriptions) | `description`, `description_icon` | Text, `Icon` | Explain a figure |
| [Sparklines](#sparklines) | `chart` | Iterable of `f64` | Draw a line |
| [Colors](#colors) | `color`, `description_color`, `chart_color` | `Color` | Tint text and line |
| [Links](#links) | `url` | URL | Make the card a link |

Set layout, loading and access when [registering the widget](write-a-widget.md#place-and-load-a-widget).

## Overview content

### Cards

An overview spans the grid by default. Supply the cards in reading order, here a warehouse count followed by the carrier's name.

::include[../../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/2]{meta='preview="Two stat cards, Warehouses showing 2 and Carrier showing Parcelway."'}

### Empty content

On a customer's record page, `CustomerSpend` reads the key and scopes the order query. Without a key it returns no cards. With a customer but no orders, it offers a link to Create.

::include[../../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/3]{meta='title="src/admin/widgets/customer_spend.rs"'}

An empty overview without an `EmptyState` draws nothing. A card showing zero still counts as content.

## Values

### Supplied values

Pass a label and a value convertible to JSON to `Stat::new`. Use this for text or a figure you already computed.

::include[../../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/4]{meta='preview="A stat card labelled Carrier that shows Parcelway."'}

### Counts

Inside the overview's card array, count the customers the user can reach. The default label is the model's name in the plural, as its resource's navigation item is.

::include[../../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/5]

### Numeric aggregates

Use a closure such as `let orders = || context.scope::<Order>(Order::query())` to give each card its own builder. Add these two entries to the array for average and largest order totals. The default label is the column's.

::include[../../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/6]

An empty sum returns zero. An empty average, minimum or maximum has no value. Sums and extrema retain the column's numeric kind. Large integers beyond the safe JSON number range travel as text. Decimals always travel as text to preserve precision.

The database computes integer and floating-point averages as floats. For a decimal average, one query reads the sum and count. Halogen divides as decimals and rounds to the sum's scale, with a tie away from zero. At two decimal places, `10.00` and `10.25` average to `10.13`, and `10.00`, `10.00` and `10.01` to `10.00`. SQLite uses the scale of the stored values.

### Record scope

`Stat::of` takes the query whose rows the card aggregates, and every card names one. `Order::query()` reads all of a model's records, and `context.scope` narrows a query to the resource's scope for the user. This count applies the resource scope and then matches products at zero stock.

::include[../../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/7]

The query names its model, so a count needs no column to know what it counts.

### Labels

Use `label` to replace the model or column label before the terminal call runs the query. **Out of stock** tells the user what the count excludes.

### Period comparisons

Use `compare_previous` to run the same aggregate for two adjacent periods. This card compares customer signups over 30 days with the 30 days before them.

::include[../../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/8]

Zero days counts as one. A rise uses the success color and a fall the danger color. A zero or missing previous value suppresses the comparison. The comparison copies the query, so its builder must be `Clone`, as laravel-rust's `Builder` is.

### Money

Pass a three-letter ISO 4217 code to `money`. The builder uppercases it and panics on a malformed code.

::include[../../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/9]{meta='preview="A stat card labelled Shipping, this month that shows $1,250.50."'}

### Locale

Set `locale` on the resulting `Stat` with a BCP 47 tag such as `vi-VN`. A malformed tag such as `vi_VN` causes a panic. The comparison keeps the page locale.

## Appearance

### Icons

Place `Icon::Users` beside the customer label with `icon`.

::include[../../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/10]{meta='preview="A stat card labelled Customers with a people icon, showing 60."'}

### Descriptions

Use `description` to put the reporting period below the value. Add `description_icon` to place an icon beside that text.

::include[../../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/11]{meta='preview="A stat card labelled Returns showing 4, with Last 30 days under the figure."'}

### Sparklines

Pass at least two ordered points to `chart`. This code uses the full scoped order count for the card and the last 30 daily counts of a [trend](charts.md#trends) for the line.

::include[../../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/12]

### Colors

`color` sets the description and sparkline together. Use `description_color` and `chart_color` to override them separately. Automatic comparisons keep their direction colors.

::include[../../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/13]{meta='preview="A stat card labelled Returns showing 4, with Up from 1 under the figure in red."'}

## Links

Use `url` to take users to the records behind the value. This helper links to the pending orders tab.

::include[../../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/14]{meta='preview="A Pending stat card showing 12 and linking to the pending orders list."'}

For panel-aware links, import `ListUrl` from `halogen::widgets`. In a function returning `laravel::Result<[Stat; 2]>`, use these entries for pending orders and archived products.

::include[../../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/15]

`tab` takes a tab name, which the list reads from `?tab=`. `filter` takes a typed column and value. Use `filter_named` for another filter key. Building the URL requires a registered panel.

## Testing

Request the home page as an admin. `widget_data::<ShopOverview>().await` returns the overview, loading deferred data when needed. This assertion checks the first card's label.

::include[../../../rust/examples/shop/docs/widgets/tests/samples/stats.rs#widgets/stats/16]{meta='title="tests/dashboard.rs"'}

Also check the values with known records and verify [visibility](../testing/pages-and-widgets.md) for each audience.

## See also

- How-to: [Build a dashboard](dashboards.md)
- How-to: [Write a widget](write-a-widget.md)
- Reference: [Chart widgets](charts.md)
- Testing: [Test pages, dashboards and widgets](../testing/pages-and-widgets.md)
