---
title: Stats
description: Show a value or a scoped aggregate with a comparison, range picker, sparkline, target or link to the underlying records.
type: reference
related:
  - widgets
  - widgets/charts
  - widgets/dashboards
  - test-and-deploy/test-resources
filament: StatsOverviewWidget
api:
  rust: halogen::widgets::StatsOverviewWidget
  go: halogenhq.dev/halogen/widgets.StatsOverview
---

A stats overview shows labelled figures side by side.

::include[../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/2]{meta='preview="Two stat cards, Warehouses showing 2 and Carrier showing Parcelway."'}

::include[../../go/examples/shop/docs/widgets/stats/widgets/stats.go#widgets/stats/2]{meta='title="admin/widgets/stats.go"'}

## Options

| Option | Rust | Go | Does |
|---|---|---|---|
| Overview | `StatsOverviewWidget::new` | `widgets.NewStatsOverview` | Sets card order. |
| Value | `Stat::new` | `widgets.NewStat` | Shows text, a number or a formatted value. |
| Query | `Stat::of`, `Context::scope` | `widgets.NewStatAggregate`, `Context.Scope` | Selects [scoped records](index.md#write-a-widget). |
| Count | `count` | `Count` | Counts records. |
| Aggregate | `sum`, `avg`, `min`, `max` | `Sum`, `Avg`, `Min`, `Max` | Aggregates a numeric column. |
| Label | `label` | `Label` | Overrides the plural model or column label. |
| Comparison | `compare_previous` | `ComparePrevious` | Compares consecutive periods on a date column. |
| Range picker | `ranges` | `Ranges` | Offers [periods](#ranges). |
| Currency | `money` | `Money` | Uses an ISO 4217 code. |
| Locale | `locale` | `Locale` | Overrides number formatting with a BCP 47 tag. |
| Moments | `Formatted::date`, `date_time`, `time`, `since` | `widgets.Date`, `DateTime`, `Time`, `Since` | Shows local or relative time. |
| Size and duration | `Formatted::bytes`, `duration` | `widgets.Bytes`, `Duration` | Formats bytes or elapsed time. |
| Icon | `icon` | `Icon` | Marks the label. |
| Description | `description`, `description_icon` | `Description`, `DescriptionIcon` | Adds context below the figure. |
| Placeholder | `description_value` | `DescriptionValue` | Replaces `:name` with a formatted value. |
| Sparkline | `chart` | `Chart` | Connects two or more points. |
| Color | `color` | `Color` | Colors the description, sparkline and target bar. |
| Overrides | `description_color`, `chart_color` | `DescriptionColor`, `ChartColor` | Colors the description or line separately. |
| Goal | `target` | `Target` | Fills a bar toward a positive target. |
| Thresholds | `thresholds`, `lower_is_better` | `Thresholds`, `LowerIsBetter` | Colors the bar by percentage. |
| Link | `url` | `URL` | Makes the card a link. |
| Empty overview | `empty_state` | `EmptyState` | Replaces an overview without cards. |

## Format supplied values [#values]

Use currency and locale settings only on numbers. The browser formats moments, sizes and durations in the viewer's locale.

::include[../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/4]{meta='preview="A stat card labelled Carrier that shows Parcelway."'}

::include[../../go/examples/shop/docs/widgets/stats/widgets/stats.go#widgets/stats/4]{meta='title="admin/widgets/stats.go"'}

::include[../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/9]{meta='preview="A stat card labelled Shipping, this month that shows $1,250.50."'}

::include[../../go/examples/shop/docs/widgets/stats/widgets/stats.go#widgets/stats/9]{meta='title="admin/widgets/stats.go"'}

::include[../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/formatted-values]{meta='preview="Two stat cards, Product images showing 1.3 GB and Time to ship showing 1 day, 7 hr."'}

::include[../../go/examples/shop/docs/widgets/stats/widgets/stats.go#widgets/stats/formatted-values]{meta='title="admin/widgets/stats.go"'}

### Explain a figure

Include the reporting period or last order time.

::include[../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/10]{meta='preview="A stat card labelled Customers with a people icon, showing 60."'}

::include[../../go/examples/shop/docs/widgets/stats/widgets/stats.go#widgets/stats/10]{meta='title="admin/widgets/stats.go"'}

::include[../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/11]{meta='preview="A stat card labelled Returns showing 4, with Last 30 days under the figure."'}

::include[../../go/examples/shop/docs/widgets/stats/widgets/stats.go#widgets/stats/11]{meta='title="admin/widgets/stats.go"'}

::include[../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/description-values]

::include[../../go/examples/shop/docs/widgets/stats/widgets/stats.go#widgets/stats/description-values]{meta='title="admin/widgets/stats.go"'}

::include[../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/13]{meta='preview="A stat card labelled Returns showing 4, with Up from 1 under the figure."'}

::include[../../go/examples/shop/docs/widgets/stats/widgets/stats.go#widgets/stats/13]{meta='title="admin/widgets/stats.go"'}

## Calculate totals and averages [#numeric-aggregates]

Set the label and comparison before running the aggregate. Format the returned stat.

::include[../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/5]

::include[../../go/examples/shop/docs/widgets/stats/widgets/stats.go#widgets/stats/5]{meta='title="admin/widgets/stats.go"'}

::include[../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/7]

::include[../../go/examples/shop/docs/widgets/stats/widgets/stats.go#widgets/stats/7]{meta='title="admin/widgets/stats.go"'}

::include[../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/6]

::include[../../go/examples/shop/docs/widgets/stats/widgets/stats.go#widgets/stats/6]{meta='title="admin/widgets/stats.go"'}

With no records, sums return zero. Other numeric aggregates show a dash. Decimal averages round ties away from zero at the sum's scale. At two decimal places, `10.00` and `10.25` average to `10.13`.

## Compare periods [#ranges]

A zero or missing baseline hides the percentage change.

::include[../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/8]

::include[../../go/examples/shop/docs/widgets/stats/widgets/stats.go#widgets/stats/8]{meta='title="admin/widgets/stats.go"'}

Offer :rust[`StatRange::days`, `StatRange::MonthToDate` and `StatRange::YearToDate`]:go[`schema.StatRangeDays`, `schema.StatRangeMonthToDate` and `schema.StatRangeYearToDate`]. Ranges require a comparison and must include its day count. Month and year comparisons start at midnight UTC and cover the same stretch of the preceding month or year.

::include[../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/ranges]

::include[../../go/examples/shop/docs/widgets/stats/widgets/stats.go#widgets/stats/ranges]{meta='title="admin/widgets/stats.go"'}

The selection (`shop-overview[range]=mtd`) reloads this widget alone. Stats share it and ignore unsupported ranges.

### Show the trend

A [trend](charts.md#trends) supplies one point per day. By default a compared stat's line follows the direction of change.

::include[../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/12]

::include[../../go/examples/shop/docs/widgets/stats/widgets/stats.go#widgets/stats/12]{meta='title="admin/widgets/stats.go"'}

::include[../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/1]{meta='title="src/admin/widgets/shop_overview.rs"'}

::include[../../go/examples/shop/docs/widgets/stats/widgets/shop_overview.go#widgets/stats/1]{meta='title="admin/widgets/shop_overview.go"'}

## Track a goal or limit [#targets]

The bar stops at the target while the figure keeps its actual value.

::include[../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/targets]

::include[../../go/examples/shop/docs/widgets/stats/widgets/stats.go#widgets/stats/targets]{meta='title="admin/widgets/stats.go"'}

For a limit, the preset warns at 75% and signals danger at 100%.

::include[../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/target-colors]{meta='preview="A stat card labelled Shelves in use showing 88 of 100 above a nearly full bar."'}

::include[../../go/examples/shop/docs/widgets/stats/widgets/stats.go#widgets/stats/target-colors]{meta='title="admin/widgets/stats.go"'}

## Open the matching records

Use a fixed link or build one with :rust[`ListUrl`]:go[`widgets.NewListURL`]. Choose :rust[`tab`, `filter` or `filter_named`]:go[`Tab`, `Filter` or `FilterNamed`] for a tab, column filter or named filter.

::include[../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/14]{meta='preview="A Pending stat card showing 12 and linking to the pending orders list."'}

::include[../../go/examples/shop/docs/widgets/stats/widgets/pending.go#widgets/stats/14]{meta='title="admin/widgets/pending.go"'}

::include[../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/15]

::include[../../go/examples/shop/docs/widgets/stats/widgets/stats.go#widgets/stats/15]{meta='title="admin/widgets/stats.go"'}

### Offer a first order

Zero counts as content. With no cards, give :rust[`EmptyState::new`]:go[`widgets.NewEmptyState`] a heading and add :rust[`description`, `icon` and `action`]:go[`Description`, `Icon` and `Action`].

::include[../../rust/examples/shop/docs/widgets/src/stats.rs#widgets/stats/3]{meta='title="src/admin/widgets/customer_spend.rs"'}

::include[../../go/examples/shop/docs/widgets/stats/widgets/customer_spend.go#widgets/stats/3]{meta='title="admin/widgets/customer_spend.go"'}
