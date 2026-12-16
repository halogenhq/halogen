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

Turn the empty dashboard into a sales report. Olivia can check revenue against the preceding 30 days and Sam can see how many recent orders await shipment.

![Shop's dashboard with four statistics, daily trends, weekly revenue and orders by status.](../../../art/dashboard-light.webp)

## Before you start

Finish [Show an order](view-page.md). Keep `ShopDashboard` registered in `Panel`. Create `admin/widgets` for the three widgets, each in package `widgets`.

## The overview compares two periods

Start with the [stats overview](../widgets/stats.md). Scope the order and customer queries through the widget context. Exclude cancelled orders from revenue, order count and average order value. Count signups independently of purchases.

::include[../../../go/examples/shop/admin/widgets/shop_overview.go#tutorial/dashboard/1]{meta='title="admin/widgets/shop_overview.go"'}

Replace the imports and function in `admin/dashboard.go`. The alias `halogenwidgets` distinguishes the framework's builders from your widgets.

::include[../../../go/examples/shop/docs/tutorial/dashboard/overview/dashboard.go#tutorial/dashboard/2]{meta='title="admin/dashboard.go"'}

Open `/admin`. The [dashboard](../widgets/dashboards.md) includes the eager overview in the first response. Each figure compares the last 30 days with the preceding 30. Each sparkline has a point per day.

## Revenue appears in weekly buckets

Use the same order scope and cancellation rule. Sum the stored totals by placement week and format the vertical axis in whole dollars.

::include[../../../go/examples/shop/admin/widgets/revenue_per_week.go#tutorial/dashboard/3]{meta='title="admin/widgets/revenue_per_week.go"'}

Replace the dashboard declaration with this version.

::include[../../../go/examples/shop/docs/tutorial/dashboard/revenue/dashboard.go#tutorial/dashboard/4]{meta='title="admin/dashboard.go"'}

Scroll to **Revenue per week**. The [area chart](../widgets/charts.md) requests its data when it comes into view and shows 16 weeks of revenue.

## Recent orders appear by status

For the packing team, count orders placed in the last 30 days. Include Cancelled so every order in the period has a place in the chart.

::include[../../../go/examples/shop/admin/widgets/orders_by_status.go#tutorial/dashboard/5]{meta='title="admin/widgets/orders_by_status.go"'}

Complete the dashboard by registering both charts after the overview.

::include[../../../go/examples/shop/admin/dashboard.go#tutorial/dashboard/6]{meta='title="admin/dashboard.go"'}

Reload `/admin` and check **Orders by status**. Ship a recent pending order and revisit the dashboard. Pending should fall by one and Shipped should rise by one. The order still contributes the same amount to revenue.

Both roles see the same totals because both can read the same orders and customers. Each chart loads separately. Deferring its query changes when it runs, so [check its cost](../concepts/performance.md) as the order history grows.

## What you built

- Four statistics with comparisons and daily trends.
- Weekly revenue excluding cancelled orders.
- A status breakdown that includes cancellations.

## Next

[Test the shop](tests.md)
