---
title: Dashboards
description: Arrange widgets on your panel's home page and on pages of their own, with shared filters and actions.
---

## Introduction

A dashboard is a page of [widgets](index.md). Most panels have one as their home page, which your team sees after they sign in. This one shows the shop's figures above two charts:

::include[../../rust/examples/shop/src/admin/dashboard.rs#widgets/dashboards/1]{meta='title="src/admin/dashboard.rs" preview="A dashboard with four stat cards above an area chart of revenue per week beside a doughnut of orders by status."'}

::include[../../go/examples/shop/admin/dashboard.go#widgets/dashboards/1]{meta='title="admin/dashboard.go"'}

::include[../../php/examples/shop/app/Admin/Dashboards/ShopDashboard.php#widgets/dashboards/1]{meta='title="app/Admin/Dashboards/ShopDashboard.php"'}

:rust[The dashboard is a type that implements `PanelPage` and `Dashboard`. Its `widgets` method adds each widget, and they appear in that order.]:go[You create a dashboard by passing its slug to `NewDashboard`. The `Widgets` method takes the widgets, and they appear in that order.]:php[A dashboard is a class that extends `Dashboard`. Its `widgets` method returns the widgets, and they appear in that order.] An empty slug makes the dashboard the home page.

You may write a home page with a command. It also writes a widget that counts the records of your panel's first resources, so that the page isn't empty:

:::rust
```sh
laravel make:halogen-dashboard Shop --home
```
:::

:::go
```sh
laravel make:halogen-dashboard Shop --home
```
:::

:::php
```sh
php artisan make:halogen-dashboard Shop --home
```
:::

The page is headed "Dashboard", unless you set another :rust[`title`]:go[`Title`]:php[`title`]. Its item is always the first one in the menu:rust[, and every user sees it]:go[, and every user sees it]. The item has the same name as the page. To give it a shorter one, use :rust[`navigation_label`]:go[`NavigationLabel`]:php[`navigationLabel`].

## Adding another dashboard

A panel may have as many dashboards as you need. :rust[Give each of the others a slug, which becomes its address, and a title.]:go[Give each of the others a slug, which becomes its address, and a title.]:php[Each of the others has a slug, which becomes its address, and a title. Halogen takes both from the name of the class.] The same command writes one if you leave out `--home`. In this example, the reports are at `/admin/reports`, and only admins may open them:

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/3]{meta='title="src/admin/reports.rs"'}

::include[../../go/examples/shop/docs/widgets/dashboards/reports/reports.go#widgets/dashboards/3]{meta='title="admin/reports.go"'}

::include[../../php/examples/shop/docs/app/Widgets/Dashboards/ReportsDashboard.php#widgets/dashboards/3]{meta='title="app/Admin/Dashboards/ReportsDashboard.php"'}

:rust[The command registers the dashboard on your panel. If you wrote the file yourself, add it:]:go[The command registers the dashboard on your panel. If you wrote the file yourself, add it:]:php[Your panel finds the dashboards in `app/Admin/Dashboards`. If yours is somewhere else, register it on the panel:]

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/register]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/widgets/dashboards/reports/panel.go#widgets/dashboards/register]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Widgets/Dashboards/AdminPanelProvider.php#widgets/dashboards/register]{meta='title="app/Providers/AdminPanelProvider.php"'}

:rust[If a dashboard with a slug has no title, the panel refuses to start. ]:go[If a dashboard with a slug has no title, the panel refuses to start. ]:php[To choose your own, add `#[Slug]` or a `title` method. ]A title may also be a label from your [translations](../panels/languages.md).

:rust[By default, everyone who may open the panel may open its dashboards. The `authorize` method narrows that.]:go[By default, everyone who may open the panel may open its dashboards. The `VisibleFor` method narrows that.]:php[The `ability` method names the ability that a user needs to open the dashboard. To check a policy, name its model in `abilityModel`.] Other users get no link in the menu, and the address answers with a 403 page.

:::rust
You may answer this check with the panel's [`authorize_with`](../users/authorization.md#answering-before-the-policies) instead, for example from roles that you store. For that, the check needs a name. By default, `OWNER` is empty and the check has none. In this example, it is `ReportsDashboard::authorize`:

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/owner]{meta='title="src/admin/reports.rs"'}
:::

### Changing the menu item

A dashboard with a slug gets its own item in the menu, named after its title. You may change this item, as the reports above do:

- :rust[`navigation_label`]:go[`NavigationLabel`]:php[`navigationLabel`] sets another name for the item.
- :rust[`NAVIGATION_ICON`]:go[`NavigationIcon`]:php[The `icon` of `#[Navigation]`] sets its icon.
- :rust[`navigation_group`]:go[`NavigationGroup`]:php[Its `group`] puts it in a [group](../panels/navigation.md#declare-navigation-groups).
- :rust[`NAVIGATION_SORT`]:go[`NavigationSort`]:php[Its `sort`] sets its position, lowest first.

To leave the item out, :rust[set `SHOULD_REGISTER_NAVIGATION` to `false`]:go[call `WithoutNavigation`]:php[return `false` from `hasNavigation`]. The page keeps its address, so you may still link to it.

:::go
To build that link, call `ReportsDashboard().URL(ctx)` while you handle a request of the same panel. From anywhere else, pass the panel to `URLIn(ctx, panel)`. Both return an error if they can't build the address.
:::

:::rust
You may also show a different icon while the page is open using `NAVIGATION_ACTIVE_ICON`, or place the item under another one using `NAVIGATION_PARENT_ITEM`.
:::

:::php
To build that link, call `ReportsDashboard::url()`. You may also show a different icon while the page is open using `navigationActiveIcon`, or place the item under another one using `navigationParentItem`.
:::

If the dashboard belongs with other pages, you may add it to a [cluster](../panels/navigation.md#clusters) using :rust[`CLUSTER`]:go[`Cluster`]:php[`cluster`]. Its address and its menu item then move into the cluster, so leave the group out. The home page can't be in a cluster.

### Opening another page first

You don't need a home dashboard. If your team starts with the orders, you may send them there instead:

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/9]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/widgets/dashboards/home/panel.go#widgets/dashboards/9]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Languages/Snippets.php#widgets/dashboards/9]{meta='title="app/Providers/AdminPanelProvider.php"'}

:rust[`home_url_with`]:go[`HomeURLFunc`]:php[`homeUrlUsing`] receives the user, so different people may start on different pages. In a panel with tenants, the address belongs to the current tenant.

If the address is fixed, such as another website, pass it to :rust[`home_url`]:go[`HomeURL`]:php[`homeUrl`]. A panel can't have both a home dashboard and a home address.

### The page you get without a dashboard

If a panel has neither a home dashboard nor a home address, Halogen draws the first page itself. It follows what the panel has and what the user may open:

- **Recently opened** lists up to five records that the user opened last in this browser, with the time. A record shows only while its resource is in the menu. Each panel has its own list, and so does each tenant.
- Each page of the menu has a card, under its group and in the menu's order. A card also has a **New** button if the user may create a record there.

The page counts no records, so it costs no query of its own.

While a panel has no resource and no page of its own, the page shows the commands that write the first one and a dashboard, and the file that decides who can log in. The guide appears in every environment, and goes away once you register a resource or a page. The profile and a tenant's own pages don't count.

If a policy hides a resource from you, its card is missing. In debug mode, the page names each such resource and the policy's method to check. It doesn't name a resource that you left out of the menu, or any resource if you [build the menu yourself](../panels/navigation.md#building-the-menu-for-each-user). Without debug mode, the server sends neither.

## Arranging the widgets [#grid]

Stats and tables take the whole row. Charts and custom widgets share a row: two from `42rem`, and up to three from `64rem`. Halogen divides them so that every row is full. Of five charts, two share the first row and three the second, and four make two rows of two. The widths are those of the page beside the sidebar, not of the window.

You may set the number of columns yourself using the :rust[`columns`]:go[`Columns` or `ResponsiveColumns`]:php[`columns`] method, and the width of a widget using :rust[`column_span`]:go[`ColumnSpan`]:php[`columnSpan`]. In this example, the revenue takes two of three columns:

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/2]{meta='title="src/admin/dashboard.rs" preview="A dashboard whose revenue chart is twice as wide as the doughnut of orders by status beside it."'}

::include[../../go/examples/shop/docs/widgets/dashboards/columns/dashboard.go#widgets/dashboards/2]{meta='title="admin/dashboard.go"'}

::include[../../php/examples/shop/docs/app/Widgets/Columns/ShopDashboard.php#widgets/dashboards/2]{meta='title="app/Admin/Dashboards/ShopDashboard.php"'}

:rust[Pass a number to `columns`, such as `3`, for the most columns that the grid may have.]:go[Pass a number to `Columns`, such as `3`, for the most columns that the grid may have.]:php[Return a number from `columns`, such as `3`, for the most columns that the grid may have.] Halogen uses fewer when they don't fit, because each column stays at least 14rem wide.

With a number of your own, each widget keeps its column, and only a widget alone in its row fills it.

For exact control, give a number for each size, as in this example, which has one column until there is room for three. The sizes measure the grid itself, not the screen.

### Changing the width with the screen

You may do the same with the width of a widget:rust[, by passing the sizes to `column_span`]:go[ using the `ResponsiveColumnSpan` method]:php[, by passing the sizes to `columnSpan`]. In this example, the grid has four columns. The revenue takes the whole row until the grid is wide, then three columns. The order statuses don't appear on small screens at all:

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/responsive-spans]{meta='title="src/admin/dashboard.rs"'}

::include[../../go/examples/shop/docs/widgets/dashboards/columns/dashboard.go#widgets/dashboards/responsive-spans]{meta='title="admin/dashboard.go"'}

::include[../../php/examples/shop/docs/app/Widgets/Placed/WideDashboard.php#widgets/dashboards/responsive-spans]{meta='title="app/Admin/Dashboards/ShopDashboard.php"'}

:::rust
You import `ColumnSpan` from `halogen::schema`, and the others from `halogen::widgets`.
:::

:::warning
The :rust[`visible_from`]:go[`VisibleFrom`]:php[`visibleFrom`] method only hides the widget from view, and stats and tables still load their data. To keep figures from a user, use :rust[`visible_for`]:go[`VisibleFor`]:php[`visibleFor`] instead.
:::

To take the whole row at every size, use the :rust[`column_span_full`]:go[`ColumnSpanFull`]:php[`columnSpanFull`] method.

## Sharing filters between widgets

If several widgets answer the same question, you may put one set of filters above them. First, write a :rust[type]:go[type]:php[class] for the values. In this example, the team may choose the days and a category. Without a choice, the days end today in the user's [time zone](../panels/languages.md#time-zones):

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/4]{meta='title="src/admin/widgets/report_filters.rs"'}

::include[../../go/examples/shop/docs/widgets/dashboards/filters/widgets/report_filters.go#widgets/dashboards/4]{meta='title="admin/widgets/report_filters.go"'}

::include[../../php/examples/shop/docs/app/Widgets/Filters/ReportFilters.php#widgets/dashboards/4]{meta='title="app/Admin/Dashboards/ReportFilters.php"'}

:rust[Then, build the form in the `filters` method of the dashboard:]:go[Then, build the form in the `Filters` method of the dashboard:]:php[Then, name the class in `$filters`, and build the form in the `filtersForm` method of the dashboard:]

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/5]{meta='title="src/admin/reports.rs" preview="A Reports dashboard with a Days range and a Category select above a bar chart of revenue per day and two stat cards."'}

::include[../../go/examples/shop/docs/widgets/dashboards/filters/admin/reports.go#widgets/dashboards/5]{meta='title="admin/reports.go"'}

::include[../../php/examples/shop/docs/app/Widgets/Filters/ReportsDashboard.php#widgets/dashboards/5]{meta='title="app/Admin/Dashboards/ReportsDashboard.php"'}

You may use the same [fields](../forms/index.md) as in any other form. The category select reads another model, so register the resource of that model on the panel.

Finally, read the values in each widget:

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/6]{meta='title="src/admin/widgets/daily_revenue.rs"'}

::include[../../go/examples/shop/docs/widgets/dashboards/filters/widgets/daily_revenue.go#widgets/dashboards/6]{meta='title="admin/widgets/daily_revenue.go"'}

::include[../../php/examples/shop/docs/app/Widgets/Filters/DailyRevenue.php#widgets/dashboards/6]{meta='title="app/Admin/Widgets/DailyRevenue.php"'}

The other widget reads the category. If the user hasn't chosen one, it counts every product:

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/filtered-stock]{meta='title="src/admin/widgets/stock_levels.rs"'}

::include[../../go/examples/shop/docs/widgets/dashboards/filters/widgets/stock_levels.go#widgets/dashboards/filtered-stock]{meta='title="admin/widgets/stock_levels.go"'}

::include[../../php/examples/shop/docs/app/Widgets/Filters/StockLevels.php#widgets/dashboards/filtered-stock]{meta='title="app/Admin/Widgets/StockLevels.php"'}

:::rust
Each widget on this dashboard names the filters in its `Filters` type. For a dashboard without filters, use `()`.
:::

:::go
A widget names the filters in the type of its context. For a dashboard without filters, use `struct{}`. A widget with `struct{}` also works on a dashboard with filters, and ignores them.
:::

:::php
Each widget on this dashboard names the filters in its `@extends` tag, so your editor and PHPStan know the type of `$context->filters`.
:::

When the user presses **Apply**, the widgets reload and the values go into the address, such as `filters[from]=2026-11-01`. Your team may share that link. If a value isn't valid, the field shows an error, and the widgets use their defaults.

Some features of a form need a record, so they don't work in filters. :rust[The panel refuses to start if a filter has:]:go[The panel refuses to start if a filter has:]:php[The panel shows an error while `APP_DEBUG` is on if a filter has:]

- a `unique` rule
- a server function that runs when a field changes
- a form action
- a select that creates or edits options, or opens a table
- a condition that depends on itself, such as two fields that hide each other

:::go
File uploads don't work in filters either.
:::

:::php
File uploads don't work in filters either.
:::

### Choosing a period [#period]

Instead of two dates, you may offer a few periods in a select, such as the last 7 or 30 days. The address holds the name of the period, so a saved link always covers the days up to today. First, write :rust[an enum]:go[a type]:php[an enum] for the periods, and turn the choice into a first and a last day:

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/period-filters]{meta='title="src/admin/widgets/sales_filters.rs"'}

::include[../../go/examples/shop/docs/widgets/dashboards/period/widgets/sales_filters.go#widgets/dashboards/period-filters]{meta='title="admin/widgets/sales_filters.go"'}

::include[../../php/examples/shop/docs/app/Widgets/Period/Period.php#widgets/dashboards/period-filters]{meta='title="app/Admin/Dashboards/Period.php"'}

::include[../../php/examples/shop/docs/app/Widgets/Period/SalesFilters.php#widgets/dashboards/period-filters]{meta='title="app/Admin/Dashboards/SalesFilters.php"'}

Then, show the periods in a select:

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/period-select]{meta='title="src/admin/sales.rs"'}

::include[../../go/examples/shop/docs/widgets/dashboards/period/admin/sales.go#widgets/dashboards/period-select]{meta='title="admin/sales.go"'}

::include[../../php/examples/shop/docs/app/Widgets/Period/SalesDashboard.php#widgets/dashboards/period-select]{meta='title="app/Admin/Dashboards/SalesDashboard.php"'}

Finally, give the same two days to each figure. In this example, the [stat](stats.md#given-days) counts the orders of the period and compares them with as many days before, and the line shows each day:

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/period-stat]{meta='title="src/admin/widgets/sales_overview.rs"'}

::include[../../go/examples/shop/docs/widgets/dashboards/period/widgets/sales_overview.go#widgets/dashboards/period-stat]{meta='title="admin/widgets/sales_overview.go"'}

::include[../../php/examples/shop/docs/app/Widgets/Period/SalesOverview.php#widgets/dashboards/period-stat]{meta='title="app/Admin/Widgets/SalesOverview.php"'}

### Moving the filters into a dialog

If you have many filters, you may put them behind a **Filters** button by :rust[setting `HAS_FILTERS_IN_MODAL` to `true`]:go[calling `FiltersInModal`]:php[returning `true` from `hasFiltersInModal`]. To remember what each user chose, :rust[set `SHOULD_PERSIST_FILTERS` to `true`]:go[call `PersistFilters`]:php[return `true` from `shouldPersistFilters`]. Both are off by default:

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/filters-in-modal]{meta='title="src/admin/reports.rs" preview="A Reports dashboard with a Filters button in its header instead of the filter fields."'}

::include[../../go/examples/shop/docs/widgets/dashboards/filters/admin/reports.go#widgets/dashboards/filters-in-modal]{meta='title="admin/reports.go"'}

::include[../../php/examples/shop/docs/app/Widgets/Filters/Remembered/ReportsDashboard.php#widgets/dashboards/filters-in-modal]{meta='title="app/Admin/Dashboards/ReportsDashboard.php"'}

The button shows how many filters are set. On a phone, the filters are always behind this button.

If you remember the filters, a user who comes back sees their last choice. It's kept in their browser, for each tenant. Filters in the address always win.

## Adding buttons to the header

A dashboard may have [actions](../actions/index.md) in its header. For example, an admin may cancel the orders that nobody paid for:

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/7]{meta='title="src/admin/reports.rs"'}

::include[../../go/examples/shop/docs/widgets/dashboards/actions/cancel_unpaid_orders.go#widgets/dashboards/7]{meta='title="admin/cancel_unpaid_orders.go"'}

::include[../../php/examples/shop/docs/app/Widgets/Actions/CancelUnpaidOrders.php#widgets/dashboards/7]{meta='title="app/Admin/Actions/CancelUnpaidOrders.php"'}

:::warning
This action changes every order that matches, not only the ones the user may list. If your users have different [scopes](../users/authorization.md#scoping), apply the scope to the query before you update it.
:::

Then, add the action in the :rust[`header_actions`]:go[`HeaderActions`]:php[`headerActions`] method:

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/8]{meta='title="src/admin/reports.rs" preview="A Reports page with a Cancel unpaid orders button in its header, and a dialog that asks the user to confirm."'}

::include[../../go/examples/shop/docs/widgets/dashboards/actions/reports.go#widgets/dashboards/8]{meta='title="admin/reports.go"'}

::include[../../php/examples/shop/docs/app/Widgets/Actions/ReportsDashboard.php#widgets/dashboards/8]{meta='title="app/Admin/Dashboards/ReportsDashboard.php"'}

The user confirms before the action runs, because it calls :rust[`requires_confirmation`]:go[`RequiresConfirmation`]:php[`requiresConfirmation`]. Halogen also checks that they may open the dashboard and run the action.

## Adding widgets from the panel [#panel-widgets]

Sometimes a widget comes from outside the dashboard, such as from a [plugin](../plugins/index.md). You may add it to the panel using :rust[`widget`, or `widget_with` to set options]:go[the `Widgets` method]:php[its `widgets` method]:

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/panel-widget]{meta='title="src/admin/plugins/stock.rs"'}

::include[../../go/examples/shop/docs/widgets/dashboards/plugins/panel.go#widgets/dashboards/panel-widget]{meta='title="admin/plugins/stock.go"'}

::include[../../php/examples/shop/docs/app/Widgets/Added/AdminPanelProvider.php#widgets/dashboards/panel-widget]{meta='title="app/Providers/AdminPanelProvider.php"'}

These widgets appear on the home dashboard, after its own. If the dashboard already has the same widget, the panel's is left out. They can't read filters. :rust[A panel without a home dashboard doesn't show them anywhere.]:go[A panel without a home dashboard doesn't show them anywhere.]:php[A panel without a home dashboard doesn't show a plugin's widgets anywhere, and doesn't start if you add one yourself.]

If you don't want one of them, you may leave it out of your dashboard using the :rust[`without`]:go[`WithoutPanelWidgets`]:php[`withoutPanelWidgets`] method:

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/without-panel-widget]{meta='title="src/admin/dashboard.rs"'}

::include[../../go/examples/shop/docs/widgets/dashboards/plugins/panel.go#widgets/dashboards/without-panel-widget]{meta='title="admin/dashboard.go"'}

::include[../../php/examples/shop/docs/app/Widgets/Added/ShopDashboard.php#widgets/dashboards/without-panel-widget]{meta='title="app/Admin/Dashboards/ShopDashboard.php"'}

## Letting users arrange the dashboard [#layouts]

You may let each user arrange a dashboard for themselves. The header then has a **Customize** button, which lets the user drag the widgets into another order, change how wide each one is, remove the ones they don't need and add them back. Each change is saved at once. **Reset** brings back the dashboard that you declared.

With a keyboard or on a phone, the menu of each widget has the same choices.

The layout belongs to one user and one dashboard, so nobody else's page changes. In a panel with tenants, each tenant has its own. A widget that a policy hides from the user appears neither on the page nor among those to add.

Halogen keeps the layouts in your database. The installer writes :rust[the model and its migration]:go[the migration]:php[a panel that keeps them, and the migration] when you pass `--dashboard-layouts`:

:::rust
```sh
laravel halogen:install --dashboard-layouts
laravel migrate
```
:::

:::go
```sh
laravel halogen:install --dashboard-layouts
laravel migrate
```
:::

:::php
```sh
php artisan halogen:install --dashboard-layouts
php artisan migrate
```

If you have a panel already, publish the migration alone:

```sh
php artisan vendor:publish --tag=halogen-dashboard-layouts-migrations
```
:::

Then turn the layouts on for your panel using :rust[`dashboard_layouts`. Pass it your model:]:go[`DashboardLayouts`. Pass the name of the table to `dashboardlayouts.New`:]:php[`dashboardLayouts`:]

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/layouts]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/widgets/dashboards/layouts/panel.go#widgets/dashboards/layouts]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Widgets/Arranged/AdminPanelProvider.php#widgets/dashboards/layouts]{meta='title="app/Providers/AdminPanelProvider.php"'}

If you add a widget to your code later, it appears in the place where you declare it, for the users who have a layout too. If you rename one, its place and its width are lost.

### Offering a widget without showing it

Some widgets matter to a few people only. Use the :rust[`hidden_by_default`]:go[`HiddenByDefault`]:php[`hiddenByDefault`] method to leave one out until a user adds it:

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/hidden-by-default]{meta='title="src/admin/dashboard.rs"'}

::include[../../go/examples/shop/docs/widgets/dashboards/layouts/panel.go#widgets/dashboards/hidden-by-default]{meta='title="admin/dashboard.go"'}

::include[../../php/examples/shop/docs/app/Widgets/Arranged/ShopDashboard.php#widgets/dashboards/hidden-by-default]{meta='title="app/Admin/Dashboards/ShopDashboard.php"'}

The page loads no data for a widget that it leaves out. :rust[The panel doesn't start]:go[The panel doesn't start]:php[The panel reports an error] if nobody could add the widget, such as on a resource's page.

### Keeping a dashboard the same for everyone [#one-layout]

If your team reads a dashboard together, everyone should see the same page. :rust[Set `HAS_LAYOUTS` to `false`]:go[Call `WithoutLayouts`]:php[Return `false` from `hasLayouts`] on it:

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/without-layouts]{meta='title="src/admin/reports.rs"'}

::include[../../go/examples/shop/docs/widgets/dashboards/layouts/panel.go#widgets/dashboards/without-layouts]{meta='title="admin/reports.go"'}

::include[../../php/examples/shop/docs/app/Widgets/Arranged/ReportsDashboard.php#widgets/dashboards/without-layouts]{meta='title="app/Admin/Dashboards/ReportsDashboard.php"'}

## Widgets on resource pages [#resource-widgets]

You may also show widgets on the pages of a [resource](../resources/index.md). The :rust[`header_widgets`]:go[`HeaderWidgets`]:php[`headerWidgets`] method puts them above the content, and :rust[`footer_widgets`]:go[`FooterWidgets`]:php[`footerWidgets`] puts them below. In this example, the list of products starts with the stock levels:

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/widgets-1]{meta='title="src/admin/resources/products.rs" preview="Three stat cards, Active products showing 15, Low on stock showing 1 with Below 10 units, and Sold out showing 0."'}

::include[../../go/examples/shop/docs/widgets/dashboards/admin/products.go#widgets/dashboards/widgets-1]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/Widgets/OnResources/ProductResource.php#widgets/dashboards/widgets-1]{meta='title="app/Admin/ProductResource.php"'}

::include[../../php/examples/shop/docs/app/Widgets/OnResources/StockLevels.php#widgets/dashboards/widgets-1]{meta='title="app/Admin/Widgets/StockLevels.php"'}

By default, a widget appears on the list, the edit page and the view page. The :rust[`on`]:go[`On`]:php[`on`] method limits it to the pages you name. :rust[Call it once for each page.]:go[You may pass several pages.]:php[You may pass several pages.] The same widget can't be both above and below the content of one page.

Above a list, the charts are lower than on a dashboard, and a button hides the widgets to bring the records closer. The browser remembers each user's choice. Until someone chooses, the widgets show on a wide screen and wait behind the button on a phone.

### Showing figures for one record

:rust[On the edit and view pages, `record_key` returns the key of the record in the address.]:go[On the edit and view pages, `RecordKey` returns the key of the record in the address.]:php[On the edit and view pages, `$context->record()` returns the record. Pass it the class of the model.] In this example, a widget shows what one customer has ordered:

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/widgets-2]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/widgets/dashboards/admin/customers.go#widgets/dashboards/widgets-2]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/app/Widgets/OnResources/CustomerOrders.php#widgets/dashboards/widgets-2]{meta='title="app/Admin/Widgets/CustomerOrders.php"'}

::include[../../php/examples/shop/docs/app/Widgets/OnResources/CustomerResource.php#widgets/dashboards/widgets-2]{meta='title="app/Admin/CustomerResource.php"'}

:::rust
The key is text, so turn it into a number if your model uses one. If your resource uses a slug in the address, you receive the slug.
:::

:::go
The key is text, so turn it into a number if your model uses one. If your resource uses a slug in the address, you receive the slug.
:::

### Following the list

A widget above a list doesn't follow the search or the tab by itself. It reloads each time they change, and :rust[`table_query`]:go[`TableQuery`]:php[`tableQuery`] tells you what the user chose. In this example, the total follows the **Pending** tab:

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/table-query]{meta='title="src/admin/widgets/order_value.rs"'}

::include[../../go/examples/shop/docs/widgets/dashboards/admin/order_value.go#widgets/dashboards/table-query]{meta='title="admin/widgets/order_value.go"'}

::include[../../php/examples/shop/docs/app/Widgets/OnResources/OrderValue.php#widgets/dashboards/table-query]{meta='title="app/Admin/Widgets/OrderValue.php"'}

You also receive the search, the filters and the sort. On a [nested resource](../resources/nested-resources.md), the scope already keeps to the records of the parent.

If a widget may be on several pages, :rust[`context.page()`]:go[`c.Page()`]:php[`$context->page`] tells you which one it is on. On a dashboard, :rust[it returns `None`]:go[its second value is `false`]:php[it is `null`].

### Setting options on a resource

The [options of a widget](index.md#available-methods) work here too. In this example, users who may create products see the stock levels, which reload every minute:

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/widgets-3]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/widgets/dashboards/admin/admin_products.go#widgets/dashboards/widgets-3]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/Widgets/OnResources/Options/ProductResource.php#widgets/dashboards/widgets-3]{meta='title="app/Admin/ProductResource.php"'}

## Table widgets [#table-widgets]

If your team has to act on the records, show them in a table. A table widget uses the table of a resource, so you don't declare the columns again. :rust[You create one with `TableWidget::new` and the resource.]:go[You create one with `widgets.NewTableWidget` and the model of the resource.]:php[You create one by extending `TableWidget` and naming the resource in `$resource`.] In this example, the team packs the oldest orders first:

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/table-widgets-1]{meta='title="src/admin/widgets/orders_to_pack.rs" preview="A table headed To pack with six processing orders, oldest first, each with a Mark as shipped button and a menu."'}

::include[../../go/examples/shop/docs/widgets/dashboards/widgets/orders_to_pack.go#widgets/dashboards/table-widgets-1]{meta='title="admin/widgets/orders_to_pack.go"'}

::include[../../php/examples/shop/docs/app/Widgets/OrdersToPack.php#widgets/dashboards/table-widgets-1]{meta='title="app/Admin/Widgets/OrdersToPack.php"'}

The table keeps the scope of its resource, and only appears for users who may list the records.

The :rust[`record_actions`]:go[`RecordActions`]:php[`recordActions`] method adds the actions of each row. Without it, the table is for reading only. The buttons above the list, the bulk actions and the inline editing of cells don't come along.

**Open the list** above the table leads to the resource's list, with the tab, the search, the sort and the filters that the widget shows. It isn't there if the list can't show the same records, because the widget [changes the query](#choosing-the-records) or the resource has no list of its own.

Clicking a row opens the record's edit page, or its view page if the user may only view it. If the resource's table [sends its rows to another address](../tables/layout.md#choosing-what-a-click-does), the widget does the same.

After an action runs, the widget reloads and stays on the same page, sort and search. The badges in the menu are updated too.

To show the records by date instead, [put the resource's calendar on the dashboard](../tables/calendar.md#putting-a-calendar-on-a-dashboard). To show them in a row for each person or room, [use its planner](../tables/planner.md#putting-a-planner-on-a-dashboard).

### Choosing the columns

A widget often has less room than the list. The :rust[`columns`]:go[`Columns`]:php[`columns`] method chooses the columns, in the order you want them:

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/table-widgets-2]{meta='title="src/admin/widgets/recent_orders.rs" preview="A table of orders with three columns, the order number, the total and the date."'}

::include[../../go/examples/shop/docs/widgets/dashboards/widgets/tables.go#widgets/dashboards/table-widgets-2]{meta='title="admin/widgets/tables.go"'}

::include[../../php/examples/shop/docs/app/Widgets/Tables/RecentOrders.php#widgets/dashboards/table-widgets-2]{meta='title="app/Admin/Widgets/RecentOrders.php"'}

### Choosing the records

To show only some of the records, change the query using the :rust[`scope`]:go[`Scope`]:php[`queryUsing`] method. The user can't leave this selection. It needs a model, so a resource on a [custom data source](../resources/custom-data-sources.md) uses a filter instead:

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/table-widgets-3]{meta='title="src/admin/widgets/large_orders.rs"'}

::include[../../go/examples/shop/docs/widgets/dashboards/widgets/tables.go#widgets/dashboards/table-widgets-3]{meta='title="admin/widgets/tables.go"'}

::include[../../php/examples/shop/docs/app/Widgets/Tables/LargeOrders.php#widgets/dashboards/table-widgets-3]{meta='title="app/Admin/Widgets/LargeOrders.php"'}

If the selection is only a starting point, open one of the [tabs](../tables/tabs-and-saved-views.md) of the list instead, using the :rust[`tab`]:go[`Tab`]:php[`tab`] method:

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/table-widgets-4]{meta='title="src/admin/widgets/pending_orders.rs"'}

::include[../../go/examples/shop/docs/widgets/dashboards/widgets/tables.go#widgets/dashboards/table-widgets-4]{meta='title="admin/widgets/tables.go"'}

::include[../../php/examples/shop/docs/app/Widgets/Tables/PendingOrders.php#widgets/dashboards/table-widgets-4]{meta='title="app/Admin/Widgets/PendingOrders.php"'}

Or, set a [filter](../tables/filters.md) using :rust[`filter`]:go[`Filter`]:php[`filter`], which takes its name and a value:

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/table-filter]{meta='title="src/admin/widgets/archived_products.rs"'}

::include[../../go/examples/shop/docs/widgets/dashboards/widgets/tables.go#widgets/dashboards/table-filter]{meta='title="admin/widgets/tables.go"'}

::include[../../php/examples/shop/docs/app/Widgets/Tables/ArchivedProducts.php#widgets/dashboards/table-filter]{meta='title="app/Admin/Widgets/ArchivedProducts.php"'}

The user may choose another tab. When they change or clear a filter, all the filters that you set here are replaced.

### Sorting the records

The table starts with the sort of the list. You may choose another using the :rust[`default_sort`]:go[`DefaultSort`]:php[`defaultSort`] method. The column must be sortable:

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/table-widgets-5]{meta='title="src/admin/widgets/largest_orders.rs"'}

::include[../../go/examples/shop/docs/widgets/dashboards/widgets/tables.go#widgets/dashboards/table-widgets-5]{meta='title="admin/widgets/tables.go"'}

::include[../../php/examples/shop/docs/app/Widgets/Tables/LargestOrders.php#widgets/dashboards/table-widgets-5]{meta='title="app/Admin/Widgets/LargestOrders.php"'}

### Limiting the rows

You may set the number of rows on each page using the :rust[`per_page`]:go[`PerPage`]:php[`perPage`] method. A size that the resource doesn't offer joins the others, but it can't be larger than the table's [selection limit](../tables/sorting-and-pagination.md#limiting-bulk-selection):

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/table-widgets-6]{meta='title="src/admin/widgets/orders.rs"'}

::include[../../go/examples/shop/docs/widgets/dashboards/widgets/tables.go#widgets/dashboards/table-widgets-6]{meta='title="admin/widgets/tables.go"'}

::include[../../php/examples/shop/docs/app/Widgets/Tables/Orders.php#widgets/dashboards/table-widgets-6]{meta='title="app/Admin/Widgets/Orders.php"'}

:::go
A size of zero or less is ignored, and the table keeps the size of the list.
:::

For a short list, such as the last five orders, use the :rust[`limit`]:go[`Limit`]:php[`limit`] method:

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/table-widgets-7]{meta='title="src/admin/widgets/latest_orders.rs" preview="A table headed Latest orders with the five newest orders and no pager."'}

::include[../../go/examples/shop/docs/widgets/dashboards/widgets/tables.go#widgets/dashboards/table-widgets-7]{meta='title="admin/widgets/tables.go"'}

::include[../../php/examples/shop/docs/app/Widgets/Tables/LatestOrders.php#widgets/dashboards/table-widgets-7]{meta='title="app/Admin/Widgets/LatestOrders.php"'}

There is no pager below it. If the table has a summary, it still covers every matching record, not only the rows you see.

To keep the size of the page and only remove the pager, use the :rust[`without_pagination`]:go[`WithoutPagination`]:php[`withoutPagination`] method:

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/without-pagination]{meta='title="src/admin/widgets/orders.rs"'}

::include[../../go/examples/shop/docs/widgets/dashboards/widgets/tables.go#widgets/dashboards/without-pagination]{meta='title="admin/widgets/tables.go"'}

::include[../../php/examples/shop/docs/app/Widgets/Tables/FirstOrders.php#widgets/dashboards/without-pagination]{meta='title="app/Admin/Widgets/FirstOrders.php"'}

### Leaving out the search

A short list rarely needs a search. To remove the search box and the searches of the columns, use the :rust[`without_search`]:go[`WithoutSearch`]:php[`withoutSearch`] method:

::include[../../rust/examples/shop/docs/widgets/src/dashboards.rs#widgets/dashboards/without-search]{meta='title="src/admin/widgets/last_orders.rs"'}

::include[../../go/examples/shop/docs/widgets/dashboards/widgets/tables.go#widgets/dashboards/without-search]{meta='title="admin/widgets/tables.go"'}

::include[../../php/examples/shop/docs/app/Widgets/Tables/LastOrders.php#widgets/dashboards/without-search]{meta='title="app/Admin/Widgets/LastOrders.php"'}

### Several tables on one page

Each table has its own search, sort, filters and page in the address, such as `orders-to-pack[page]=2`. Two tables on one dashboard don't change each other, and a shared link opens both as they were.

## Available methods

:::go
In a test, `Declared(ctx)` returns the dashboard as the browser receives it, but without its address and its widgets.
:::

### Dashboard

These methods describe the page.

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Registration | `Panel::dashboard` | `Panel.Dashboards` | `Panel::pages` | Adds a dashboard to the panel. |
| Address | `SLUG` | `NewDashboard` | `#[Slug]`, `slug` | Sets the slug. An empty one is the home page. |
| Title | `title` | `Title` | `title` | Names the page. |
| Widgets | `widgets` | `Widgets` | `widgets` | Lists the widgets, in order. |
| Access | `authorize` | `VisibleFor` | `ability`, `abilityModel` | Decides who may open the page. |
| Name of the check | `OWNER` | | | Lets `authorize_with` answer the check. |
| Link | | `URL`, `URLIn` | `url` | Returns the address of the page. |
| Menu name | `navigation_label` | `NavigationLabel` | `navigationLabel` | Sets another name in the menu. |
| Menu icon | `NAVIGATION_ICON` | `NavigationIcon` | `#[Navigation]`, `navigationIcon` | Sets the icon. |
| Open icon | `NAVIGATION_ACTIVE_ICON` | | `navigationActiveIcon` | Sets the icon while the page is open. |
| Menu group | `navigation_group` | `NavigationGroup` | `#[Navigation]`, `navigationGroup` | Puts the item in a group. |
| Menu parent | `NAVIGATION_PARENT_ITEM` | | `navigationParentItem` | Places the item under another. |
| Menu position | `NAVIGATION_SORT` | `NavigationSort` | `#[Navigation]`, `navigationSort` | Orders the item, lowest first. |
| No menu item | `SHOULD_REGISTER_NAVIGATION` | `WithoutNavigation` | `hasNavigation` | Leaves the item out and keeps the page. |
| Cluster | `CLUSTER` | `Cluster` | `cluster` | Moves the page into a cluster. |
| Columns | `columns` | `Columns`, `ResponsiveColumns` | `columns` | Sets the columns of the grid. |
| Filters | `Filters`, `filters` | `Filters` | `$filters`, `filtersForm` | Adds a form that all widgets read. |
| Filters in a dialog | `HAS_FILTERS_IN_MODAL` | `FiltersInModal` | `hasFiltersInModal` | Moves the form behind a button. |
| Remembered filters | `SHOULD_PERSIST_FILTERS` | `PersistFilters` | `shouldPersistFilters` | Restores the user's last filters. |
| Header | `header_actions` | `HeaderActions` | `headerActions` | Adds actions to the header. |
| Without a panel's widget | `Widgets::without` | `WithoutPanelWidgets` | `withoutPanelWidgets` | Leaves out a widget that the panel adds. |
| Panel's widgets | `Panel::widget`, `widget_with` | `Panel.Widgets` | `Panel::widgets` | Adds widgets to the home dashboard. |
| Schema | | `Declared` | | Returns the page as the browser receives it, without its address and widgets. |
| Layouts of the users | `Panel::dashboard_layouts` | `Panel.DashboardLayouts` | `Panel::dashboardLayouts` | Lets each user arrange the dashboards. |
| One layout for all | `HAS_LAYOUTS` | `WithoutLayouts` | `hasLayouts` | Keeps the dashboard as you declared it. |
| Home address | `Panel::home_url`, `home_url_with` | `Panel.HomeURL`, `HomeURLFunc` | `homeUrl`, `homeUrlUsing` | Opens another page first. |

### Placing a widget

These methods set where a widget goes and how wide it is.

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Width | `column_span` | `ColumnSpan`, `ResponsiveColumnSpan` | `columnSpan` | Sets the columns the widget takes. |
| Whole row | `column_span_full` | `ColumnSpanFull` | `columnSpanFull` | Takes the row at every size. |
| Left out | `hidden_by_default` | `HiddenByDefault` | `hiddenByDefault` | Leaves the widget out until a user adds it. |
| Small screens | `visible_from` | `VisibleFrom` | `visibleFrom` | Hides the widget until the grid is wide enough. |
| Resource pages | `header_widgets`, `footer_widgets` | `HeaderWidgets`, `FooterWidgets` | `headerWidgets`, `footerWidgets` | Shows widgets above or below the content. |
| Chosen pages | `on` | `On` | `on` | Limits the widget to some of the pages. |

### Table widget

These methods choose what a table widget shows.

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Table | `TableWidget::new` | `NewTableWidget` | `TableWidget::$resource` | Shows the table of a resource. |
| Row actions | `record_actions` | `RecordActions` | `recordActions` | Adds the actions of each row. |
| Columns | `columns` | `Columns` | `columns` | Chooses the columns and their order. |
| Records | `scope` | `Scope` | `queryUsing` | Narrows the records for good. |
| Tab | `tab` | `Tab` | `tab` | Opens a tab to start with. |
| Filter | `filter` | `Filter` | `filter` | Sets a filter to start with. |
| Sort | `default_sort` | `DefaultSort` | `defaultSort` | Sets the sort to start with. |
| Page size | `per_page` | `PerPage` | `perPage` | Sets the rows on each page. |
| Limit | `limit` | `Limit` | `limit` | Shows the first rows, without a pager. |
| No search | `without_search` | `WithoutSearch` | `withoutSearch` | Removes the search box and the searches of the columns. |
| No pager | `without_pagination` | `WithoutPagination` | `withoutPagination` | Shows the first page, without a pager. |
