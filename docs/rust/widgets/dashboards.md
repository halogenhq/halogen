---
title: Build a dashboard
description: Register home and additional dashboards with shared filters, responsive grids and authorized header actions.
type: how-to
related:
  - widgets/write-a-widget
  - widgets/stats
  - widgets/charts
  - testing/pages-and-widgets
prerequisites:
  - widgets
filament: Dashboard
---

Put a sales overview on the panel's home page and give admins a separate reports dashboard. [Define the widgets](write-a-widget.md) first so the page can register them by type.

## Set the home page

Implement `PanelPage` with an empty `SLUG`. In `Dashboard::widgets`, load `ShopOverview` eagerly and add the weekly revenue and order status charts in that order.

::include[../../../rust/examples/shop/src/admin/dashboard.rs#widgets/dashboards/1]{meta='title="src/admin/dashboard.rs"'}

Replace the installer's home registration with `dashboard::<ShopDashboard>()`. The logo, **Dashboard** item and home links lead to `/admin` or the current tenant's panel path. Set `TITLE` to override the translated home heading.

`add` keeps the defaults. `add_with` configures one placement. Registering the same widget twice panics during panel construction.

## Arrange the grid

The default grid fits two columns when each has at least 14 rem. Stats overviews and tables span the grid. Charts and custom widgets take one column.

Import `Columns`, `ContainerSize` and `Responsive` from `halogen::widgets`. Add this method to the dashboard to switch from one column to three at `Xl3`.

::include[../../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/2]

The dashboard container determines the breakpoint. Adjust individual registrations with `column_span`, `column_span_full` or `visible_from`.

## Add an authorized reports page

Register `ReportsDashboard` beside the home dashboard. Its slug and title give admins **Reports** at `/admin/reports`. It reuses both charts in the Sales group.

::include[../../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/3]{meta='title="src/admin/reports.rs"'}

Without `authorize`, all panel users can open the dashboard. A denial removes its navigation and palette entries and returns `403` on a direct visit. To omit only the navigation item, set `SHOULD_REGISTER_NAVIGATION = false`.

To move Reports into an [Insights cluster](../panels/clusters.md), set `PanelPage::CLUSTER` to `Some(ClusterInfo::of::<InsightsCluster>())` and omit `NAVIGATION_GROUP`. The cluster supplies the group, sub-navigation and breadcrumb. The path becomes `/admin/insights/reports`. The home dashboard can't join a cluster.

## Filter the widgets

Define `ReportFilters` once for the dashboard and its widgets. Both dates and the category are optional. `days()` defaults to 30 days ending today and caps the start at the end date.

::include[../../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/4]{meta='title="src/admin/reports.rs"'}

This reports variant shows how the types fit together. It declares the inputs, two widgets and a two-column filter form. Both widget bodies return empty line charts. Keep the earlier `authorize` method if reports should stay private.

::include[../../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/5]{meta='title="src/admin/reports.rs"'}

For a populated revenue chart, use this `DailyRevenue` implementation. It reads the dates through `context.filters()`, excludes cancelled orders and plots daily totals as bars. Share the dashboard's `ReportFilters` type across modules. The category selection is available for the stock query.

::include[../../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/6]{meta='title="src/admin/widgets/daily_revenue.rs"'}

The URL carries values such as `filters[from]=2026-11-01`. Invalid values show field errors and widgets receive defaults. Category options follow the related resource's policy and scope.

Boot rejects unique checks, live server callbacks, server form actions, cyclic conditions and relationships without a registered resource. Use `Filters = ()` for unfiltered dashboards.

Set `SHOULD_PERSIST_FILTERS = true` to remember values per user and tenant. URL values win. Clearing the form or logging out forgets them. Set `HAS_FILTERS_IN_MODAL = true` for a **Filters** button with an active count.

## Add header actions

This version of Reports has no widgets. It registers `CancelUnpaidOrders` and implements `PageAction<ReportsDashboard>` in the same file. After an admin confirms, the handler cancels pending orders older than seven days and reports the count.

::include[../../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/7]{meta='title="src/admin/reports.rs"'}

The handler queries all orders. For a scoped panel, apply your [resource scope](../resources/scoping.md) before updating. If you already have a dashboard, add the action to its existing `header_actions` builder.

::include[../../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/8]{meta='title="src/admin/reports.rs"'}

Requests to `/admin/reports/actions/{action}` check the dashboard and action abilities. Boot rejects empty labels and duplicate key bindings.

## Choose another home destination

To open the orders list at home, omit the empty-slug dashboard. On the panel that registers `OrderResource`, resolve its Index URL in `home_url_with`.

::include[../../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/9]{meta='title="src/admin/mod.rs"'}

The closure receives the user and the typed URL follows the tenant. Use `home_url` for a fixed destination. Without either setting or a home dashboard, the panel shows links to accessible pages.

## Troubleshooting

### Missing title

```text
the panel at `/admin` can't boot:
- ReportsDashboard is at `reports` and has no title, which its page and sidebar item show: give it a `TITLE`
```

Give every dashboard with a nonempty slug a `TITLE`.

### Conflicting home destinations

```text
- it has a home dashboard and a `home_url`, which both claim the panel's own path: give the dashboard a slug, or drop the `home_url`
```

Give the dashboard a slug to keep the home URL, or remove the URL override.

### The home dashboard in a cluster

```text
- ShopDashboard is the home dashboard and joins the cluster `Insights`, but the home dashboard lives at the panel's own path: give it a slug or leave the cluster
```

Keep the home dashboard outside the cluster. A clustered dashboard needs its own slug.

### Resource placement on a dashboard

```text
- ReportsDashboard's widget `daily-revenue` is placed on a resource's page with `on`, but a dashboard shows each of its widgets: leave `on` to a resource's header and footer widgets
```

Reserve `on` for [resource widgets](../resources/widgets.md). A dashboard includes every widget it registers, subject to visibility.

A filter type mismatch fails compilation. Use the same type even for widgets that ignore the filters.

## See also

- How-to: [Group resources in a cluster](../panels/clusters.md)
- How-to: [Add widgets to resource pages](../resources/widgets.md)
- How-to: [Build a page from fields, tables and widgets](../pages/schema-pages.md)
- Testing: [Test pages, dashboards and widgets](../testing/pages-and-widgets.md)
