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

Put related widgets on one page so the team can filter them together. Start with [Dashboards and widgets](index.md) and prepare a [stats overview](stats.md) or a [chart](charts.md).

## Set the home page

Pass the panel's user type, the shared filters type and an empty slug to `halogen.NewDashboard`. Register each widget with `halogenwidgets.New` and use `Eager` for a widget that should load with the page.

::include[../../../go/examples/shop/admin/dashboard.go#widgets/dashboards/1]{meta='title="admin/dashboard.go"'}

Register the dashboard on the panel with `Dashboards(ShopDashboard())`. The empty slug gives it the panel's path, such as `/admin`, within the current tenant when there is one. The logo, **Dashboard** item and home links lead there. Set `Title` to replace the translated heading.

Register each widget once. A duplicate stops the panel from booting.

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's dashboard at "/reports": its widgets place the revenue-per-week widget twice: place it once
```

## Arrange the grid

The grid fits two columns when each has at least 14 rem of space. Stats overviews and tables fill a row by default. Charts take one column. Set the maximum with `Columns` or specify counts by container size with `ResponsiveColumns`.

::include[../../../go/examples/shop/docs/widgets/dashboards/columns/dashboard.go#widgets/dashboards/2]{meta='title="admin/dashboard.go"'}

On each widget registration, choose a span with `ColumnSpan`, `ColumnSpanFull` or `ResponsiveColumnSpan`. Use `VisibleFrom` to show the widget only when its container is wide enough.

## Add an authorized reports page

Give the reports dashboard a slug and title and register it beside the home dashboard.

::include[../../../go/examples/shop/docs/widgets/dashboards/reports/reports.go#widgets/dashboards/3]{meta='title="admin/reports.go"'}

**Reports** opens at `/admin/reports`. Set the sidebar item's label, icon, group and order with `NavigationLabel`, `NavigationIcon`, `NavigationGroup` and `NavigationSort`. Use `WithoutNavigation` to keep the routes and omit the item.

By default every panel user can open the page. With `VisibleFor`, a user who lacks the ability sees neither a sidebar item nor a palette entry. A direct visit returns `403` with the denial message. Header actions and filter options check the ability on every request.

## Filter the widgets

Define the shared values in the widgets' package as a struct with JSON names. For a relationship select, include the relationship field alongside its key.

::include[../../../go/examples/shop/docs/widgets/dashboards/filters/widgets/report_filters.go#widgets/dashboards/4]{meta='title="admin/widgets/report_filters.go"'}

Import that package in the dashboard, pass the struct as the filters type and build the form with `Filters`.

::include[../../../go/examples/shop/docs/widgets/dashboards/filters/admin/reports.go#widgets/dashboards/5]{meta='title="admin/reports.go"'}

Read the validated values from `Filters` on the widget's context.

::include[../../../go/examples/shop/docs/widgets/dashboards/filters/widgets/daily_revenue.go#widgets/dashboards/6]{meta='title="admin/widgets/daily_revenue.go"'}

Filters travel as `filters[from]=2026-11-01`. Invalid values produce form errors and give widgets default values. Relationship options use the related resource's policy and scope through this dashboard's field-option routes. That resource bounds the records a select offers, so a panel without a resource of the related model fails the boot:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's dashboard at "/reports": its category_id field relates to models.Category, which the panel has no resource of: add that model's resource, whose query scope and policy bound the records it offers and writes
```

The boot also refuses what a dashboard's filters can't do: the `Unique` rule, `AfterStateUpdated`, file uploads, form actions and expressions that read one another in a cycle. Use `struct{}` as the filters type for a dashboard without shared filters.

`PersistFilters` remembers values for each user and tenant, and the panel's links to the dashboard carry them. URL values take precedence. Clearing the filters or logging out clears the saved values. With `FiltersInModal`, the **Filters** button shows the active count and opens the form in a modal.

## Add header actions

Use a page action for work that runs without a record. This action cancels pending orders older than seven days.

::include[../../../go/examples/shop/docs/widgets/dashboards/actions/cancel_unpaid_orders.go#widgets/dashboards/7]{meta='title="admin/cancel_unpaid_orders.go"'}

Register the action in the dashboard's header.

::include[../../../go/examples/shop/docs/widgets/dashboards/actions/reports.go#widgets/dashboards/8]{meta='title="admin/reports.go"'}

Requests to `/admin/reports/actions/{action}` require both the dashboard's ability and the action's `Authorize`. An action that isn't a page action, an action listed twice and key bindings that clash fail the boot, as [Bind keys to actions](../actions/key-bindings.md#what-the-boot-check-refuses) describes, and so does an action without a label.

## Choose another home destination

To open the orders list from the panel's path, leave out the empty-slug dashboard and set the home URL.

::include[../../../go/examples/shop/docs/widgets/dashboards/home/panel.go#widgets/dashboards/9]{meta='title="admin/panel.go"'}

`HomeURLFunc` receives the request context and the acting user. The resource's `IndexURL` follows the current tenant. For a fixed address, use `HomeURL`.

Visits to the panel's path redirect to the destination. The logo links there and the sidebar omits **Dashboard**. Without a home dashboard or a home URL, the panel displays a card for each page in its navigation.

## Troubleshooting

### Missing title

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's dashboard at "/reports": it is at reports and has no title, which its page and sidebar item show: give it one with Title
```

Give every dashboard with a nonempty slug a `Title` for its heading and sidebar item.

### Conflicting home destinations

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel has a home dashboard and a HomeURL, which both claim the panel's own path: give the dashboard a slug, or drop the HomeURL
```

Keep one destination at the panel's path. To keep the home URL, give the dashboard its own slug.

### The home dashboard in a cluster

The home dashboard stays at the panel's path. Go dashboards do not belong to clusters. To place an additional dashboard beside related sidebar items, give it a slug and set `NavigationGroup`.

### Resource placement on a dashboard

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's dashboard at "/reports": its widget revenue-per-week is placed on a resource's page with On, but a dashboard shows each of its widgets: leave On to a resource's header and footer widgets
```

Remove `On` from the registration. Dashboards show every registered widget. Use `On` to select which resource pages display a header or footer widget.

Check the widget's filters type if the panel reports a mismatch.

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's dashboard at "/reports": its widget: the daily-revenue widget reads ReportFilters filters, which its page doesn't have: a dashboard's widgets read its filters, and a resource's page has none
```

Use the dashboard's filters type for each widget that reads filters. A widget that takes `struct{}` reads no filters and can appear on any dashboard.

## See also

- [Add widgets to resource pages](../resources/widgets.md)
- [Chart widgets](charts.md)
- [Table widgets](table-widgets.md)
