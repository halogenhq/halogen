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

Put a sales overview on the panel's home page and give admins a separate reports dashboard. [Define the widgets](write-a-widget.md) first, so the dashboards can register them by type.

## Set the home page

A dashboard is two impls on one unit struct. Its `PanelPage` gives the user, the slug, the title and the sidebar item, as a custom page's does, and its `Dashboard` gives the widgets, the filters and the header actions. The home dashboard's `SLUG` is empty. In `Dashboard::widgets`, load `ShopOverview` eagerly, then add the weekly revenue and order status charts in that order.

::include[../../../rust/examples/shop/src/admin/dashboard.rs#widgets/dashboards/1]{meta='title="src/admin/dashboard.rs"'}

Replace the installer's home registration with `dashboard::<ShopDashboard>()`. The logo, the **Dashboard** item and the home links lead to `/admin`, or to the current tenant's panel path. The heading is the panel's own **Dashboard**, translated, unless the `PanelPage` returns a `title` of its own.

`add` keeps a widget's defaults, and `add_with` configures one placement. Registering the same widget twice panics while the panel is built.

## Arrange the grid

The default grid fits two columns once each has at least 14 rem. Stats overviews and tables span the grid. Charts and custom widgets take one column, or the whole row where no other widget shares it.

Import `Columns`, `ContainerSize` and `Responsive` from `halogen::widgets`. This method on the dashboard switches from one column to three at `Xl3`.

::include[../../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/2]

The dashboard's container sets the breakpoint. Adjust single registrations with `column_span`, `column_span_full` or `visible_from`.

## Add an authorized reports page

Register `ReportsDashboard` beside the home dashboard. Its `PanelPage` gives admins **Reports** at `/admin/reports`, with the chart icon, third in the Sales group. Its `Dashboard` reuses both charts.

::include[../../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/3]{meta='title="src/admin/reports.rs"'}

`title` returns a `Label`, words or a [catalog key](../panels/languages.md#label-your-own-fields-from-a-catalog), which the heading and the sidebar item show. `navigation_label` gives the item other words, `navigation_group` returns the label of its group, and `NAVIGATION_PARENT_ITEM` and `NAVIGATION_ACTIVE_ICON` shape it as a [page's item](../panels/navigation.md#nest-an-item-under-another) does.

Without `authorize`, every user of the panel opens the dashboard. A denial removes its sidebar and palette entries and answers `403` on a direct visit. To leave out the sidebar item alone, set `SHOULD_REGISTER_NAVIGATION = false` on the `PanelPage`.

To move Reports into an [Insights cluster](../panels/clusters.md), set `CLUSTER` on its `PanelPage` to `Some(ClusterInfo::of::<InsightsCluster>())` and leave out `navigation_group`. The cluster supplies the group, the sub-navigation and the breadcrumb, and the path becomes `/admin/insights/reports`. The home dashboard can't join a cluster.

## Filter the widgets

Define `ReportFilters` once for the dashboard and its widgets. Both dates and the category are optional. `days()` defaults to the 30 days that end today, and keeps the start no later than the end.

::include[../../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/4]{meta='title="src/admin/reports.rs"'}

This variant of Reports shows how the types fit together. It declares the filters, two widgets and a two-column filter form, and both widgets return empty line charts. Keep the earlier `authorize` if reports stay private.

::include[../../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/5]{meta='title="src/admin/reports.rs"'}

For a populated revenue chart, this `DailyRevenue` reads the dates through `context.filters()`, leaves out cancelled orders and plots the daily totals as bars. Share the dashboard's `ReportFilters` type across modules. The chosen category is there for the stock query.

::include[../../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/6]{meta='title="src/admin/widgets/daily_revenue.rs"'}

The URL carries the values, as `filters[from]=2026-11-01`. Invalid values show their fields' errors, and the widgets read the defaults. The category's options follow the related resource's policy and scope.

The boot check refuses `unique` rules, live server callbacks, server form actions, cyclic conditions and relationships without a registered resource among the filters. A dashboard without filters takes `Filters = ()`.

`SHOULD_PERSIST_FILTERS = true` remembers the values for each user and tenant, and the panel's links to the dashboard carry them. Values in the URL win, and clearing the form or logging out forgets them. `HAS_FILTERS_IN_MODAL = true` moves the form behind a **Filters** button that counts the active filters.

## Add header actions

This version of Reports has no widgets. It registers `CancelUnpaidOrders` and implements `PageAction<ReportsDashboard>` in the same file. Once an admin confirms, the handler cancels the pending orders older than seven days and reports how many.

::include[../../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/7]{meta='title="src/admin/reports.rs"'}

The handler queries every order. On a scoped panel, apply your [resource scope](../resources/scoping.md) before the update. An existing dashboard adds the action to its `header_actions` builder.

::include[../../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/8]{meta='title="src/admin/reports.rs"'}

A request to `/admin/reports/actions/{action}` checks the dashboard's and the action's abilities. The boot check refuses empty labels and duplicate key bindings.

## Choose another home destination

To open the orders list at home, leave out the empty-slug dashboard. On the panel that registers `OrderResource`, resolve its Index URL in `home_url_with`.

::include[../../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/9]{meta='title="src/admin/mod.rs"'}

The closure receives the user, and the typed URL follows the tenant. `home_url` takes a fixed destination. Without either setting or a home dashboard, the panel shows links to the pages the user may open.

## Troubleshooting

### Missing title

```text
the panel at `/admin` can't boot:
- ReportsDashboard is at `reports` and has no title, which its page and sidebar item show: give it a `title`
```

Return a `title` from the `PanelPage` of every dashboard whose slug isn't empty.

### Conflicting home destinations

```text
- it has a home dashboard and a `home_url`, which both claim the panel's own path: give the dashboard a slug, or drop the `home_url`
```

Give the dashboard a slug to keep the home URL, or drop the URL.

### The home dashboard in a cluster

```text
- ShopDashboard is the home dashboard and joins the cluster `Insights`, but the home dashboard lives at the panel's own path: give it a slug or leave the cluster
```

Keep the home dashboard out of the cluster. A dashboard in a cluster needs a slug of its own.

### Resource placement on a dashboard

```text
- ReportsDashboard's widget `daily-revenue` is placed on a resource's page with `on`, but a dashboard shows each of its widgets: leave `on` to a resource's header and footer widgets
```

Keep `on` for [resource widgets](../resources/widgets.md). A dashboard shows every widget it registers, as each one's visibility allows.

A widget whose filters type differs from the dashboard's doesn't compile. Use the dashboard's type even in a widget that ignores the filters.

## See also

- How-to: [Group resources in a cluster](../panels/clusters.md)
- How-to: [Add widgets to resource pages](../resources/widgets.md)
- How-to: [Build a page from fields, tables and widgets](../pages/schema-pages.md)
- Testing: [Test pages, dashboards and widgets](../testing/pages-and-widgets.md)
