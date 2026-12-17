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

Put a sales overview on the panel's home page and give admins a separate reports dashboard. [Define the widgets](write-a-widget.md) first, so the dashboards can place them.

## Set the home page

Pass the shared filters type and an empty slug to `panels.NewDashboard`. Place each widget with `halogenwidgets.New`, load `ShopOverview` with the page through `Eager`, then add the weekly revenue and order status charts in that order.

::include[../../../go/examples/shop/admin/dashboard.go#widgets/dashboards/1]{meta='title="admin/dashboard.go"'}

Register the dashboard with the panel's `Dashboards(ShopDashboard())`. The logo, the **Dashboard** item and the home links lead to `/admin`, or to the current tenant's panel path. The heading is the panel's own **Dashboard**, translated, unless `Title` gives another.

Place each widget once. A duplicate stops the panel from booting:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's dashboard at "/reports": its widgets place the revenue-per-week widget twice: place it once
```

## Arrange the grid

The default grid fits two columns once each has at least 14 rem. Stats overviews and tables span the grid. Charts and custom widgets take one column, or the whole row where no other widget shares it. Set the maximum with `Columns`, or the counts by container size with `ResponsiveColumns`.

::include[../../../go/examples/shop/docs/widgets/dashboards/columns/dashboard.go#widgets/dashboards/2]{meta='title="admin/dashboard.go"'}

The dashboard's container sets the breakpoint. Adjust one placement with `ColumnSpan`, `ColumnSpanFull` or `ResponsiveColumnSpan`, and use `VisibleFrom` to show the widget only when its container is wide enough.

## Add an authorized reports page

Give the reports dashboard a slug and a title, and register it beside the home dashboard.

::include[../../../go/examples/shop/docs/widgets/dashboards/reports/reports.go#widgets/dashboards/3]{meta='title="admin/reports.go"'}

**Reports** opens at `/admin/reports`. `Title` takes words or a [catalog's label](../panels/languages.md#label-your-own-fields-from-a-catalog), which the heading and the sidebar item show. `NavigationLabel`, `NavigationIcon`, `NavigationGroup` and `NavigationSort` shape the sidebar item, and `WithoutNavigation` leaves it out and keeps the routes.

Without `VisibleFor`, every user of the panel opens the dashboard. A user who lacks its ability sees neither a sidebar item nor a palette entry, and a direct visit answers `403` with the denial's message. Header actions and filter options check the ability on every request.

To move Reports into an Insights [cluster](../panels/clusters.md), give it the cluster with its `Cluster` and leave out `NavigationGroup`. The cluster supplies the group, the sub-navigation and the breadcrumb, and the path becomes `/admin/insights/reports`. The home dashboard can't join a cluster.

## Filter the widgets

Define the shared values in the widgets' package as a struct with JSON names. For a relationship select, include the relationship's field beside its key.

::include[../../../go/examples/shop/docs/widgets/dashboards/filters/widgets/report_filters.go#widgets/dashboards/4]{meta='title="admin/widgets/report_filters.go"'}

Import that package in the dashboard, pass the struct as the filters type and build the form with `Filters`.

::include[../../../go/examples/shop/docs/widgets/dashboards/filters/admin/reports.go#widgets/dashboards/5]{meta='title="admin/reports.go"'}

A widget reads the validated values from `Filters` on its context.

::include[../../../go/examples/shop/docs/widgets/dashboards/filters/widgets/daily_revenue.go#widgets/dashboards/6]{meta='title="admin/widgets/daily_revenue.go"'}

The URL carries the values, as `filters[from]=2026-11-01`. Invalid values show their fields' errors, and the widgets read the defaults. The category's options follow the related resource's policy and scope, so a panel without a resource of the related model fails the boot:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's dashboard at "/reports": its category_id field relates to models.Category, which the panel has no resource of: add that model's resource, whose query scope and policy bound the records it offers and writes
```

The boot also refuses what a dashboard's filters can't do: the `Unique` rule, `AfterStateUpdated`, file uploads, form actions and expressions that read one another in a cycle. A dashboard without filters takes `struct{}` as its filters type.

`PersistFilters` remembers the values for each user and tenant, and the panel's links to the dashboard carry them. Values in the URL win, and clearing the form or logging out forgets them. `FiltersInModal` moves the form behind a **Filters** button that counts the active filters.

## Add header actions

A page action runs without a record. Once an admin confirms, this one cancels the pending orders older than seven days and reports how many.

::include[../../../go/examples/shop/docs/widgets/dashboards/actions/cancel_unpaid_orders.go#widgets/dashboards/7]{meta='title="admin/cancel_unpaid_orders.go"'}

The handler queries every order. On a scoped panel, apply your [resource scope](../resources/scoping.md) before the update. Register the action in the dashboard's `HeaderActions`.

::include[../../../go/examples/shop/docs/widgets/dashboards/actions/reports.go#widgets/dashboards/8]{meta='title="admin/reports.go"'}

A request to `/admin/reports/actions/{action}` checks the dashboard's ability and the action's `Authorize`. The boot refuses an action that isn't a page action, an action listed twice, an action without a label and clashing key bindings, as [Bind keys to actions](../actions/key-bindings.md#what-the-boot-check-refuses) describes.

## Choose another home destination

To open the orders list at home, leave out the empty-slug dashboard and set the home URL on the panel that registers the orders resource.

::include[../../../go/examples/shop/docs/widgets/dashboards/home/panel.go#widgets/dashboards/9]{meta='title="admin/panel.go"'}

`HomeURLFunc` receives the request's context and the user, and the resource's `IndexURL` follows the tenant. `HomeURL` takes a fixed destination. Without either setting or a home dashboard, the panel shows links to the pages the user may open.

## Troubleshooting

### Missing title

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's dashboard at "/reports": it is at reports and has no title, which its page and sidebar item show: give it one with Title
```

Give every dashboard whose slug isn't empty a `Title`.

### Conflicting home destinations

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel has a home dashboard and a HomeURL, which both claim the panel's own path: give the dashboard a slug, or drop the HomeURL
```

Give the dashboard a slug to keep the home URL, or drop the URL.

### The home dashboard in a cluster

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's dashboard at "": a home dashboard cannot join a cluster
```

Keep the home dashboard out of the cluster. A dashboard in a cluster needs a slug of its own.

### Resource placement on a dashboard

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's dashboard at "/reports": its widget revenue-per-week is placed on a resource's page with On, but a dashboard shows each of its widgets: leave On to a resource's header and footer widgets
```

Keep `On` for [resource widgets](../resources/widgets.md). A dashboard shows every widget it places, as each one's visibility allows.

A widget whose filters type differs from the dashboard's fails the boot:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's dashboard at "/reports": its widget: the daily-revenue widget reads ReportFilters filters, which its page doesn't have: a dashboard's widgets read its filters, and a resource's page has none
```

Use the dashboard's filters type for each widget that reads filters. A widget that takes `struct{}` reads none and fits any dashboard.

## See also

- How-to: [Group resources in a cluster](../panels/clusters.md)
- How-to: [Add widgets to resource pages](../resources/widgets.md)
- How-to: [Build a page from fields, tables and widgets](../pages/schema-pages.md)
- Testing: [Test pages, dashboards and widgets](../testing/pages-and-widgets.md)
