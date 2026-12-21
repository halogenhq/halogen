---
title: Build the shop's dashboard
description: Compare sales and signups across two months of data, chart weekly revenue and track recent orders by status.
type: tutorial
related:
  - widgets/dashboards
  - widgets/stats
  - widgets/charts
  - tutorial/tests
prerequisites:
  - tutorial/view-page
---

Fill Shop's home page with four figures and two charts. Olivia compares the last 30 days with the 30 before them, and Sam sees how many recent orders still wait to ship.

![Shop's dashboard with four statistics, daily trends, weekly revenue and orders by status.](../../../art/dashboard-light.webp)

## Before you start

Finish [Show an order](view-page.md). Keep `ShopDashboard` registered in `Panel`. Create `admin/widgets` for the three widgets, each in package `widgets`.

## The overview compares two periods

Build `ShopOverview` as a [stats overview](../../widgets/stats.md). Its `Content` method scopes the order and customer queries through the widget context before it adds anything up.

::include[../../../go/examples/shop/admin/widgets/shop_overview.go#tutorial/dashboard/1]{meta='title="admin/widgets/shop_overview.go"'}

The `paid` query holds every status but **Cancelled**, and **Revenue**, **New orders** and **Average order** read it. **New customers** counts customers by creation time, whether or not they ordered. Each figure starts from `widgets.NewStatAggregate` over its query and ends in its aggregate, `Sum`, `Count` or `Avg`, which runs it. The `lastMonth` helper starts each trend over the last 30 days.

Replace the imports and the function in `admin/dashboard.go`. The alias `halogenwidgets` tells the framework's builders from your widgets. `Eager` sends the overview with the dashboard's first response.

::include[../../../go/examples/shop/docs/tutorial/dashboard/overview/dashboard.go#tutorial/dashboard/2]{meta='title="admin/dashboard.go"'}

Visit `/admin`. Each figure compares the last 30 days with the 30 days before them. The `points` helper turns each day's aggregate into one point of the line under the figure.

## Revenue appears in weekly buckets

In `RevenuePerWeek`, start a trend with `widgets.NewTrend` over the placement time, bucket it with `schema.IntervalWeek` and end it with `Sum` over the order total. Apply the overview's cancellation rule.

::include[../../../go/examples/shop/admin/widgets/revenue_per_week.go#tutorial/dashboard/3]{meta='title="admin/widgets/revenue_per_week.go"'}

Register it after the overview in `ShopDashboard`.

::include[../../../go/examples/shop/docs/tutorial/dashboard/revenue/dashboard.go#tutorial/dashboard/4]{meta='title="admin/dashboard.go"'}

Scroll to **Revenue per week**. The [area chart](../../widgets/charts.md) asks for its data when it comes into view. It covers 16 weeks and labels the vertical axis in whole US dollars.

## Recent orders appear by status

Partition the orders placed in the last 30 days by their status. `widgets.NewValuesPartition` with `EnumOptions(models.OrderStatuses...)` makes the [partition](../../widgets/charts.md#partitions) a slice for each status, in that order and with its label, and `Count` reads them all in one query. A status that no recent order holds is a slice of `0`. This chart includes cancellations.

::include[../../../go/examples/shop/admin/widgets/orders_by_status.go#tutorial/dashboard/5]{meta='title="admin/widgets/orders_by_status.go"'}

Complete `ShopDashboard` with both charts after the eager overview.

::include[../../../go/examples/shop/admin/dashboard.go#tutorial/dashboard/6]{meta='title="admin/dashboard.go"'}

Ship a recent pending order and reopen `/admin`. In **Orders by status**, the **Pending** slice falls by one and the **Shipped** slice rises by one. Revenue stays the same, since a shipped order still counts.

Both roles see the same figures, because both read the same customers and orders. Each chart loads on its own, which defers its query until the team scrolls to it. As the order history grows, [check each widget's query cost](../../test-and-deploy/performance.md#where-the-time-goes).

## What you built

- Four scoped figures with 30-day comparisons and daily trends.
- A weekly revenue chart that leaves out cancellations.
- A breakdown of every recent order by status, in one query.

## Next

[Test the shop](tests.md)
