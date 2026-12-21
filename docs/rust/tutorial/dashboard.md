---
title: Build the shop's dashboard
description: Summarize scoped sales with comparison statistics, daily trends, weekly revenue and recent orders by status.
type: tutorial
related:
  - widgets/dashboards
  - widgets/stats
  - widgets/charts
  - test-and-deploy/test-resources
prerequisites:
  - tutorial/view-page
---

Fill Shop's home page with four figures and two charts. Olivia compares the last 30 days with the 30 before them, and Sam sees how many recent orders still wait to ship.

![Shop's dashboard with four daily trends, weekly revenue and orders by status.](../../../art/dashboard-light.webp)

## Before you start

Finish [Show an order](view-page.md). Use the seeded sales and the `ShopDashboard` that you registered at setup.

## The overview compares two periods

Declare `pub mod widgets;` in `src/admin/mod.rs`. Build `ShopOverview` as a [stats widget](../../widgets/stats.md). Its `content` method scopes each query through the widget context before it adds anything up.

::include[../../../rust/examples/shop/src/admin/widgets/shop_overview.rs#tutorial/dashboard/1]{meta='title="src/admin/widgets/shop_overview.rs"'}

The `paid` query holds every status but **Cancelled**, and **Revenue**, **New orders** and **Average order** read it. **New customers** counts customers by creation time, whether or not they ordered. Each figure and each trend starts from its query and ends in its aggregate, `sum`, `count` or `avg`, which runs it.

In `src/admin/widgets/mod.rs`, declare `mod shop_overview;` and `pub use shop_overview::ShopOverview;`. Register the overview with `eager`, so that it comes with the dashboard's first response.

::include[../../../rust/examples/shop/docs/tutorial/src/dashboard.rs#tutorial/dashboard/2]{meta='title="src/admin/dashboard.rs"'}

Visit `/admin`. Each figure compares the last 30 days with the 30 days before them. The `daily` helper turns each day's aggregate into one point of the line under the figure.

## Revenue appears in weekly buckets

In `RevenuePerWeek`, start a trend with `Trend::of` over the placement time, bucket it with `Interval::Week` and end it with `sum` over the order total. Apply the overview's cancellation rule.

::include[../../../rust/examples/shop/src/admin/widgets/revenue_per_week.rs#tutorial/dashboard/3]{meta='title="src/admin/widgets/revenue_per_week.rs"'}

Declare `mod revenue_per_week;` and re-export `RevenuePerWeek` in the widgets module. Register it after the overview in `ShopDashboard::widgets`.

::include[../../../rust/examples/shop/docs/tutorial/src/dashboard.rs#tutorial/dashboard/4]{meta='title="src/admin/dashboard.rs"'}

Scroll to **Revenue per week**. The [area chart](../../widgets/charts.md) asks for its data when it comes into view. It covers 16 weeks and labels the vertical axis in whole US dollars.

## Recent orders appear by status

Partition the orders placed in the last 30 days by `Order::status`. `OrderStatus` has options, so the [partition](../../widgets/charts.md#partitions) has a slice for each status, in the enum's order and with its label, and `count` reads them all in one query. A status that no recent order holds is a slice of `0`. This chart includes cancellations.

::include[../../../rust/examples/shop/src/admin/widgets/orders_by_status.rs#tutorial/dashboard/5]{meta='title="src/admin/widgets/orders_by_status.rs"'}

Declare `mod orders_by_status;` and export `OrdersByStatus`. Complete `ShopDashboard` with both charts after the eager overview.

::include[../../../rust/examples/shop/src/admin/dashboard.rs#tutorial/dashboard/6]{meta='title="src/admin/dashboard.rs"'}

Ship a recent pending order and reopen `/admin`. In **Orders by status**, the **Pending** slice falls by one and the **Shipped** slice rises by one. Revenue stays the same, since a shipped order still counts.

Both roles see the same figures, because both read the same customers and orders. Each chart loads on its own, which defers its query until the team scrolls to it. As the order history grows, [check each widget's query cost](../../test-and-deploy/performance.md#where-the-time-goes).

## What you built

- Four scoped figures with 30-day comparisons and daily trends.
- A weekly revenue chart that leaves out cancellations.
- A breakdown of every recent order by status, in one query.

## Next

[Test the shop](tests.md)
