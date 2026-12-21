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
api:
  rust: halogen::Dashboard
  go: halogenhq.dev/halogen.Dashboard
---

Put a sales overview on the panel's home page and give admins a separate reports dashboard. [Define the widgets](write-a-widget.md) first, so the dashboards can :rust[register them by type.]:go[place them.]

## Set the home page

:::rust
A dashboard is two impls on one unit struct. Its `PanelPage` gives the user, the slug, the title and the sidebar item, as a custom page's does, and its `Dashboard` gives the widgets, the filters and the header actions. The home dashboard's `SLUG` is empty. In `Dashboard::widgets`, load `ShopOverview` eagerly, then add the weekly revenue and order status charts in that order.
:::

:::go
Pass the shared filters type and an empty slug to `panels.NewDashboard`. Place each widget with `halogenwidgets.New`, load `ShopOverview` with the page through `Eager`, then add the weekly revenue and order status charts in that order.
:::

::include[../../rust/examples/shop/src/admin/dashboard.rs#widgets/dashboards/1]{meta='title="src/admin/dashboard.rs"'}

::include[../../go/examples/shop/admin/dashboard.go#widgets/dashboards/1]{meta='title="admin/dashboard.go"'}

:::rust
Replace the installer's home registration with `dashboard::<ShopDashboard>()`. The logo, the **Dashboard** item and the home links lead to `/admin`, or to the current tenant's panel path. The heading is the panel's own **Dashboard**, translated, unless the `PanelPage` returns a `title` of its own.

`add` keeps a widget's defaults, and `add_with` configures one placement. Registering the same widget twice panics while the panel is built.
:::

:::go
Register the dashboard with the panel's `Dashboards(ShopDashboard())`. The logo, the **Dashboard** item and the home links lead to `/admin`, or to the current tenant's panel path. The heading is the panel's own **Dashboard**, translated, unless `Title` gives another.

Place each widget once. A duplicate stops the panel from booting:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's dashboard at "/reports": its widgets place the revenue-per-week widget twice: place it once
```
:::

## Arrange the grid

:::rust
The default grid fits two columns once each has at least 14 rem. Stats overviews and tables span the grid. Charts and custom widgets take one column, or the whole row where no other widget shares it.

Import `Columns`, `ContainerSize` and `Responsive` from `halogen::widgets`. This method on the dashboard switches from one column to three at `Xl3`.
:::

:::go
The default grid fits two columns once each has at least 14 rem. Stats overviews and tables span the grid. Charts and custom widgets take one column, or the whole row where no other widget shares it. Set the maximum with `Columns`, or the counts by container size with `ResponsiveColumns`.
:::

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/2]

::include[../../go/examples/shop/docs/widgets/dashboards/columns/dashboard.go#widgets/dashboards/2]{meta='title="admin/dashboard.go"'}

:::rust
The dashboard's container sets the breakpoint. Adjust single registrations with `column_span`, `column_span_full` or `visible_from`.
:::

:::go
The dashboard's container sets the breakpoint. Adjust one placement with `ColumnSpan`, `ColumnSpanFull` or `ResponsiveColumnSpan`, and use `VisibleFrom` to show the widget only when its container is wide enough.
:::

## Add an authorized reports page

:::rust
Register `ReportsDashboard` beside the home dashboard. Its `PanelPage` gives admins **Reports** at `/admin/reports`, with the chart icon, third in the Sales group. Its `Dashboard` reuses both charts.
:::

:::go
Give the reports dashboard a slug and a title, and register it beside the home dashboard.
:::

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/3]{meta='title="src/admin/reports.rs"'}

::include[../../go/examples/shop/docs/widgets/dashboards/reports/reports.go#widgets/dashboards/3]{meta='title="admin/reports.go"'}

:::rust
`title` returns a `Label`, words or a [catalog key](../panels/languages.md#label-your-own-fields-from-a-catalog), which the heading and the sidebar item show. `navigation_label` gives the item other words, `navigation_group` returns the label of its group, and `NAVIGATION_PARENT_ITEM` and `NAVIGATION_ACTIVE_ICON` shape it as a [page's item](../panels/navigation.md#nest-an-item-under-another) does.

Without `authorize`, every user of the panel opens the dashboard. A denial removes its sidebar and palette entries and answers `403` on a direct visit. To leave out the sidebar item alone, set `SHOULD_REGISTER_NAVIGATION = false` on the `PanelPage`.

To move Reports into an [Insights cluster](../panels/navigation.md#clusters), set `CLUSTER` on its `PanelPage` to `Some(ClusterInfo::of::<InsightsCluster>())` and leave out `navigation_group`. The cluster supplies the group, the sub-navigation and the breadcrumb, and the path becomes `/admin/insights/reports`. The home dashboard can't join a cluster.
:::

:::go
**Reports** opens at `/admin/reports`. `Title` takes words or a [catalog's label](../panels/languages.md#label-your-own-fields-from-a-catalog), which the heading and the sidebar item show. `NavigationLabel`, `NavigationIcon`, `NavigationGroup` and `NavigationSort` shape the sidebar item, and `WithoutNavigation` leaves it out and keeps the routes.

Without `VisibleFor`, every user of the panel opens the dashboard. A user who lacks its ability sees neither a sidebar item nor a palette entry, and a direct visit answers `403` with the denial's message. Header actions and filter options check the ability on every request.

To move Reports into an Insights [cluster](../panels/navigation.md#clusters), give it the cluster with its `Cluster` and leave out `NavigationGroup`. The cluster supplies the group, the sub-navigation and the breadcrumb, and the path becomes `/admin/insights/reports`. The home dashboard can't join a cluster.
:::

## Filter the widgets

:::rust
Define `ReportFilters` once for the dashboard and its widgets. Both dates and the category are optional. `days()` defaults to the 30 days that end today, and keeps the start no later than the end.
:::

:::go
Define the shared values in the widgets' package as a struct with JSON names. For a relationship select, include the relationship's field beside its key.
:::

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/4]{meta='title="src/admin/reports.rs"'}

::include[../../go/examples/shop/docs/widgets/dashboards/filters/widgets/report_filters.go#widgets/dashboards/4]{meta='title="admin/widgets/report_filters.go"'}

:::rust
This variant of Reports shows how the types fit together. It declares the filters, two widgets and a two-column filter form, and both widgets return empty line charts. Keep the earlier `authorize` if reports stay private.
:::

:::go
Import that package in the dashboard, pass the struct as the filters type and build the form with `Filters`.
:::

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/5]{meta='title="src/admin/reports.rs"'}

::include[../../go/examples/shop/docs/widgets/dashboards/filters/admin/reports.go#widgets/dashboards/5]{meta='title="admin/reports.go"'}

:::rust
For a populated revenue chart, this `DailyRevenue` reads the dates through `context.filters()`, leaves out cancelled orders and plots the daily totals as bars. Share the dashboard's `ReportFilters` type across modules. The chosen category is there for the stock query.
:::

:::go
A widget reads the validated values from `Filters` on its context.
:::

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/6]{meta='title="src/admin/widgets/daily_revenue.rs"'}

::include[../../go/examples/shop/docs/widgets/dashboards/filters/widgets/daily_revenue.go#widgets/dashboards/6]{meta='title="admin/widgets/daily_revenue.go"'}

:::rust
The URL carries the values, as `filters[from]=2026-11-01`. Invalid values show their fields' errors, and the widgets read the defaults. The category's options follow the related resource's policy and scope.

The boot check refuses `unique` rules, live server callbacks, server form actions, cyclic conditions and relationships without a registered resource among the filters. A dashboard without filters takes `Filters = ()`.

`SHOULD_PERSIST_FILTERS = true` remembers the values for each user and tenant, and the panel's links to the dashboard carry them. Values in the URL win, and clearing the form or logging out forgets them. `HAS_FILTERS_IN_MODAL = true` moves the form behind a **Filters** button that counts the active filters.
:::

:::go
The URL carries the values, as `filters[from]=2026-11-01`. Invalid values show their fields' errors, and the widgets read the defaults. The category's options follow the related resource's policy and scope, so a panel without a resource of the related model fails the boot:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's dashboard at "/reports": its category_id field relates to models.Category, which the panel has no resource of: add that model's resource, whose query scope and policy bound the records it offers and writes
```

The boot also refuses what a dashboard's filters can't do: the `Unique` rule, `AfterStateUpdated`, file uploads, form actions and expressions that read one another in a cycle. A dashboard without filters takes `struct{}` as its filters type.

`PersistFilters` remembers the values for each user and tenant, and the panel's links to the dashboard carry them. Values in the URL win, and clearing the form or logging out forgets them. `FiltersInModal` moves the form behind a **Filters** button that counts the active filters.
:::

## Add header actions

:::rust
This version of Reports has no widgets. It registers `CancelUnpaidOrders` and implements `PageAction<ReportsDashboard>` in the same file. Once an admin confirms, the handler cancels the pending orders older than seven days and reports how many.
:::

:::go
A page action runs without a record. Once an admin confirms, this one cancels the pending orders older than seven days and reports how many.
:::

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/7]{meta='title="src/admin/reports.rs"'}

::include[../../go/examples/shop/docs/widgets/dashboards/actions/cancel_unpaid_orders.go#widgets/dashboards/7]{meta='title="admin/cancel_unpaid_orders.go"'}

The handler queries every order. On a scoped panel, apply your [resource scope](../users-and-access/authorization.md#scoping) before the update. :rust[An existing dashboard adds the action to its `header_actions` builder.]:go[Register the action in the dashboard's `HeaderActions`.]

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/8]{meta='title="src/admin/reports.rs"'}

::include[../../go/examples/shop/docs/widgets/dashboards/actions/reports.go#widgets/dashboards/8]{meta='title="admin/reports.go"'}

:::rust
A request to `/admin/reports/actions/{action}` checks the dashboard's and the action's abilities. The boot check refuses empty labels and duplicate key bindings.
:::

:::go
A request to `/admin/reports/actions/{action}` checks the dashboard's ability and the action's `Authorize`. The boot refuses an action that isn't a page action, an action listed twice, an action without a label and clashing key bindings, as [Bind keys to actions](../panels/command-palette.md#key-bindings) describes.
:::

## Choose another home destination

:::rust
To open the orders list at home, leave out the empty-slug dashboard. On the panel that registers `OrderResource`, resolve its Index URL in `home_url_with`.
:::

:::go
To open the orders list at home, leave out the empty-slug dashboard and set the home URL on the panel that registers the orders resource.
:::

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/9]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/widgets/dashboards/home/panel.go#widgets/dashboards/9]{meta='title="admin/panel.go"'}

:::rust
The closure receives the user, and the typed URL follows the tenant. `home_url` takes a fixed destination. Without either setting or a home dashboard, the panel shows links to the pages the user may open.
:::

:::go
`HomeURLFunc` receives the request's context and the user, and the resource's `IndexURL` follows the tenant. `HomeURL` takes a fixed destination. Without either setting or a home dashboard, the panel shows links to the pages the user may open.
:::

## Troubleshooting

### Missing title

:::rust
```text
the panel at `/admin` can't boot:
- ReportsDashboard is at `reports` and has no title, which its page and sidebar item show: give it a `title`
```

Return a `title` from the `PanelPage` of every dashboard whose slug isn't empty.
:::

:::go
```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's dashboard at "/reports": it is at reports and has no title, which its page and sidebar item show: give it one with Title
```

Give every dashboard whose slug isn't empty a `Title`.
:::

### Conflicting home destinations

:::rust
```text
- it has a home dashboard and a `home_url`, which both claim the panel's own path: give the dashboard a slug, or drop the `home_url`
```
:::

:::go
```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel has a home dashboard and a HomeURL, which both claim the panel's own path: give the dashboard a slug, or drop the HomeURL
```
:::

Give the dashboard a slug to keep the home URL, or drop the URL.

### The home dashboard in a cluster

:::rust
```text
- ShopDashboard is the home dashboard and joins the cluster `Insights`, but the home dashboard lives at the panel's own path: give it a slug or leave the cluster
```
:::

:::go
```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's dashboard at "": a home dashboard cannot join a cluster
```
:::

Keep the home dashboard out of the cluster. A dashboard in a cluster needs a slug of its own.

### Resource placement on a dashboard

:::rust
```text
- ReportsDashboard's widget `daily-revenue` is placed on a resource's page with `on`, but a dashboard shows each of its widgets: leave `on` to a resource's header and footer widgets
```

Keep `on` for [resource widgets](../resources/widgets.md#select-resource-page-kinds). A dashboard shows every widget it registers, as each one's visibility allows.

A widget whose filters type differs from the dashboard's doesn't compile. Use the dashboard's type even in a widget that ignores the filters.
:::

:::go
```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's dashboard at "/reports": its widget revenue-per-week is placed on a resource's page with On, but a dashboard shows each of its widgets: leave On to a resource's header and footer widgets
```

Keep `On` for [resource widgets](../resources/widgets.md#select-resource-page-kinds). A dashboard shows every widget it places, as each one's visibility allows.

A widget whose filters type differs from the dashboard's fails the boot:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's dashboard at "/reports": its widget: the daily-revenue widget reads ReportFilters filters, which its page doesn't have: a dashboard's widgets read its filters, and a resource's page has none
```

Use the dashboard's filters type for each widget that reads filters. A widget that takes `struct{}` reads none and fits any dashboard.
:::

## See also

- How-to: [Group resources in a cluster](../panels/navigation.md#clusters)
- How-to: [Add widgets to resource pages](../resources/widgets.md#register-a-list-summary)
- How-to: [Build a page from fields, tables and widgets](../panels/pages.md#schema-pages)
- Testing: [Test pages, dashboards and widgets](../rust/testing/pages-and-widgets.md)
