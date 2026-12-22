---
title: Dashboards
description: Set the panel home, share filters across widgets, show figures beside records and put a packing queue on a dashboard.
type: how-to
related:
  - widgets
  - widgets/stats
  - widgets/charts
  - resources/pages
  - test-and-deploy/test-resources
filament: Dashboard
api:
  rust: halogen::Dashboard
  go: halogenhq.dev/halogen.Dashboard
---

Give staff a home dashboard and admins a separate reports page.

## Set the home page

Define the dashboard with :rust[`PanelPage` and `Dashboard`]:go[`panels.NewDashboard`]. Register :rust[`dashboard::<ShopDashboard>()`]:go[`Dashboards(ShopDashboard())`] on the panel. An empty slug selects the panel root, `/admin` in Shop.

::include[../../rust/examples/shop/src/admin/dashboard.rs#widgets/dashboards/1]{meta='title="src/admin/dashboard.rs"'}

::include[../../go/examples/shop/admin/dashboard.go#widgets/dashboards/1]{meta='title="admin/dashboard.go"'}

| Option | Rust | Go | Does |
|---|---|---|---|
| Heading | `title` | `Title` | Replaces **Dashboard** at home. Required for other dashboards. |
| Grid | `columns` | `Columns`, `ResponsiveColumns` | Sets a maximum or counts by container size. |
| Access | `authorize` | `VisibleFor` | Restricts access. All panel users qualify by default. |
| Sidebar | `navigation_label`, `navigation_group` | `NavigationLabel`, `NavigationGroup` | Sets the item's text and group. |
| Icon and order | `NAVIGATION_ICON`, `NAVIGATION_SORT` | `NavigationIcon`, `NavigationSort` | Places the item in its group. |
| Hide the item | `SHOULD_REGISTER_NAVIGATION = false` | `WithoutNavigation` | Keeps the route available. |
| Cluster | `CLUSTER` | `Cluster` | Uses the [cluster's](../panels/navigation.md#clusters) path and navigation. |

The grid defaults to two columns when each fits 14 rem. Stats and tables span both. Charts and custom widgets take one unless alone. Adjust [individual spans](index.md#place-and-load-a-widget) or change the grid.

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/2]

::include[../../go/examples/shop/docs/widgets/dashboards/columns/dashboard.go#widgets/dashboards/2]{meta='title="admin/dashboard.go"'}

A home dashboard and home URL conflict at boot. Without either, the panel lists the pages the user can open. To open the orders list, give the dashboard a slug and set :rust[`home_url_with`]:go[`HomeURLFunc`] on the panel that registers orders. Use :rust[`home_url`]:go[`HomeURL`] for a fixed URL.

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/9]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/widgets/dashboards/home/panel.go#widgets/dashboards/9]{meta='title="admin/panel.go"'}

## Restrict reports to admins

Register both dashboards. Denied users see no **Reports** item and get `403` at `/admin/reports`.

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/3]{meta='title="src/admin/reports.rs"'}

::include[../../go/examples/shop/docs/widgets/dashboards/reports/reports.go#widgets/dashboards/3]{meta='title="admin/reports.go"'}

Titles accept [catalog labels](../panels/languages.md).

:::rust
`NAVIGATION_PARENT_ITEM` nests the item and `NAVIGATION_ACTIVE_ICON` changes its selected icon.
:::

To move **Reports** to `/admin/insights/reports`, assign the **Insights** cluster and omit the group. The home dashboard can't join a cluster.

## Share filters across widgets

Share one input across widgets. Use :rust[`Filters = ()`]:go[`struct{}`] on dashboards without filters.

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/4]{meta='title="src/admin/widgets/report_filters.rs"'}

::include[../../go/examples/shop/docs/widgets/dashboards/filters/widgets/report_filters.go#widgets/dashboards/4]{meta='title="admin/widgets/report_filters.go"'}

Build :rust[`filters`]:go[`Filters`] with the shared input. Keep the reports access check. Register the category resource to scope and authorize choices.

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/5]{meta='title="src/admin/reports.rs"'}

::include[../../go/examples/shop/docs/widgets/dashboards/filters/admin/reports.go#widgets/dashboards/5]{meta='title="admin/reports.go"'}

Read :rust[`context.filters()`]:go[`c.Filters()`] for revenue dates and the stock category.

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/6]{meta='title="src/admin/widgets/daily_revenue.rs"'}

::include[../../go/examples/shop/docs/widgets/dashboards/filters/widgets/daily_revenue.go#widgets/dashboards/6]{meta='title="admin/widgets/daily_revenue.go"'}

The URL carries values such as `filters[from]=2026-11-01`. Invalid input shows field errors and gives the widgets their defaults.

| Option | Rust | Go | Does |
|---|---|---|---|
| Remember filters | `SHOULD_PERSIST_FILTERS` | `PersistFilters` | Restores the user's filters for this tenant unless the URL supplies them. |
| Modal | `HAS_FILTERS_IN_MODAL` | `FiltersInModal` | Moves the form behind **Filters** and shows the active count. |

<details>
<summary>Filter declarations that fail at boot</summary>

Leave out uniqueness rules, server callbacks on field changes, form actions and circular dependencies.

:::rust
Relationship selects can't open option forms or a table here.
:::

:::go
File uploads also fail this check.
:::

</details>

## Add a header action

After confirmation, admins can cancel pending orders older than seven days.

:::warning
Apply the [resource scope](../users-and-access/authorization.md#scoping) before updating. This query reaches every matching order.
:::

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/7]{meta='title="src/admin/reports.rs"'}

::include[../../go/examples/shop/docs/widgets/dashboards/actions/cancel_unpaid_orders.go#widgets/dashboards/7]{meta='title="admin/cancel_unpaid_orders.go"'}

Register the action with :rust[`header_actions`]:go[`HeaderActions`]. A request checks both dashboard and action access.

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/8]{meta='title="src/admin/reports.rs"'}

::include[../../go/examples/shop/docs/widgets/dashboards/actions/reports.go#widgets/dashboards/8]{meta='title="admin/reports.go"'}

## Widgets on resource pages [#resource-widgets]

Use :rust[`header_widgets` and `footer_widgets`]:go[`HeaderWidgets` and `FooterWidgets`] above and below List, Edit and View. By default the widget appears on all three. To restrict placement, :rust[call `on` once per selected page]:go[pass the selected pages to `On`]. Overlapping placements of one widget fail at boot.

| Page | Placement | Context |
|---|---|---|
| List | :rust[`WidgetPage::Index`]:go[`widgets.PageIndex`] | :rust[`table_query()`]:go[`TableQuery()`] |
| Edit | :rust[`WidgetPage::Edit`]:go[`widgets.PageEdit`] | :rust[`record_key()`]:go[`RecordKey()`] |
| View | :rust[`WidgetPage::View`]:go[`widgets.PageView`] | :rust[`record_key()`]:go[`RecordKey()`] |

### Count products above the list

Count active products in scope. Nested pages keep the current parent's records. Apply search, filters and tab separately to match the list.

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/widgets-1]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/widgets/dashboards/admin/products.go#widgets/dashboards/widgets-1]{meta='title="admin/products.go"'}

To poll every minute for users who can create products, replace the header registration.

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/widgets-3]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/widgets/dashboards/admin/admin_products.go#widgets/dashboards/widgets-3]{meta='title="admin/products.go"'}

### Total one customer's orders

Parse numeric route keys before filtering orders by customer. Keep slugs as text.

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/widgets-2]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/widgets/dashboards/admin/customers.go#widgets/dashboards/widgets-2]{meta='title="admin/customers.go"'}

## Table widgets

The table keeps the registered resource's scope and requires :rust[`view_any`]:go[`ViewAny`] alongside widget access. Pack the oldest processing orders first.

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/table-widgets-1]{meta='title="src/admin/widgets/orders_to_pack.rs"'}

::include[../../go/examples/shop/docs/widgets/dashboards/widgets/orders_to_pack.go#widgets/dashboards/table-widgets-1]{meta='title="admin/widgets/orders_to_pack.go"'}

| Option | Rust | Go | Does |
|---|---|---|---|
| Resource table | `TableWidget::new` | `widgets.NewTableWidget` | Omits header and toolbar actions. |
| Columns | `columns` | `Columns` | Selects visible columns in order. |
| Query | `query_with` | `QueryFunc` | Restricts records across tabs before search and filters. |
| Defaults | `tab`, `filter` | `Tab`, `Filter` | Selects a tab or sets a named filter. |
| Order | `default_sort` | `DefaultSort` | Starts on a sortable column. |
| Page size | `per_page` | `PerPage` | Selects a size the resource offers. |
| First page | `without_pagination` | `WithoutPagination` | Hides the pager. |
| Limit | `limit` | `Limit` | Caps rows without a pager. Summaries still cover all matches. |
| Row actions | `record_actions` | `RecordActions` | Enables authorized record actions. Inline editing stays off. |

For records with dates, use a [calendar widget](../tables/calendar.md#put-a-calendar-on-a-dashboard).

### Narrow the queue

Choose columns or restrict the query to orders worth at least 500.

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/table-widgets-2]

::include[../../go/examples/shop/docs/widgets/dashboards/widgets/tables.go#widgets/dashboards/table-widgets-2]{meta='title="admin/widgets/tables.go"'}

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/table-widgets-3]

::include[../../go/examples/shop/docs/widgets/dashboards/widgets/tables.go#widgets/dashboards/table-widgets-3]{meta='title="admin/widgets/tables.go"'}

### Set the starting view

Search, tabs, filters, sort and pagination belong to this widget alone. URL values such as `orders-to-pack[page]=2` override defaults. Setting or clearing filters replaces all filter defaults.

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/table-widgets-4]

::include[../../go/examples/shop/docs/widgets/dashboards/widgets/tables.go#widgets/dashboards/table-widgets-4]{meta='title="admin/widgets/tables.go"'}

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/table-widgets-5]

::include[../../go/examples/shop/docs/widgets/dashboards/widgets/tables.go#widgets/dashboards/table-widgets-5]{meta='title="admin/widgets/tables.go"'}

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/table-widgets-6]

::include[../../go/examples/shop/docs/widgets/dashboards/widgets/tables.go#widgets/dashboards/table-widgets-6]{meta='title="admin/widgets/tables.go"'}

An unsupported page size :rust[causes a panic]:go[returns an error] when the widget loads.

Combine descending order and a limit for the latest five.

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/table-widgets-7]

::include[../../go/examples/shop/docs/widgets/dashboards/widgets/tables.go#widgets/dashboards/table-widgets-7]{meta='title="admin/widgets/tables.go"'}

Record actions open their modals on the dashboard. After an action runs, the widget and navigation badges refresh. The table keeps its state.
