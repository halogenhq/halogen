---
title: "Tutorial: shipping and the dashboard"
description: Ship one order or a selection, compare monthly sales and chart how many recent orders still need packing.
type: tutorial
related:
  - getting-started/tutorial-orders
  - getting-started/tutorial-ship
  - actions/bulk-actions
  - widgets/dashboards
---

Start with [the order page](tutorial-orders.md#view-page). Give Sam a **Mark as shipped** button and a way to check how many orders still need work.

![Shop’s orders list with shipping actions and status tabs.](../../art/orders-light.webp)

## One order leaves the warehouse

Both team members can ship pending and processing orders. The [action](../actions/index.md#write-an-action) checks the current status when the request arrives, even if the list still shows **Pending**.

:rust[Replace `OrderPolicy` in `src/models/order.rs`. Merge the imports and use the local `Order`.]:go[Add `ShipOrder` beside the other abilities in `policies/policies.go`.]

::include[../../rust/examples/shop/docs/getting-started/src/tutorial_actions.rs#getting-started/tutorial-actions/1]{meta='title="src/models/order.rs"'}

::include[../../go/examples/shop/policies/policies.go#getting-started/tutorial-actions/1]{meta='title="policies/policies.go"'}

:::rust
Declare `pub mod actions;` in `src/admin/mod.rs`. In `src/admin/actions/mod.rs` declare `mod mark_as_shipped;` and `pub use mark_as_shipped::MarkAsShipped;`.
:::

The handler writes the status and shipment time together. Use :rust[`optimistic`]:go[`Optimistic`] to [patch the displayed status](../actions/results.md#optimistic) while the request runs. A refusal restores the row.

::include[../../rust/examples/shop/docs/getting-started/src/tutorial_actions.rs#getting-started/tutorial-actions/2]{meta='title="src/admin/actions/mark_as_shipped.rs"'}

::include[../../go/examples/shop/docs/getting-started/tutorial/admin/mark_as_shipped.go#getting-started/tutorial-actions/2]{meta='title="admin/mark_as_shipped.go"'}

:rust[Import `MarkAsShipped` from `crate::admin::actions` in the orders resource. Replace `record_actions`.]:go[In `Orders` replace the `RecordActions` call. Keep the infolist, relation manager and `Orders()` registration in `Panel`.] Put shipping beside the menu so the team can still open **View**.

::include[../../rust/examples/shop/src/admin/resources/orders.rs#getting-started/tutorial-actions/3]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/getting-started/tutorial/admin/order_pages.go#getting-started/tutorial-actions/3]{meta='title="admin/order_pages.go"'}

:go[Run `go test ./admin`. ]Choose **Mark as shipped** on a pending row. Check that the toast names the order. Find that number under **Shipped** and check the shipment time on **View**.

## A selection can include delivered orders

:rust[Replace the action file with both implementations.]:go[Add the bulk action to the same file.] Use the same shipping rule for each selected record. Clear the selection on completion with :rust[`deselect_records_after_completion`]:go[`DeselectRecordsAfterCompletion`].

::include[../../rust/examples/shop/docs/getting-started/src/tutorial_actions.rs#getting-started/tutorial-actions/4]{meta='title="src/admin/actions/mark_as_shipped.rs"'}

::include[../../go/examples/shop/docs/getting-started/tutorial/admin/mark_as_shipped.go#getting-started/tutorial-actions/4]{meta='title="admin/mark_as_shipped.go"'}

:::rust
Re-export `MarkSelectedAsShipped` beside `MarkAsShipped`. Import it in the orders resource and bring `BulkActions` and `DeleteBulkAction` into scope from `halogen::action`. Add `toolbar_actions` beside `record_actions`.
:::

:::go
In `Orders` insert the toolbar registration before `return orders`.
:::

::include[../../rust/examples/shop/src/admin/resources/orders.rs#getting-started/tutorial-actions/5]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/getting-started/tutorial/admin/order_pages.go#getting-started/tutorial-actions/5]{meta='title="admin/order_pages.go"'}

Under **All**, select a pending order and a delivered one. Run **Mark as shipped**. Check that the selection clears and the toast reports one success and one skip. The delivered order keeps its status.

## The dashboard [#dashboard]

![Shop’s dashboard with four figures, weekly revenue and orders by status.](../../art/dashboard-light.webp)

### Sales over two 30-day periods

:rust[Declare `pub mod widgets;` in `src/admin/mod.rs`. ]Build a [stats overview](../widgets/stats.md) from orders and customers. Scope both queries to the viewer before computing the figures.

::include[../../rust/examples/shop/src/admin/widgets/shop_overview.rs#getting-started/tutorial-actions/dashboard-1]{meta='title="src/admin/widgets/shop_overview.rs"'}

::include[../../go/examples/shop/admin/widgets/shop_overview.go#getting-started/tutorial-actions/dashboard-1]{meta='title="admin/widgets/shop_overview.go"'}

Exclude cancellations from revenue, order count and average order. Count customers by signup date, including those who haven't ordered.

:rust[In `src/admin/widgets/mod.rs` declare `mod shop_overview;` and `pub use shop_overview::ShopOverview;`. Use `eager`]:go[Replace the imports and function in `admin/dashboard.go`. Use `Eager`] to send the overview with the dashboard's first response.

::include[../../rust/examples/shop/docs/getting-started/src/tutorial_actions.rs#getting-started/tutorial-actions/dashboard-2]{meta='title="src/admin/dashboard.rs"'}

::include[../../go/examples/shop/docs/getting-started/tutorial-actions/dashboard/overview/dashboard.go#getting-started/tutorial-actions/dashboard-2]{meta='title="admin/dashboard.go"'}

Visit `/admin`. Compare the last 30 days with the preceding 30. Each point on a trend line represents one day.

### Revenue by week

Group orders by the week they were placed. Sum their totals using the same cancellation rule as the overview.

::include[../../rust/examples/shop/src/admin/widgets/revenue_per_week.rs#getting-started/tutorial-actions/dashboard-3]{meta='title="src/admin/widgets/revenue_per_week.rs"'}

::include[../../go/examples/shop/admin/widgets/revenue_per_week.go#getting-started/tutorial-actions/dashboard-3]{meta='title="admin/widgets/revenue_per_week.go"'}

:rust[Declare `mod revenue_per_week;` and re-export `RevenuePerWeek` in the widgets module. ]Place the chart after the overview.

::include[../../rust/examples/shop/docs/getting-started/src/tutorial_actions.rs#getting-started/tutorial-actions/dashboard-4]{meta='title="src/admin/dashboard.rs"'}

::include[../../go/examples/shop/docs/getting-started/tutorial-actions/dashboard/revenue/dashboard.go#getting-started/tutorial-actions/dashboard-4]{meta='title="admin/dashboard.go"'}

Scroll to **Revenue per week**. The [area chart](../widgets/charts.md) loads when it comes into view. It covers 16 weeks and labels the vertical axis in dollars.

### Orders by status

Count orders placed in the last 30 days, including cancellations. The [partition](../widgets/charts.md#partitions) follows the status options in order and gives a status with no orders a count of zero.

::include[../../rust/examples/shop/src/admin/widgets/orders_by_status.rs#getting-started/tutorial-actions/dashboard-5]{meta='title="src/admin/widgets/orders_by_status.rs"'}

::include[../../go/examples/shop/admin/widgets/orders_by_status.go#getting-started/tutorial-actions/dashboard-5]{meta='title="admin/widgets/orders_by_status.go"'}

:rust[Declare `mod orders_by_status;` and export `OrdersByStatus`. ]Complete `ShopDashboard` with both charts.

::include[../../rust/examples/shop/src/admin/dashboard.rs#getting-started/tutorial-actions/dashboard-6]{meta='title="src/admin/dashboard.rs"'}

::include[../../go/examples/shop/admin/dashboard.go#getting-started/tutorial-actions/dashboard-6]{meta='title="admin/dashboard.go"'}

Ship a recent pending order and reopen `/admin`. **Pending** falls by one and **Shipped** rises by one. Revenue stays the same because both statuses count toward sales.

**Next** · [Test and ship the application](tutorial-ship.md).
