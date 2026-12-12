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

Give related widgets a page where the team can filter and read their data together.

Before you start, read [Dashboards and widgets](index.md) and define the content with a [stats overview](stats.md) or a [chart](charts.md).

## Set the home page

Build the dashboard with `halogen.NewDashboard`, which takes the panel's user type, the filters type and the slug, then list its widgets:

::include[../../../go/examples/shop/admin/dashboard.go#widgets/dashboards/1]{meta='title="admin/dashboard.go"'}

List it on the panel with `Dashboards(ShopDashboard())`. The empty slug places it at `/admin`, or the current tenant's panel path. The logo, **Dashboard** item and home links lead there. `Title` replaces the translated home heading.

`halogenwidgets.New` registers a widget with default loading, and its setters, such as `Eager`, configure that registration. A widget listed twice fails the boot:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's dashboard at "/reports": its widgets place the revenue-per-week widget twice: place it once
```

## Arrange the grid

The default fits two columns when each has at least 14 rem available. Stats overviews and tables span the grid; charts occupy one column. `Columns` sets the most columns, and `ResponsiveColumns` sets explicit counts by container size:

::include[../../../go/examples/shop/docs/widgets/dashboards/columns/dashboard.go#widgets/dashboards/2]{meta='title="admin/dashboard.go"'}

Each widget's registration can set `ColumnSpan`, `ColumnSpanFull`, `ResponsiveColumnSpan` or `VisibleFrom`. Container widths, rather than the browser width alone, determine the layout.

## Add an authorized reports page

A nonempty slug and title produce an additional dashboard:

::include[../../../go/examples/shop/docs/widgets/dashboards/reports/reports.go#widgets/dashboards/3]{meta='title="admin/reports.go"'}

List it on the panel beside the home dashboard. **Reports** opens at `/admin/reports`. `NavigationLabel`, `NavigationIcon`, `NavigationGroup` and `NavigationSort` choose its sidebar item's label, icon, group and order; `WithoutNavigation` keeps the routes without an item. Dashboards don't belong to clusters.

Every user of the panel may open a dashboard unless `VisibleFor` names an ability. A denial hides the sidebar and palette entries and returns `403`, with the ability's message, on a direct visit. Header-action and filter-option requests check the ability again.

## Filter the widgets

Declare the shared filter values as a struct with JSON names. A relationship select needs the relationship's field beside its key:

::include[../../../go/examples/shop/docs/widgets/dashboards/filters/widgets/report_filters.go#widgets/dashboards/4]{meta='title="admin/widgets/report_filters.go"'}

The struct lives in the widgets' package, which the dashboard's package imports. Name it as the dashboard's filters type and build their form with `Filters`:

::include[../../../go/examples/shop/docs/widgets/dashboards/filters/admin/reports.go#widgets/dashboards/5]{meta='title="admin/reports.go"'}

Each widget on this dashboard reads that same filters type, validated, through its context's `Filters`:

::include[../../../go/examples/shop/docs/widgets/dashboards/filters/widgets/daily_revenue.go#widgets/dashboards/6]{meta='title="admin/widgets/daily_revenue.go"'}

Filters travel as `filters[from]=2026-11-01`. Invalid values produce form errors and give widgets default values. Relationship options use the related resource's policy and scope through this dashboard's field-option routes. That resource bounds the records a select offers, so a panel without a resource of the related model fails the boot:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's dashboard at "/reports": its category_id field relates to models.Category, which the panel has no resource of: add that model's resource, whose query scope and policy bound the records it offers and writes
```

The boot also refuses what a dashboard's filters can't do: the `Unique` rule, `AfterStateUpdated`, file uploads, form actions and expressions that read one another in a cycle. Use `struct{}` as the filters type for a dashboard without shared filters.

`PersistFilters` remembers the filters per user and tenant. URL filters take precedence; clearing filters or logging out clears remembered values. `FiltersInModal` moves the form into a modal opened with **Filters** and an active count.

## Add header actions

Write a page action for the dashboard, an action that runs on no record. This one cancels pending orders older than seven days:

::include[../../../go/examples/shop/docs/widgets/dashboards/actions/cancel_unpaid_orders.go#widgets/dashboards/7]{meta='title="admin/cancel_unpaid_orders.go"'}

List it in the dashboard's header:

::include[../../../go/examples/shop/docs/widgets/dashboards/actions/reports.go#widgets/dashboards/8]{meta='title="admin/reports.go"'}

Requests to `/admin/reports/actions/{action}` require both the dashboard's ability and the action's `Authorize`. An action that isn't a page action, an action listed twice and key bindings that clash fail the boot, as [Bind keys to actions](../actions/key-bindings.md#what-the-boot-check-refuses) describes, and so does an action without a label.

## Choose another home destination

To open the orders list, omit the empty-slug dashboard and set a home URL:

::include[../../../go/examples/shop/docs/widgets/dashboards/home/panel.go#widgets/dashboards/9]{meta='title="admin/panel.go"'}

`HomeURLFunc` receives the request's context and the acting user. The resource's `IndexURL` follows the request's tenant. Use `HomeURL` for a fixed destination. A visit to the panel's path redirects there, the logo leads there, and the sidebar has no **Dashboard** item. Without a home dashboard or URL, the panel's home offers a card for each page of its navigation.

## Troubleshooting

### Missing title

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's dashboard at "/reports": it is at reports and has no title, which its page and sidebar item show: give it one with Title
```

Set `Title` for every dashboard with a nonempty slug.

### Conflicting home destinations

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel has a home dashboard and a HomeURL, which both claim the panel's own path: give the dashboard a slug, or drop the HomeURL
```

Choose the home dashboard or a home URL. Give an additional dashboard a slug.

### Resource placement on a dashboard

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's dashboard at "/reports": its widget revenue-per-week is placed on a resource's page with On, but a dashboard shows each of its widgets: leave On to a resource's header and footer widgets
```

Remove `On` from the dashboard's widget registrations. It selects resource page kinds; dashboards display every registered widget.

A widget whose filters type isn't its dashboard's fails the boot too:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's dashboard at "/reports": its widget: the daily-revenue widget reads ReportFilters filters, which its page doesn't have: a dashboard's widgets read its filters, and a resource's page has none
```

Match each widget's filters type to the dashboard's. A widget that reads no filters takes `struct{}`, and fits any dashboard.

## See also

- How-to: [Add widgets to resource pages](../resources/widgets.md)
- Reference: [Chart widgets](charts.md)
- Reference: [Table widgets](table-widgets.md)
