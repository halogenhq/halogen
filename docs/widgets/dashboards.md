---
title: Dashboards
description: Arrange widgets on your panel's home page and on pages of their own, with shared filters and actions.
type: how-to
related:
  - widgets
  - widgets/stats
  - widgets/charts
  - resources/record-pages
  - testing/resources
filament: Dashboard
api:
  rust: halogen::Dashboard
  go: halogenhq.dev/halogen.Dashboard
---

## Introduction

A dashboard is a page of [widgets](index.md). Most panels have one as their home page, which your team sees after they sign in. In this example, the home page shows the shop's figures above two charts:

::include[../../rust/examples/shop/src/admin/dashboard.rs#widgets/dashboards/1]{meta='title="src/admin/dashboard.rs" preview="A dashboard with four stat cards above an area chart of revenue per week beside a doughnut of orders by status."'}

::include[../../go/examples/shop/admin/dashboard.go#widgets/dashboards/1]{meta='title="admin/dashboard.go"'}

:rust[The dashboard is a type that implements `PanelPage` and `Dashboard`. Its `widgets` method adds each widget, and they appear in that order.]:go[You create a dashboard by passing its slug to `NewDashboard`. The `Widgets` method takes the widgets, and they appear in that order.] An empty slug makes the dashboard the home page.

The page is headed "Dashboard", unless you set another :rust[`title`]:go[`Title`]. Its item in the menu is always the first one, named "Dashboard", and every user sees it.

## Adding another dashboard

A panel may have as many dashboards as you need. Give each of the others a slug, which becomes its address, and a title. In this example, the reports are at `/admin/reports`, and only admins may open them:

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/3]{meta='title="src/admin/reports.rs"'}

::include[../../go/examples/shop/docs/widgets/dashboards/reports/reports.go#widgets/dashboards/3]{meta='title="admin/reports.go"'}

Then, register each dashboard on the panel:

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/register]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/widgets/dashboards/reports/panel.go#widgets/dashboards/register]{meta='title="admin/panel.go"'}

If a dashboard with a slug has no title, the panel refuses to start. A title may also be a label from your [translations](../panels/languages.md).

By default, everyone who may open the panel may open its dashboards. The :rust[`authorize`]:go[`VisibleFor`] method narrows that. Other users get no link in the menu, and the address answers with a 403 page.

:::rust
You may answer this check with the panel's [`authorize_with`](../users/authorization.md#answering-before-the-policies) instead, for example from roles that you store. For that, the check needs a name. By default, `OWNER` is empty and the check has none. In this example, it is `ReportsDashboard::authorize`:

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/owner]{meta='title="src/admin/reports.rs"'}
:::

### Changing the menu item

A dashboard with a slug gets its own item in the menu, named after its title. The reports above change this item in four ways:

- :rust[`navigation_label`]:go[`NavigationLabel`] sets another name for the item.
- :rust[`NAVIGATION_ICON`]:go[`NavigationIcon`] sets its icon.
- :rust[`navigation_group`]:go[`NavigationGroup`] puts it in a [group](../panels/navigation.md#declare-navigation-groups).
- :rust[`NAVIGATION_SORT`]:go[`NavigationSort`] sets its position, lowest first.

To leave the item out, :rust[set `SHOULD_REGISTER_NAVIGATION` to `false`]:go[call `WithoutNavigation`]. The page keeps its address, so you may still link to it.

:::go
To build that link, call `ReportsDashboard().URL(ctx)` while you handle a request of the same panel. From anywhere else, pass the panel to `URLIn(ctx, panel)`. Both return an error if they can't build the address.
:::

:::rust
You may also show a different icon while the page is open using `NAVIGATION_ACTIVE_ICON`, or place the item under another one using `NAVIGATION_PARENT_ITEM`.
:::

If the dashboard belongs with other pages, add it to a [cluster](../panels/navigation.md#clusters) using :rust[`CLUSTER`]:go[`Cluster`]. Its address and its menu item then move into the cluster, so leave the group out. The home page can't be in a cluster.

### Opening another page first

You don't need a home dashboard. If your team starts with the orders, you may send them there instead:

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/9]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/widgets/dashboards/home/panel.go#widgets/dashboards/9]{meta='title="admin/panel.go"'}

:rust[`home_url_with`]:go[`HomeURLFunc`] receives the user, so different people may start on different pages. In a panel with tenants, the address belongs to the current tenant.

If the address is fixed, such as another website, pass it to :rust[`home_url`]:go[`HomeURL`]. A panel can't have both a home dashboard and a home address. If it has neither, the first page shows a card for each item in the menu.

## Arranging the widgets [#grid]

Widgets sit in a grid of two columns. Stats and tables take the whole row, and a chart or a custom widget takes one column. If a chart is alone in its row, it fills the row.

You may set the number of columns using the :rust[`columns`]:go[`Columns` or `ResponsiveColumns`] method, and the width of a widget using :rust[`column_span`]:go[`ColumnSpan`]. In this example, the revenue takes two of three columns:

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/2]{meta='title="src/admin/dashboard.rs" preview="A dashboard whose revenue chart is twice as wide as the doughnut of orders by status beside it."'}

::include[../../go/examples/shop/docs/widgets/dashboards/columns/dashboard.go#widgets/dashboards/2]{meta='title="admin/dashboard.go"'}

:rust[Pass a number to `columns`, such as `3`, for the most columns that the grid may have.]:go[Pass a number to `Columns`, such as `3`, for the most columns that the grid may have.] Halogen uses fewer when they don't fit, because each column stays at least 14rem wide. For exact control, give a number for each size, as in this example, which has one column until there is room for three. The sizes measure the grid itself, not the screen.

### Changing the width with the screen

You may do the same with the width of a widget:rust[, by passing the sizes to `column_span`]:go[ using the `ResponsiveColumnSpan` method]. In this example, the grid has four columns. The revenue takes the whole row until the grid is wide, then three columns. The order statuses don't appear on small screens at all:

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/responsive-spans]{meta='title="src/admin/dashboard.rs"'}

::include[../../go/examples/shop/docs/widgets/dashboards/columns/dashboard.go#widgets/dashboards/responsive-spans]{meta='title="admin/dashboard.go"'}

:::rust
You import `ColumnSpan` from `halogen::schema`, and the others from `halogen::widgets`.
:::

The :rust[`visible_from`]:go[`VisibleFrom`] method only hides the widget from view, and stats and tables still load their data. To keep figures from a user, use :rust[`visible_for`]:go[`VisibleFor`] instead.

To take the whole row at every size, use the :rust[`column_span_full`]:go[`ColumnSpanFull`] method.

## Sharing filters between widgets

If several widgets answer the same question, you may put one set of filters above them. First, write a type for the values. In this example, the team may choose the days and a category:

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/4]{meta='title="src/admin/widgets/report_filters.rs"'}

::include[../../go/examples/shop/docs/widgets/dashboards/filters/widgets/report_filters.go#widgets/dashboards/4]{meta='title="admin/widgets/report_filters.go"'}

Then, build the form in the :rust[`filters`]:go[`Filters`] method of the dashboard:

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/5]{meta='title="src/admin/reports.rs" preview="A Reports dashboard with a Days range and a Category select above a bar chart of revenue per day and two stat cards."'}

::include[../../go/examples/shop/docs/widgets/dashboards/filters/admin/reports.go#widgets/dashboards/5]{meta='title="admin/reports.go"'}

You may use the same [fields](../forms/index.md) as in any other form. The category select reads another model, so register the resource of that model on the panel.

Finally, read the values in each widget:

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/6]{meta='title="src/admin/widgets/daily_revenue.rs"'}

::include[../../go/examples/shop/docs/widgets/dashboards/filters/widgets/daily_revenue.go#widgets/dashboards/6]{meta='title="admin/widgets/daily_revenue.go"'}

The other widget reads the category. If the user hasn't chosen one, it counts every product:

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/filtered-stock]{meta='title="src/admin/widgets/stock_levels.rs"'}

::include[../../go/examples/shop/docs/widgets/dashboards/filters/widgets/stock_levels.go#widgets/dashboards/filtered-stock]{meta='title="admin/widgets/stock_levels.go"'}

:::rust
Each widget on this dashboard names the filters in its `Filters` type. For a dashboard without filters, use `()`.
:::

:::go
A widget names the filters in the type of its context. For a dashboard without filters, use `struct{}`. A widget with `struct{}` also works on a dashboard with filters, and ignores them.
:::

When the user presses **Apply**, the widgets reload and the values go into the address, such as `filters[from]=2026-11-01`. Your team may share that link. If a value isn't valid, the field shows an error, and the widgets use their defaults.

Some features of a form need a record, so they don't work in filters. The panel refuses to start if a filter has:

- a `unique` rule.
- a server function that runs when a field changes.
- a form action.
- a select that creates or edits options, or opens a table.
- a condition that depends on itself, such as two fields that hide each other.

:::go
File uploads don't work in filters either.
:::

### Moving the filters into a dialog

If you have many filters, you may put them behind a **Filters** button by :rust[setting `HAS_FILTERS_IN_MODAL` to `true`]:go[calling `FiltersInModal`]. To remember what each user chose, :rust[set `SHOULD_PERSIST_FILTERS` to `true`]:go[call `PersistFilters`]. Both are off by default:

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/filters-in-modal]{meta='title="src/admin/reports.rs" preview="A Reports dashboard with a Filters button in its header instead of the filter fields."'}

::include[../../go/examples/shop/docs/widgets/dashboards/filters/admin/reports.go#widgets/dashboards/filters-in-modal]{meta='title="admin/reports.go"'}

The button shows how many filters are set. On a phone, the filters are always behind this button.

When you remember the filters, a user who comes back sees their last choice. Halogen keeps it in their browser, for each tenant. Filters in the address always win.

## Adding buttons to the header

A dashboard may have [actions](../actions/index.md) in its header. For example, an admin may cancel the orders that nobody paid for:

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/7]{meta='title="src/admin/reports.rs"'}

::include[../../go/examples/shop/docs/widgets/dashboards/actions/cancel_unpaid_orders.go#widgets/dashboards/7]{meta='title="admin/cancel_unpaid_orders.go"'}

:::warning
This action changes every order that matches, not only the ones the user may list. If your users have different [scopes](../users/authorization.md#scoping), apply the scope to the query before you update it.
:::

Then, add the action in the :rust[`header_actions`]:go[`HeaderActions`] method:

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/8]{meta='title="src/admin/reports.rs" preview="A Reports page with a Cancel unpaid orders button in its header, and a dialog that asks the user to confirm."'}

::include[../../go/examples/shop/docs/widgets/dashboards/actions/reports.go#widgets/dashboards/8]{meta='title="admin/reports.go"'}

The user confirms before the action runs, because it calls :rust[`requires_confirmation`]:go[`RequiresConfirmation`]. Halogen also checks that they may open the dashboard and run the action.

## Adding widgets from the panel [#panel-widgets]

Sometimes a widget comes from outside the dashboard, such as from a [plugin](../plugins/index.md). You may add it to the panel using :rust[`widget`, or `widget_with` to set options]:go[the `Widgets` method]:

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/panel-widget]{meta='title="src/admin/plugins/stock.rs"'}

::include[../../go/examples/shop/docs/widgets/dashboards/plugins/panel.go#widgets/dashboards/panel-widget]{meta='title="admin/plugins/stock.go"'}

These widgets appear on the home dashboard, after its own. If the dashboard already has the same widget, the panel's is left out. A panel without a home dashboard doesn't show them anywhere. These widgets can't read filters.

If you don't want one of them, leave it out in your dashboard using the :rust[`without`]:go[`WithoutPanelWidgets`] method:

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/without-panel-widget]{meta='title="src/admin/dashboard.rs"'}

::include[../../go/examples/shop/docs/widgets/dashboards/plugins/panel.go#widgets/dashboards/without-panel-widget]{meta='title="admin/dashboard.go"'}

## Widgets on resource pages [#resource-widgets]

You may also show widgets on the pages of a [resource](../resources/index.md). The :rust[`header_widgets`]:go[`HeaderWidgets`] method puts them above the content, and :rust[`footer_widgets`]:go[`FooterWidgets`] puts them below. In this example, the list of products starts with the stock levels:

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/widgets-1]{meta='title="src/admin/resources/products.rs" preview="Three stat cards, Active products showing 15, Low on stock showing 1 with Below 10 units, and Sold out showing 0."'}

::include[../../go/examples/shop/docs/widgets/dashboards/admin/products.go#widgets/dashboards/widgets-1]{meta='title="admin/products.go"'}

By default, a widget appears on the list, the edit page and the view page. The :rust[`on`]:go[`On`] method limits it to the pages you name. :rust[Call it once for each page.]:go[You may pass several pages.] The same widget can't be both above and below the content of one page.

Above a list, the widgets have a button that hides them, so the records stay in reach, and their charts are lower than on a dashboard. The browser remembers each user's choice. Until someone chooses, the widgets show on a wide screen and wait behind the button on a phone.

### Showing figures for one record

On the edit and view pages, :rust[`record_key`]:go[`RecordKey`] returns the key of the record in the address. In this example, a widget shows what one customer has ordered:

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/widgets-2]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/widgets/dashboards/admin/customers.go#widgets/dashboards/widgets-2]{meta='title="admin/customers.go"'}

The key is text, so turn it into a number if your model uses one. If your resource uses a slug in the address, you receive the slug.

### Following the list

A widget above a list doesn't follow the search or the tab by itself. It reloads each time they change, and :rust[`table_query`]:go[`TableQuery`] tells you what the user chose. In this example, the total follows the **Pending** tab:

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/table-query]{meta='title="src/admin/widgets/order_value.rs"'}

::include[../../go/examples/shop/docs/widgets/dashboards/admin/order_value.go#widgets/dashboards/table-query]{meta='title="admin/widgets/order_value.go"'}

You also receive the search, the filters and the sort. On a [nested resource](../resources/nested-resources.md), the scope already keeps to the records of the parent.

If a widget may be on several pages, :rust[`context.page()`]:go[`c.Page()`] tells you which one it is on. On a dashboard, :rust[it returns `None`]:go[its second value is `false`].

### Setting options on a resource

The [options of a widget](index.md#available-methods) work here too. In this example, users who may create products see the stock levels, which reload every minute:

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/widgets-3]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/widgets/dashboards/admin/admin_products.go#widgets/dashboards/widgets-3]{meta='title="admin/products.go"'}

## Table widgets [#table-widgets]

When the next step is to act on a record, show a table. A table widget uses the table of a resource, so you don't declare the columns again. You create one with :rust[`TableWidget::new`]:go[`widgets.NewTableWidget`] and the :rust[resource]:go[model of the resource]. In this example, the team packs the oldest orders first:

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/table-widgets-1]{meta='title="src/admin/widgets/orders_to_pack.rs" preview="A table headed To pack with six processing orders, oldest first, each with a Mark as shipped button and a menu."'}

::include[../../go/examples/shop/docs/widgets/dashboards/widgets/orders_to_pack.go#widgets/dashboards/table-widgets-1]{meta='title="admin/widgets/orders_to_pack.go"'}

The table keeps the scope of its resource, and only appears for users who may list the records.

To show the records by date instead, [put the resource's calendar on the dashboard](../tables/calendar.md#putting-a-calendar-on-a-dashboard).

The :rust[`record_actions`]:go[`RecordActions`] method adds the actions of each row. Without it, the table is for reading only. The buttons above the list, the bulk actions and the inline editing of cells don't come along.

After an action runs, the widget reloads and stays on the same page, sort and search. The badges in the menu are updated too.

### Choosing the columns

A widget often has less room than the list. The :rust[`columns`]:go[`Columns`] method chooses the columns, in the order you want them:

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/table-widgets-2]{meta='title="src/admin/widgets/recent_orders.rs" preview="A table of orders with three columns, the order number, the total and the date."'}

::include[../../go/examples/shop/docs/widgets/dashboards/widgets/tables.go#widgets/dashboards/table-widgets-2]{meta='title="admin/widgets/tables.go"'}

### Choosing the records

To show only some of the records, change the query using the :rust[`query_with`]:go[`QueryFunc`] method. The user can't leave this selection:

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/table-widgets-3]{meta='title="src/admin/widgets/large_orders.rs"'}

::include[../../go/examples/shop/docs/widgets/dashboards/widgets/tables.go#widgets/dashboards/table-widgets-3]{meta='title="admin/widgets/tables.go"'}

If the selection is only a starting point, open one of the [tabs](../tables/tabs-and-saved-views.md) of the list instead, using the :rust[`tab`]:go[`Tab`] method:

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/table-widgets-4]{meta='title="src/admin/widgets/pending_orders.rs"'}

::include[../../go/examples/shop/docs/widgets/dashboards/widgets/tables.go#widgets/dashboards/table-widgets-4]{meta='title="admin/widgets/tables.go"'}

Or, set a [filter](../tables/filters.md) using :rust[`filter`]:go[`Filter`], which takes its name and a value:

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/table-filter]{meta='title="src/admin/widgets/archived_products.rs"'}

::include[../../go/examples/shop/docs/widgets/dashboards/widgets/tables.go#widgets/dashboards/table-filter]{meta='title="admin/widgets/tables.go"'}

The user may choose another tab. When they change or clear a filter, Halogen replaces all the widget's default filters.

### Sorting the records

The table starts with the sort of the list. You may choose another using the :rust[`default_sort`]:go[`DefaultSort`] method. The column must be sortable:

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/table-widgets-5]{meta='title="src/admin/widgets/largest_orders.rs"'}

::include[../../go/examples/shop/docs/widgets/dashboards/widgets/tables.go#widgets/dashboards/table-widgets-5]{meta='title="admin/widgets/tables.go"'}

### Limiting the rows

You may set the number of rows on each page using the :rust[`per_page`]:go[`PerPage`] method. Choose a size that the resource offers, because any other makes the widget fail when it loads:

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/table-widgets-6]{meta='title="src/admin/widgets/orders.rs"'}

::include[../../go/examples/shop/docs/widgets/dashboards/widgets/tables.go#widgets/dashboards/table-widgets-6]{meta='title="admin/widgets/tables.go"'}

:::go
A size of zero or less is ignored, and the table keeps the size of the list.
:::

For a short list, such as the last five orders, use the :rust[`limit`]:go[`Limit`] method:

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/table-widgets-7]{meta='title="src/admin/widgets/latest_orders.rs" preview="A table headed Latest orders with the five newest orders and no pager."'}

::include[../../go/examples/shop/docs/widgets/dashboards/widgets/tables.go#widgets/dashboards/table-widgets-7]{meta='title="admin/widgets/tables.go"'}

There is no pager below it. If the table has a summary, it still covers every matching record, not only the rows you see.

To keep the size of the page and only remove the pager, use the :rust[`without_pagination`]:go[`WithoutPagination`] method:

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/without-pagination]{meta='title="src/admin/widgets/orders.rs"'}

::include[../../go/examples/shop/docs/widgets/dashboards/widgets/tables.go#widgets/dashboards/without-pagination]{meta='title="admin/widgets/tables.go"'}

### Several tables on one page

Each table has its own search, sort, filters and page in the address, such as `orders-to-pack[page]=2`. Two tables on one dashboard don't change each other, and a shared link opens both as they were.

## Available methods

:::go
In a test, `Declared(ctx)` returns the dashboard as the browser receives it, but without its address and its widgets.
:::

### Dashboard

| Option | Rust | Go | Does |
|---|---|---|---|
| Registration | `Panel::dashboard` | `Panel.Dashboards` | Adds a dashboard to the panel. |
| Address | `SLUG` | `NewDashboard` | Sets the slug. An empty one is the home page. |
| Title | `title` | `Title` | Names the page. |
| Widgets | `widgets` | `Widgets` | Lists the widgets, in order. |
| Access | `authorize` | `VisibleFor` | Decides who may open the page. |
| Name of the check | `OWNER` | None | Lets `authorize_with` answer the check. |
| Link | None | `URL`, `URLIn` | Returns the address of the page. |
| Menu name | `navigation_label` | `NavigationLabel` | Sets another name in the menu. |
| Menu icon | `NAVIGATION_ICON` | `NavigationIcon` | Sets the icon. |
| Open icon | `NAVIGATION_ACTIVE_ICON` | None | Sets the icon while the page is open. |
| Menu group | `navigation_group` | `NavigationGroup` | Puts the item in a group. |
| Menu parent | `NAVIGATION_PARENT_ITEM` | None | Places the item under another. |
| Menu position | `NAVIGATION_SORT` | `NavigationSort` | Orders the item, lowest first. |
| No menu item | `SHOULD_REGISTER_NAVIGATION` | `WithoutNavigation` | Leaves the item out and keeps the page. |
| Cluster | `CLUSTER` | `Cluster` | Moves the page into a cluster. |
| Columns | `columns` | `Columns`, `ResponsiveColumns` | Sets the columns of the grid. |
| Filters | `Filters`, `filters` | `Filters` | Adds a form that all widgets read. |
| Filters in a dialog | `HAS_FILTERS_IN_MODAL` | `FiltersInModal` | Moves the form behind a button. |
| Remembered filters | `SHOULD_PERSIST_FILTERS` | `PersistFilters` | Restores the user's last filters. |
| Header | `header_actions` | `HeaderActions` | Adds actions to the header. |
| Without a panel's widget | `Widgets::without` | `WithoutPanelWidgets` | Leaves out a widget that the panel adds. |
| Panel's widgets | `Panel::widget`, `widget_with` | `Panel.Widgets` | Adds widgets to the home dashboard. |
| Schema | None | `Declared` | Returns the page as the browser receives it, without its address and widgets. |
| Home address | `Panel::home_url`, `home_url_with` | `Panel.HomeURL`, `HomeURLFunc` | Opens another page first. |

### Placing a widget

| Option | Rust | Go | Does |
|---|---|---|---|
| Width | `column_span` | `ColumnSpan`, `ResponsiveColumnSpan` | Sets the columns the widget takes. |
| Whole row | `column_span_full` | `ColumnSpanFull` | Takes the row at every size. |
| Small screens | `visible_from` | `VisibleFrom` | Hides the widget until the grid is wide enough. |
| Resource pages | `header_widgets`, `footer_widgets` | `HeaderWidgets`, `FooterWidgets` | Shows widgets above or below the content. |
| Chosen pages | `on` | `On` | Limits the widget to some of the pages. |

### Table widget

| Option | Rust | Go | Does |
|---|---|---|---|
| Table | `TableWidget::new` | `NewTableWidget` | Shows the table of a resource. |
| Row actions | `record_actions` | `RecordActions` | Adds the actions of each row. |
| Columns | `columns` | `Columns` | Chooses the columns and their order. |
| Records | `query_with` | `QueryFunc` | Narrows the records for good. |
| Tab | `tab` | `Tab` | Opens a tab to start with. |
| Filter | `filter` | `Filter` | Sets a filter to start with. |
| Sort | `default_sort` | `DefaultSort` | Sets the sort to start with. |
| Page size | `per_page` | `PerPage` | Sets the rows on each page. |
| Limit | `limit` | `Limit` | Shows the first rows, without a pager. |
| No pager | `without_pagination` | `WithoutPagination` | Shows the first page, without a pager. |
