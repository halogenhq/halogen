---
title: Actions and the Dashboard
description: Add a button that ships orders and a dashboard with the sales.
type: tutorial
related:
  - tutorial/customers-and-orders
  - tutorial/testing-and-shipping
  - actions/bulk-actions
  - widgets/dashboards
---

## Introduction

In the [last chapter](customers-and-orders.md) you gave each order a page. To ship one, Sam still has to open the form, choose a status and fill in the date. In this chapter you turn that into one click, and give Olivia a dashboard with her sales.

## Shipping one order

An [action](../actions/index.md) is a button that runs your code. Yours ships an order from its row in the list.

### Deciding who may ship

Anyone on the team may ship an order, as long as it is still open. Add this rule to :rust[`OrderPolicy`, beside the methods it has]:go[your policies]:

::include[../../rust/examples/shop/docs/getting-started/src/tutorial_actions.rs#getting-started/tutorial-actions/1]{meta='title="src/models/order.rs"'}

::include[../../go/examples/shop/policies/policies.go#getting-started/tutorial-actions/1]{meta='title="policies/policies.go"'}

Halogen asks the rule when it draws the list, and again when someone clicks. If Olivia has just shipped the same order, Sam's click is refused, even though his list still says **Pending**.

### Writing the action

The action sets the status and the shipping date together, and then shows a message:

::include[../../rust/examples/shop/docs/getting-started/src/tutorial_actions.rs#getting-started/tutorial-actions/2]{meta='title="src/admin/actions/mark_as_shipped.rs"'}

::include[../../go/examples/shop/docs/getting-started/tutorial/admin/mark_as_shipped.go#getting-started/tutorial-actions/2]{meta='title="admin/mark_as_shipped.go"'}

The :rust[`optimistic`]:go[`Optimistic`] method changes the status on the screen at once, before the server answers. If the action is refused, the row goes back to what it was. You may read more in [Results and Undo](../actions/results-and-undo.md).

:::rust
Declare `mod mark_as_shipped;` and `pub use mark_as_shipped::MarkAsShipped;` in `src/admin/actions/mod.rs`, and add `pub mod actions;` to `src/admin/mod.rs`. Then import `MarkAsShipped` from `crate::admin::actions` in `src/admin/resources/orders.rs`.
:::

### Adding it to the list

:::rust
Replace the `record_actions` method of your order resource. The action goes beside the menu, so it takes one click:
:::

:::go
Replace the `RecordActions` call in `Orders`. The action goes beside the menu, so it takes one click:
:::

::include[../../rust/examples/shop/src/admin/resources/orders.rs#getting-started/tutorial-actions/3]{meta='title="src/admin/resources/orders.rs" preview="An orders list where each row has a truck button that ships it, beside its menu."'}

::include[../../go/examples/shop/docs/getting-started/tutorial/admin/order_pages.go#getting-started/tutorial-actions/3]{meta='title="admin/order_pages.go"'}

Open **Orders** and ship a pending one. The message names the order, and you find it under **Shipped** with its shipping date filled in. Orders that have left the warehouse don't have the button.

## Shipping several orders

On a busy morning Sam wants to select twenty orders and ship them together. A [bulk action](../actions/bulk-actions.md) works on a selection. It checks the same rule for each order, ships those that pass and skips the rest:

::include[../../rust/examples/shop/docs/getting-started/src/tutorial_actions.rs#getting-started/tutorial-actions/4]{meta='title="src/admin/actions/mark_as_shipped.rs"'}

::include[../../go/examples/shop/docs/getting-started/tutorial/admin/mark_as_shipped.go#getting-started/tutorial-actions/4]{meta='title="admin/mark_as_shipped.go"'}

:::rust
This is the whole file, so it replaces the one above. Export `MarkSelectedAsShipped` beside `MarkAsShipped`. Then add the `toolbar_actions` method to your order resource. Import `MarkSelectedAsShipped` there too, with `BulkActions` and `DeleteBulkAction` from `halogen::action`:
:::

:::go
Add it to the file above. Then register it in `Orders`, before `return orders`:
:::

::include[../../rust/examples/shop/src/admin/resources/orders.rs#getting-started/tutorial-actions/5]{meta='title="src/admin/resources/orders.rs" preview="An orders list with one row selected, and a toolbar offering Mark as shipped and Delete."'}

::include[../../go/examples/shop/docs/getting-started/tutorial/admin/order_pages.go#getting-started/tutorial-actions/5]{meta='title="admin/order_pages.go"'}

Go to **All** and select one pending order and one that is already delivered. Choose **Mark as shipped**. The message says that one order was shipped and one was skipped, and the delivered order hasn't changed.

The :rust[`deselect_records_after_completion`]:go[`DeselectRecordsAfterCompletion`] method clears the selection when the action is done.

## The dashboard [#dashboard]

Olivia wants to see how the store is doing without opening a single order. At the end of this section, her home page looks like this:

![Shop's dashboard, with four figures, the revenue of each week and the orders by status.](../../art/dashboard-light.webp)

Each block on the dashboard is a [widget](../widgets/index.md). You will write three.

### Showing the key figures

The first one is a row of [stats](../widgets/stats.md): revenue, orders, new customers and the average order. Each compares the last 30 days with the 30 days before them:

::include[../../rust/examples/shop/src/admin/widgets/shop_overview.rs#getting-started/tutorial-actions/dashboard-1]{meta='title="src/admin/widgets/shop_overview.rs"'}

::include[../../go/examples/shop/admin/widgets/shop_overview.go#getting-started/tutorial-actions/dashboard-1]{meta='title="admin/widgets/shop_overview.go"'}

A cancelled order brings in no money, so the widget leaves those out. New customers count from the day they signed up, even if they haven't ordered yet. Every query starts from what the signed-in user may see.

:::rust
Declare `mod shop_overview;` and `pub use shop_overview::ShopOverview;` in `src/admin/widgets/mod.rs`, and add `pub mod widgets;` to `src/admin/mod.rs`. Then put the widget on the dashboard:
:::

:::go
Then put the widget on the dashboard:
:::

::include[../../rust/examples/shop/docs/getting-started/src/tutorial_actions.rs#getting-started/tutorial-actions/dashboard-2]{meta='title="src/admin/dashboard.rs"'}

::include[../../go/examples/shop/docs/getting-started/tutorial-actions/dashboard/overview/dashboard.go#getting-started/tutorial-actions/dashboard-2]{meta='title="admin/dashboard.go"'}

By default, a widget loads after the page. The :rust[`eager`]:go[`Eager`] method sends these figures with the page, because they are the first thing Olivia looks at.

### Drawing the revenue

The second widget is a [chart](../widgets/charts.md) of the revenue in dollars, over 16 weeks. It counts each order in the week it was placed, and leaves out the cancelled ones:

::include[../../rust/examples/shop/src/admin/widgets/revenue_per_week.rs#getting-started/tutorial-actions/dashboard-3]{meta='title="src/admin/widgets/revenue_per_week.rs"'}

::include[../../go/examples/shop/admin/widgets/revenue_per_week.go#getting-started/tutorial-actions/dashboard-3]{meta='title="admin/widgets/revenue_per_week.go"'}

:::rust
Declare and export it in the widgets module as before, and add it after the stats:
:::

:::go
Add it after the stats:
:::

::include[../../rust/examples/shop/docs/getting-started/src/tutorial_actions.rs#getting-started/tutorial-actions/dashboard-4]{meta='title="src/admin/dashboard.rs"'}

::include[../../go/examples/shop/docs/getting-started/tutorial-actions/dashboard/revenue/dashboard.go#getting-started/tutorial-actions/dashboard-4]{meta='title="admin/dashboard.go"'}

A chart loads its data when it scrolls into view, so it doesn't slow down the rest of the page.

### Counting the orders by status

The last widget shows how many orders of the last 30 days are in each status. This one counts the cancelled orders too, and a status without any orders shows a zero:

::include[../../rust/examples/shop/src/admin/widgets/orders_by_status.rs#getting-started/tutorial-actions/dashboard-5]{meta='title="src/admin/widgets/orders_by_status.rs"'}

::include[../../go/examples/shop/admin/widgets/orders_by_status.go#getting-started/tutorial-actions/dashboard-5]{meta='title="admin/widgets/orders_by_status.go"'}

:::rust
Declare and export it too. This is the finished dashboard:
:::

:::go
This is the finished dashboard:
:::

::include[../../rust/examples/shop/src/admin/dashboard.rs#getting-started/tutorial-actions/dashboard-6]{meta='title="src/admin/dashboard.rs"'}

::include[../../go/examples/shop/admin/dashboard.go#getting-started/tutorial-actions/dashboard-6]{meta='title="admin/dashboard.go"'}

Open `/admin`. Ship a pending order that was placed in the last 30 days and come back: **Pending** has one order less, and **Shipped** has one more. The revenue is the same, because a pending order already counted.

## Next steps

Shop does everything that Olivia and Sam asked for. In the last chapter, you [test it and ship it](testing-and-shipping.md).
