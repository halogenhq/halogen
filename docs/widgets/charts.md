---
title: Charts
description: Draw lines, bars, shares and points, from your own numbers or straight from your records.
---

## Introduction

A chart draws your figures, so your team can see a change or a difference at a glance. You may pass the names below the bars to :rust[`labels`]:go[`Labels`]:php[`labels`], and the values to :rust[`dataset`]:go[`Dataset`]:php[`dataset`]:

::include[../../rust/examples/shop/docs/widgets/src/charts.rs#widgets/charts/2]{meta='preview="A bar chart of orders on Mon, Tue and Wed, at 12, 9 and 15."'}

::include[../../go/examples/shop/docs/widgets/charts/widgets/orders_per_day.go#widgets/charts/2]{meta='title="admin/widgets/orders_per_day.go"'}

::include[../../php/examples/shop/docs/app/Widgets/Written/OrdersPerDay.php#widgets/charts/2]{meta='title="app/Admin/Widgets/OrdersPerDay.php"'}

A dataset has a name and one value for each label. You create it with :rust[`Dataset::new`]:go[`widgets.NewDataset`]:php[`Dataset::make`].

You return a chart from the :rust[`content`]:go[`Content`]:php[`content`] method of a [widget](index.md).:php[ The widget extends `ChartWidget`.] Most charts don't need their numbers written out like this. Halogen can count your records [over time](#trends) or [by group](#partitions).

Below each chart, the user may open **Show the data** to read the same figures in a table, where a figure may [link to its records](#links). This also makes the chart usable with a screen reader.

## Choosing the kind of chart

Each kind has a constructor of its own, such as :rust[`ChartWidget::bar`]:go[`widgets.NewBarChart`]:php[`Chart::bar`] in the last example. If the kind comes from a variable, pass it to :rust[`ChartWidget::new`]:go[`widgets.NewChart`]:php[`Chart::make`] instead:

::include[../../rust/examples/shop/docs/widgets/src/charts.rs#widgets/charts/chart-type]

::include[../../go/examples/shop/docs/widgets/charts/widgets/charts.go#widgets/charts/chart-type]{meta='title="admin/widgets/charts.go"'}

::include[../../php/examples/shop/docs/widgets/charts.php#widgets/charts/chart-type]

### Lines and areas

A :rust[`line`]:go[`NewLineChart`]:php[`line`] chart shows how values change. In this example, two datasets share the same labels, and the chart adds a legend:

::include[../../rust/examples/shop/docs/widgets/src/charts.rs#widgets/charts/5]{meta='preview="A line chart with a legend. From October to December, orders rise from 210 to 244 to 301. Returns are 9, 12 and 11."'}

::include[../../go/examples/shop/docs/widgets/charts/widgets/charts.go#widgets/charts/5]{meta='title="admin/widgets/charts.go"'}

::include[../../php/examples/shop/docs/widgets/charts.php#widgets/charts/5]

Halogen gives each dataset its own color. You may set another one using the :rust[`color`]:go[`Color`]:php[`color`] method, as the example does for the returns.

To fill the area below the line, use :rust[`area`]:go[`NewAreaChart`]:php[`area`]:

::include[../../rust/examples/shop/docs/widgets/src/charts.rs#widgets/charts/area]{meta='preview="An area chart of orders rising from 210 in October to 301 in December."'}

::include[../../go/examples/shop/docs/widgets/charts/widgets/charts.go#widgets/charts/area]{meta='title="admin/widgets/charts.go"'}

::include[../../php/examples/shop/docs/widgets/charts.php#widgets/charts/area]

### Shares of a whole

When the values add up to a whole, you may draw them as slices using :rust[`pie`]:go[`NewPieChart`]:php[`pie`]. A :rust[`doughnut`]:go[`NewDoughnutChart`]:php[`doughnut`] is the same with a hole in the middle:

::include[../../rust/examples/shop/docs/widgets/src/charts.rs#widgets/charts/slices]{meta='preview="A pie chart of orders by shipping method, with Standard the largest slice, then Express and Pickup."'}

::include[../../go/examples/shop/docs/widgets/charts/widgets/charts.go#widgets/charts/slices]{meta='title="admin/widgets/charts.go"'}

::include[../../php/examples/shop/docs/widgets/charts.php#widgets/charts/slices]

A :rust[`polar_area`]:go[`NewPolarAreaChart`]:php[`polarArea`] chart gives every slice the same angle, and a larger value reaches further out:

::include[../../rust/examples/shop/docs/widgets/src/charts.rs#widgets/charts/polar-area]{meta='preview="A polar area chart of the same three shipping methods, with Standard reaching furthest."'}

::include[../../go/examples/shop/docs/widgets/charts/widgets/charts.go#widgets/charts/polar-area]{meta='title="admin/widgets/charts.go"'}

::include[../../php/examples/shop/docs/widgets/charts.php#widgets/charts/polar-area]

These three kinds draw one dataset. If you pass more, only the first appears.

### Several scores at once

A :rust[`radar`]:go[`NewRadarChart`]:php[`radar`] chart has one axis for each label. It works well when you compare two things on the same scores:

::include[../../rust/examples/shop/docs/widgets/src/charts.rs#widgets/charts/radar]{meta='preview="A radar chart of five customer ratings, this year against last year."'}

::include[../../go/examples/shop/docs/widgets/charts/widgets/charts.go#widgets/charts/radar]{meta='title="admin/widgets/charts.go"'}

::include[../../php/examples/shop/docs/widgets/charts.php#widgets/charts/radar]

### Points and bubbles

To see how two values vary together, use a :rust[`scatter`]:go[`NewScatterChart`]:php[`scatter`] chart. It has no labels. Its dataset comes from :rust[`Dataset::points`]:go[`widgets.NewPointsDataset`]:php[`Dataset::points`], and each point has two numbers, here a price and the units sold:

::include[../../rust/examples/shop/docs/widgets/src/charts.rs#widgets/charts/4]{meta='preview="A scatter chart of two products, one priced at 49 with 120 units sold and one at 199 with 31."'}

::include[../../go/examples/shop/docs/widgets/charts/widgets/charts.go#widgets/charts/4]{meta='title="admin/widgets/charts.go"'}

::include[../../php/examples/shop/docs/widgets/charts.php#widgets/charts/4]

A :rust[`bubble`]:go[`NewBubbleChart`]:php[`bubble`] chart adds a third number, which sets the size of the bubble. Its dataset comes from :rust[`Dataset::bubbles`]:go[`widgets.NewBubblesDataset`]:php[`Dataset::bubbles`]:

::include[../../rust/examples/shop/docs/widgets/src/charts.rs#widgets/charts/bubbles]{meta='preview="A bubble chart of three categories by price, units sold and size."'}

::include[../../go/examples/shop/docs/widgets/charts/widgets/charts.go#widgets/charts/bubbles]{meta='title="admin/widgets/charts.go"'}

::include[../../php/examples/shop/docs/widgets/charts.php#widgets/charts/bubbles]

### Stacking the bars

If the datasets are parts of one total, you may stack them using the :rust[`stacked`]:go[`Stacked`]:php[`stacked`] method. The height of each bar is then the total:

::include[../../rust/examples/shop/docs/widgets/src/charts.rs#widgets/charts/stacked]{meta='preview="A stacked bar chart of Standard and Express orders from October to December."'}

::include[../../go/examples/shop/docs/widgets/charts/widgets/charts.go#widgets/charts/stacked]{meta='title="admin/widgets/charts.go"'}

::include[../../php/examples/shop/docs/widgets/charts.php#widgets/charts/stacked]

### Turning the bars

If the labels are long, you may turn the bars on their side using the :rust[`horizontal`]:go[`Horizontal`]:php[`horizontal`] method. Each label then has a line of its own:

::include[../../rust/examples/shop/docs/widgets/src/charts.rs#widgets/charts/horizontal]{meta='preview="A horizontal bar chart of units sold for three products with long names."'}

::include[../../go/examples/shop/docs/widgets/charts/widgets/charts.go#widgets/charts/horizontal]{meta='title="admin/widgets/charts.go"'}

::include[../../php/examples/shop/docs/widgets/charts.php#widgets/charts/horizontal]

This method only works on a bar chart.

## Showing change over time [#trends]

You don't need to group your records by date. A trend does it for you. In this example, the chart shows the new customers of the last 12 months:

::include[../../rust/examples/shop/docs/widgets/src/charts.rs#widgets/charts/6]{meta='preview="A bar chart of new customers for each month from January to December."'}

::include[../../go/examples/shop/docs/widgets/charts/widgets/charts.go#widgets/charts/6]{meta='title="admin/widgets/charts.go"'}

::include[../../php/examples/shop/docs/widgets/charts.php#widgets/charts/6]

You pass a query and a date column to :rust[`Trend::of`]:go[`widgets.NewTrend`]:php[`Trend::of`]. Then, choose the steps:

- :rust[`per`]:go[`Per`]:php[`per`] sets the length of a step. It may be a minute, an hour, a day, a week, a month or a year. By default, it is a day.
- :rust[`last`]:go[`Last`]:php[`last`] sets how many steps to show, with the current one included. By default, there are 30.

Pass your query through :rust[`context.scope`]:go[`c.Scope`]:php[`$context->scope`] first, so each user only sees [their own records](index.md#reading-the-right-records). A trend runs one query, however many steps it has.

Finally, choose what to calculate. Use :rust[`count`]:go[`Count`]:php[`count`] for the number of records, or :rust[`sum`, `avg`, `min` or `max`]:go[`Sum`, `Avg`, `Min` or `Max`]:php[`sum`, `avg`, `min` or `max`] for a numeric column. Here is a whole widget, which adds up the revenue of each week:

::include[../../rust/examples/shop/src/admin/widgets/revenue_per_week.rs#widgets/charts/1]{meta='title="src/admin/widgets/revenue_per_week.rs" preview="An area chart of revenue per week over 16 weeks, with a smooth line and dollar amounts on the axis."'}

::include[../../go/examples/shop/admin/widgets/revenue_per_week.go#widgets/charts/1]{meta='title="admin/widgets/revenue_per_week.go"'}

::include[../../php/examples/shop/app/Admin/Widgets/RevenuePerWeek.php#widgets/charts/1]{meta='title="app/Admin/Widgets/RevenuePerWeek.php"'}

The :rust[`trend`]:go[`Trend`]:php[`trend`] method takes a name and the result, and sets both the labels and the values of the chart. A step without records shows 0.

The current step isn't over yet, so the chart draws a lighter bar, or a dashed line to an open dot. The table and the tooltip add "(so far)" to its label.

You may also use the result without a chart. Each item has its value in :rust[`aggregate`]:go[`Aggregate`]:php[`value`], and its :rust[`label()`]:go[`Label()`]:php[`label()`] method returns the date, such as `2026-12-03`. For an hour or a minute, it returns the time in UTC, such as `2026-12-03T10:00:00Z`.

A day, a week, a month and a year start at midnight in the [user's time zone](../panels/languages.md#time-zones), as the ranges of a stat do. A chart per month and a stat beside it therefore count the same records for this month. Two users in different zones may see different figures for the same day.

When the clocks change, a day has 23 or 25 hours, and each record still counts once. A column that holds a date without a time isn't converted.

### Choosing the dates

To show a fixed period, use the :rust[`between`]:go[`Between`]:php[`between`] method in place of :rust[`last`]:go[`Last`]:php[`last`]. Both days are included, and you may pass them in either order:

::include[../../rust/examples/shop/docs/widgets/src/charts.rs#widgets/charts/between]

::include[../../go/examples/shop/docs/widgets/charts/widgets/charts.go#widgets/charts/between]{meta='title="admin/widgets/charts.go"'}

::include[../../php/examples/shop/docs/widgets/charts.php#widgets/charts/between]

If the first day falls inside a step, the chart starts at the beginning of that step. A week starts on Monday, unless you choose another day using :rust[`first_day_of_week`]:go[`FirstDayOfWeek`]:php[`firstDayOfWeek`].

### Drawing several trends

You may add more than one trend to a chart. Give them the same steps and the same period, because each one replaces the labels of the last:

::include[../../rust/examples/shop/docs/widgets/src/charts.rs#widgets/charts/7]{meta='preview="A stacked bar chart of new customers per week, in Germany and in France."'}

::include[../../go/examples/shop/docs/widgets/charts/widgets/charts.go#widgets/charts/7]{meta='title="admin/widgets/charts.go"'}

::include[../../php/examples/shop/docs/widgets/charts.php#widgets/charts/7]

## Comparing groups [#partitions]

A partition counts your records by the value of a column. In this example, the chart shows how many orders are in each status:

::include[../../rust/examples/shop/src/admin/widgets/orders_by_status.rs#widgets/charts/3]{meta='title="src/admin/widgets/orders_by_status.rs" preview="A doughnut of orders by status with a legend, with Delivered the largest slice."'}

::include[../../go/examples/shop/admin/widgets/orders_by_status.go#widgets/charts/3]{meta='title="admin/widgets/orders_by_status.go"'}

::include[../../php/examples/shop/app/Admin/Widgets/OrdersByStatus.php#widgets/charts/3]{meta='title="app/Admin/Widgets/OrdersByStatus.php"'}

:::rust
Pass the query and the column to `Partition::of`. If the column is an [enum](../resources/enums.md), each variant is a group, with its label.
:::

:::go
Pass the query and the column to `widgets.NewValuesPartition`. Then, name the groups using `EnumOptions` for an [enum](../resources/enums.md), or `Options` for other values.
:::

:::php
Pass the query and the column to `Partition::by`. If the model casts the column to an [enum](../resources/enums.md), each case is a group, with its label.
:::

Like a trend, a partition ends with :rust[`count`, `sum`, `avg`, `min` or `max`]:go[`Count`, `Sum`, `Avg`, `Min` or `Max`]:php[`count`, `sum`, `avg`, `min` or `max`]. The :rust[`partition`]:go[`Partition`]:php[`partition`] method takes a name and the result, and it replaces the labels of the chart.

The groups follow the order of your options, and a value that no record has shows 0. Records with another value, or with none, are counted together under **Other**, which only appears when it isn't 0. A chart shows up to 49 groups besides **Other**, and further options go there too.

:rust[Any enum with options works, such as the shipping method of the orders:]:go[You may also write the names yourself with `Options`, as here for the shipping method of the orders:]:php[Any column that is cast to an enum works, such as the shipping method of the orders:]

::include[../../rust/examples/shop/docs/widgets/src/charts.rs#widgets/charts/options]

::include[../../go/examples/shop/docs/widgets/charts/widgets/charts.go#widgets/charts/options]{meta='title="admin/widgets/charts.go"'}

::include[../../php/examples/shop/docs/widgets/charts.php#widgets/charts/options]

:::php
For other values, name the groups yourself with `options`, as in `->options(['card' => 'Card', 'cash' => 'Cash'])`.
:::

A boolean column has two groups, "Yes" and "No", so you don't need to name them:

::include[../../rust/examples/shop/docs/widgets/src/charts.rs#widgets/charts/booleans]

::include[../../go/examples/shop/docs/widgets/charts/widgets/charts.go#widgets/charts/booleans]{meta='title="admin/widgets/charts.go"'}

::include[../../php/examples/shop/docs/widgets/charts.php#widgets/charts/booleans]

### Grouping by a related record

You may also group by a relationship, such as the product of each order line. :rust[Pass the foreign key to `Partition::of`, and the column to show to `labels`.]:go[Pass the relationship to `widgets.NewPartition`, and the column to show to `Labels`.]:php[Pass the related column to `Partition::by`.] In this example, the bars carry the names of the products:

::include[../../rust/examples/shop/docs/widgets/src/charts.rs#widgets/charts/8]{meta='title="src/admin/widgets/units_by_product.rs" preview="A horizontal bar chart of the units sold of 16 products, sorted by name."'}

::include[../../go/examples/shop/docs/widgets/charts/widgets/units_by_product.go#widgets/charts/8]{meta='title="admin/widgets/units_by_product.go"'}

::include[../../php/examples/shop/docs/app/Widgets/UnitsByProduct.php#widgets/charts/8]{meta='title="app/Admin/Widgets/UnitsByProduct.php"'}

The column to show must hold text.:go[ The relationship must be a belongs-to.]:php[ The relationship must be a `BelongsTo`.] Records without a related record are left out.

These groups are sorted by name, and there is no limit to their number, so narrow the query if there are many.

## Opening the records behind a value [#links]

A figure often raises the next question: which records are these? You may answer it with a link to the list of the records. The user opens it with a click on the bar or the slice. On a touch screen, the first tap shows the value and the second one opens the list. Every kind of chart also has the links in **Show the data**, where the keyboard reaches them. For a line or a point, that is the only place.

For a trend, use the :rust[`url_with`]:go[`URLFunc`]:php[`urlUsing`] method. It gives you the days of each step, ready for a [date filter](../tables/filters.md) of the list:

::include[../../rust/examples/shop/docs/widgets/src/charts.rs#widgets/charts/trend-links]

::include[../../go/examples/shop/docs/widgets/charts/admin/chart_links.go#widgets/charts/trend-links]{meta='title="admin/chart_links.go"'}

::include[../../php/examples/shop/docs/widgets/charts.php#widgets/charts/trend-links]

You build the link with the same :rust[`ListUrl`]:go[`widgets.NewListURL`]:php[`ListUrl`] as [the link of a stat](stats.md#linking-to-the-records), and you don't need to turn it into text. The days read as `2026-12-01..2026-12-07`, with both days included. For an hour or a minute, they are times in the user's time zone, such as `2026-12-01T09:00..2026-12-01T09:59`, so the filter must keep the time too.

A partition has the same method. It gives you the value of each group, which is what a select filter on the column takes:

::include[../../rust/examples/shop/docs/widgets/src/charts.rs#widgets/charts/partition-links]

::include[../../go/examples/shop/docs/widgets/charts/admin/chart_links.go#widgets/charts/partition-links]{meta='title="admin/chart_links.go"'}

::include[../../php/examples/shop/docs/widgets/charts.php#widgets/charts/partition-links]

If you group by a relationship, you receive the key of the related record. For a boolean column, you receive `true` or `false`. **Other** holds several values, so it has no link.

If you write the numbers yourself, pass a link for each value to the :rust[`urls`]:go[`URLs`]:php[`urls`] method of the dataset, in the order of the values. Leave out a value that has no list with :rust[`None`]:go[`nil`]:php[`null`]:

::include[../../rust/examples/shop/docs/widgets/src/charts.rs#widgets/charts/dataset-links]

::include[../../go/examples/shop/docs/widgets/charts/admin/chart_links.go#widgets/charts/dataset-links]{meta='title="admin/chart_links.go"'}

::include[../../php/examples/shop/docs/widgets/charts.php#widgets/charts/dataset-links]

The user only sees a link to a list that they may open. For everyone else, the value is plain text. If the chart counts fewer records than the list shows, add the same limits as filters, or leave out the link.

## Filtering one chart

You may let the user choose what a single chart shows, such as the period:

::include[../../rust/examples/shop/docs/widgets/src/charts.rs#widgets/charts/12]{meta='title="src/admin/widgets/revenue.rs" preview="A line chart of revenue with a select set to Last 13 weeks above it."'}

::include[../../go/examples/shop/docs/widgets/charts/widgets/revenue.go#widgets/charts/12]{meta='title="admin/widgets/revenue.go"'}

::include[../../php/examples/shop/docs/app/Widgets/Revenue.php#widgets/charts/12]{meta='title="app/Admin/Widgets/Revenue.php"'}

:::rust
The choices are an enum. Read the current one using `context.chart_filter`, then pass it to the `filter` method. If the user hasn't chosen yet, or the address holds an unknown choice, you receive the default variant.
:::

:::go
Pass the choices to `c.ChartFilter`, which returns the current one. Then, pass it to the `Filter` method with the same choices. If the user hasn't chosen yet, or the address holds an unknown choice, you receive the first one.
:::

:::php
Return the choices from `filters`, each with its label. `$context->filter` holds the current one. If the user hasn't chosen yet, or the address holds an unknown choice, you receive the first one.
:::

Only this chart reloads when the choice changes. The choice goes into the address, such as `revenue[filter]=year`, so your team may share it. To filter several widgets at once, use the [filters of the dashboard](dashboards.md#sharing-filters-between-widgets).

## Customizing the chart

### Formatting the values

You may format the values on the axis using the :rust[`y_axis`]:go[`YAxis`]:php[`yAxis`] method. The same format applies when the user points at a value, and in the table:

::include[../../rust/examples/shop/docs/widgets/src/charts.rs#widgets/charts/9]{meta='preview="A bar chart of revenue whose axis reads in short dollar amounts, such as $10K."'}

::include[../../go/examples/shop/docs/widgets/charts/widgets/charts.go#widgets/charts/9]{meta='title="admin/widgets/charts.go"'}

::include[../../php/examples/shop/docs/widgets/charts.php#widgets/charts/9]

The format has these settings, and you may leave any of them out:

- :rust[`currency`]:go[`Currency`]:php[`currency`] shows amounts in a currency, such as `USD`.
- :rust[`decimal_places`]:go[`DecimalPlaces`]:php[`decimalPlaces`] sets the number of decimals.
- :rust[`divide_by`]:go[`DivideBy`]:php[`divideBy`] divides each value first, for example by 1000 to count in thousands.
- :rust[`minor_units`]:go[`MinorUnits`]:php[`minorUnits`] reads amounts that you store in cents, or in the smallest unit of their currency. It replaces the divisor.
- :rust[`compact`]:go[`Compact`]:php[`compact`] shortens large numbers, such as "10K".
- :rust[`locale`]:go[`Locale`]:php[`locale`] writes the numbers by the rules of one place, such as `de-DE`.

### Choosing the language

A chart writes dates and numbers in the language of the user. To keep one language for everyone, pass a language tag to the :rust[`locale`]:go[`Locale`]:php[`locale`] method:

::include[../../rust/examples/shop/docs/widgets/src/charts.rs#widgets/charts/locale]{meta='preview="A bar chart of Umsatz whose axis and values use German number formatting."'}

::include[../../go/examples/shop/docs/widgets/charts/widgets/charts.go#widgets/charts/locale]{meta='title="admin/widgets/charts.go"'}

::include[../../php/examples/shop/docs/widgets/charts.php#widgets/charts/locale]

If the format of the values has a locale of its own, the numbers follow that one.

### Changing the line

By default, straight lines join the points of a line or an area. You may draw a smooth curve using the :rust[`curve`]:go[`Curve`]:php[`curve`] method:

::include[../../rust/examples/shop/docs/widgets/src/charts.rs#widgets/charts/curve]{meta='preview="A smooth line of visitors from Monday to Friday."'}

::include[../../go/examples/shop/docs/widgets/charts/widgets/charts.go#widgets/charts/curve]{meta='title="admin/widgets/charts.go"'}

::include[../../php/examples/shop/docs/widgets/charts.php#widgets/charts/curve]

If a value stays the same until it changes, such as a price, use :rust[`Curve::Step`]:go[`schema.CurveStep`]:php[`Curve::Step`].

### Limiting the height

If a chart takes too much of the page, set the most pixels it may use with the :rust[`max_height`]:go[`MaxHeight`]:php[`maxHeight`] method:

::include[../../rust/examples/shop/docs/widgets/src/charts.rs#widgets/charts/10]{meta='preview="A low line chart of orders from October to December."'}

::include[../../go/examples/shop/docs/widgets/charts/widgets/charts.go#widgets/charts/10]{meta='title="admin/widgets/charts.go"'}

::include[../../php/examples/shop/docs/widgets/charts.php#widgets/charts/10]

This only makes a chart smaller. A chart is 256 pixels high, and 160 above a [list](dashboards.md#resource-widgets). A higher limit has no effect, except on horizontal bars, which take more room when they have many labels.

### Letting the user hide the chart

The :rust[`collapsible`]:go[`Collapsible`]:php[`collapsible`] method adds a button that hides the chart and its table:

::include[../../rust/examples/shop/docs/widgets/src/charts.rs#widgets/charts/collapsible]{meta='preview="A bar chart headed Orders with a button in its header that hides it."'}

::include[../../go/examples/shop/docs/widgets/charts/widgets/charts.go#widgets/charts/collapsible]{meta='title="admin/widgets/charts.go"'}

::include[../../php/examples/shop/docs/widgets/charts.php#widgets/charts/collapsible]

### Changing the empty message

A chart without values says "No data to show". You may say more using the :rust[`empty_state`]:go[`EmptyState`]:php[`emptyState`] method:

::include[../../rust/examples/shop/docs/widgets/src/charts.rs#widgets/charts/11]{meta='preview="An empty chart card with a box icon, the heading Nothing sold yet and the line Units show here once an order holds the product."'}

::include[../../go/examples/shop/docs/widgets/charts/widgets/charts.go#widgets/charts/11]{meta='title="admin/widgets/charts.go"'}

::include[../../php/examples/shop/docs/widgets/charts.php#widgets/charts/11]

It has the same parts as the [empty state of stats](stats.md#empty-state), so you may add a button too. A chart whose values are all 0 still counts as a chart with data.

## Available methods

:::go
In a test, `Schema(ctx)` returns the chart as the browser receives it.
:::

### Chart

These methods choose the kind of chart and how it looks.

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Kind | `ChartWidget::new` | `NewChart` | `Chart::make` | Takes the kind of chart from a value. |
| Lines and bars | `line`, `area`, `bar` | `NewLineChart`, `NewAreaChart`, `NewBarChart` | `line`, `area`, `bar` | Draw one value for each label. |
| Slices | `pie`, `doughnut`, `polar_area` | `NewPieChart`, `NewDoughnutChart`, `NewPolarAreaChart` | `pie`, `doughnut`, `polarArea` | Draw the shares of one dataset. |
| Radar | `radar` | `NewRadarChart` | `radar` | Draws one axis for each label. |
| Points | `scatter`, `bubble` | `NewScatterChart`, `NewBubbleChart` | `scatter`, `bubble` | Place points by their own numbers. |
| Labels | `labels` | `Labels` | `labels` | Name the values of the datasets. |
| Data | `dataset` | `Dataset` | `dataset` | Adds a dataset. |
| Trend | `trend` | `Trend` | `trend` | Adds a dataset over time, with its labels. |
| Partition | `partition` | `Partition` | `partition` | Adds a dataset by group, with its labels. |
| Stacked | `stacked` | `Stacked` | `stacked` | Puts the datasets on top of each other. |
| Horizontal | `horizontal` | `Horizontal` | `horizontal` | Turns the bars on their side. |
| Filter | `filter` | `Filter` | `filters` | Adds a choice above the chart. |
| Values | `y_axis` | `YAxis` | `yAxis` | Formats the values. |
| Locale | `locale` | `Locale` | `locale` | Writes dates and numbers in one language. |
| Line | `curve` | `Curve` | `curve` | Draws straight, smooth or stepped lines. |
| Height | `max_height` | `MaxHeight` | `maxHeight` | Limits the height, in pixels. |
| Hiding | `collapsible` | `Collapsible` | `collapsible` | Lets the user hide the chart. |
| Empty state | `empty_state` | `EmptyState` | `emptyState` | Replaces the message of a chart without values. |
| Schema | | `Schema` | | Returns the chart as the browser receives it, for a test. |

### Data

These methods give the chart its values.

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Dataset | `Dataset::new` | `NewDataset` | `Dataset::make` | Holds a name and one value for each label. |
| Points | `Dataset::points`, `Dataset::bubbles` | `NewPointsDataset`, `NewBubblesDataset` | `Dataset::points`, `Dataset::bubbles` | Hold two or three numbers for each point. |
| Color | `color` | `Color` | `color` | Sets the color of a dataset. |
| Links | `urls`, `url_with` | `URLs`, `URLFunc` | `urls`, `urlUsing` | Link the values of a dataset, a trend or a partition to their records. |
| Trend's query | `Trend::of` | `NewTrend` | `Trend::of` | Groups records by a date column. |
| Step | `per` | `Per` | `per` | Sets the length of each step. |
| Period | `last`, `between` | `Last`, `Between` | `last`, `between` | Show the last steps or a fixed period. |
| Week | `first_day_of_week` | `FirstDayOfWeek` | `firstDayOfWeek` | Sets the day a week starts on. |
| Partition's query | `Partition::of` | `NewValuesPartition`, `NewPartition` | `Partition::by` | Groups records by a column or a relationship. |
| Group names | `labels` | `Labels`, `Options`, `EnumOptions` | `options` | Name the groups. |
| Result | `count`, `sum`, `avg`, `min`, `max` | `Count`, `Sum`, `Avg`, `Min`, `Max` | `count`, `sum`, `avg`, `min`, `max` | Calculates a value for each step or group. |
| Step's label | `TrendValue::label` | `TrendValue.Label` | `TrendValue::label` | Returns the date or time that a step starts. |
