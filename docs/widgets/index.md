---
title: Introduction
description: Show figures, charts and tables on your panel's pages, and choose who sees them and when they refresh.
type: explanation
related:
  - widgets/dashboards
  - widgets/stats
  - widgets/charts
  - panels/realtime
  - testing/resources
filament: Widget
api:
  rust: halogen::widgets::Widget
  go: halogenhq.dev/halogen/widgets.Widget
  php: Halogen\Widgets\Widget
---

## Introduction

A widget is a block on a page that answers a question at a glance, such as how many orders are waiting to ship. In this example, a widget counts the orders in two states and links each count to its list:

::include[../../rust/examples/shop/docs/widgets/src/index.rs#widgets/index/write-a-widget-2]{meta='title="src/admin/widgets/orders_to_ship.rs" preview="A widget headed To ship with two linked stat cards, Pending showing 7 and Processing showing 6."'}

::include[../../go/examples/shop/docs/widgets/index/admin/orders_to_ship.go#widgets/index/write-a-widget-2]{meta='title="admin/orders_to_ship.go"'}

::include[../../php/examples/shop/docs/app/Widgets/OrdersToShip.php#widgets/index/write-a-widget-2]{meta='title="app/Admin/Widgets/OrdersToShip.php"'}

:::go
This widget is in the `admin` package because it uses the orders resource, which is there too. A widget in `admin/widgets` can't import `admin`, because your dashboard already imports `admin/widgets`.
:::

The widget has a :rust[type]:go[type]:php[class] of its own, and its :rust[`content`]:go[`Content`]:php[`content`] method returns what it shows. You then place it on a [dashboard](dashboards.md), on the [pages of a resource](dashboards.md#resource-widgets) or on a [custom page](../panels/custom-pages.md#adding-widgets).

There are four kinds of widget:

- [Stats](stats.md) show single figures, with a comparison, a small line or a goal.
- [Charts](charts.md) draw series, shares and trends over time.
- [Table widgets](dashboards.md#table-widgets) list a resource's records, with the actions of each row.
- [Custom widgets](#drawing-a-widget-yourself) hand your data to a component that you write.

Each widget loads its own data. If one query is slow, the rest of the page doesn't wait for it. If a query fails, only that widget shows an error, and the user may press **Try again**.

## Writing a widget [#write-a-widget]

You may create a widget with the generator. In this example, it counts the records of the `Order` model:

:::rust
```sh
laravel make:halogen-widget OrdersToShip --model Order
```
:::

:::go
```sh
laravel make:halogen-widget OrdersToShip --model Order
```
:::

:::php
```sh
php artisan make:halogen-widget OrdersToShip --model=Order
```
:::

By default, you get stats, as you do with `--stats`. Pass `--chart` for a chart instead, which counts the records of each day. You may only pass one kind.

:::rust
For a table, pass `--table --resource OrderResource`, and leave out `--model` and `--path`. The generator adds the widget to your dashboard, unless you pass `--without-dashboard`. If it can't edit your dashboard, it prints the line for you to add. If it can't find your model, pass the file, such as `--path src/models/order.rs`. To replace a file that exists, add `--force`.
:::

:::go
For a table, pass `--table --model Order`. The generator writes `admin/widgets/orders_to_ship.go` and prints the line to add to your dashboard. If your panel is in another package, pass the name of that package with `--dir`.
:::

:::php
For a table, pass `--table --resource=OrderResource`, and leave out `--model`. The generator writes `app/Admin/Widgets/OrdersToShip.php` and tells you where to add it. In a panel with another ID, name it with `--panel`. To replace a file that exists, add `--force`.
:::

### Reading the right records

The :rust[`content`]:go[`Content`]:php[`content`] method receives a context, which knows who is looking at the page. Pass each query through :rust[`context.scope`]:go[`c.Scope`]:php[`$context->scope`], as the first example does. It applies the [scope of the resource](../users/authorization.md#scoping), so a user only counts the records they may reach. In a panel with tenants, it also keeps to the current tenant.

:::warning
A query that you don't pass through :rust[`scope`]:go[`Scope`]:php[`scope`] only has the conditions that you wrote. :rust[The same is true for a model that has no resource in the panel.]:go[The same is true for a model that has no resource in the panel.]:php[The same is true for a model that has no resource in the panel. In a panel with tenants, `scope` refuses such a model, because nothing says which tenant its records belong to.] The scope also doesn't ask whether the user may list the records at all. For that, use :rust[`visible_for`]:go[`VisibleFor`]:php[`visibleFor`], which is [explained below](#choosing-who-sees-a-widget).
:::

The context also gives you:

:::rust
- `user()`, the user who opened the page.
- `filters()`, the [filters of the dashboard](dashboards.md#sharing-filters-between-widgets).
- `table_query()`, `record_key()` and `page()`, which tell you [where on a resource](dashboards.md#resource-widgets) the widget is.
- `chart_filter()`, the choice made [above a chart](charts.md#filtering-one-chart).
:::

:::go
- `User()`, the user who opened the page.
- `Filters()`, the [filters of the dashboard](dashboards.md#sharing-filters-between-widgets).
- `TableQuery()`, `RecordKey()` and `Page()`, which tell you [where on a resource](dashboards.md#resource-widgets) the widget is.
- `ChartFilter()`, the choice made [above a chart](charts.md#filtering-one-chart).
:::

:::php
- `$context->filters`, the [filters of the dashboard](dashboards.md#sharing-filters-between-widgets).
- `$context->tableQuery()`, `$context->record()` and `$context->page`, which tell you [where on a resource](dashboards.md#resource-widgets) the widget is.
- `$context->filter`, the choice made [above a chart](charts.md#filtering-one-chart).

For the user who opened the page, use `Auth::user()`.
:::

:::rust
If several panels share a widget, `context.is_panel::<P>()` tells you whether it is on the panel `P`.

The types of the user and the filters must match the page. If they don't, your code doesn't compile. On a resource or a custom page, there are no filters, so use `()`.
:::

:::go
The types of the user and the filters must match the page. If they don't, the panel refuses to start. On a resource or a custom page, there are no filters, so use `struct{}`.
:::

## Setting the heading

You may show a heading above the widget. :rust[Set `HEADING` for a fixed one, or implement `heading` to build it from the context.]:go[Add a `Heading` method, which receives the context.]:php[Add a `heading` method, which receives the context.] The :rust[`DESCRIPTION`]:go[`Description` method]:php[`description` method] adds a line below it:

::include[../../rust/examples/shop/docs/widgets/src/index.rs#widgets/index/write-a-widget-3]{meta='title="src/admin/widgets/orders_to_ship.rs" preview="A widget headed To ship, Olivia Brooks, with a line of text above two stat cards."'}

::include[../../go/examples/shop/docs/widgets/index/heading/orders_to_ship.go#widgets/index/write-a-widget-3]{meta='title="admin/orders_to_ship.go"'}

::include[../../php/examples/shop/docs/app/Widgets/Heading/OrdersToShip.php#widgets/index/write-a-widget-3]{meta='title="app/Admin/Widgets/OrdersToShip.php"'}

The heading is part of the page itself, so the page waits for it. Keep your queries in :rust[`content`]:go[`Content`]:php[`content`].

### Naming a widget

Each widget has a name, which Halogen takes from its :rust[type]:go[type]:php[class]. For example, `OrdersToShip` becomes `orders-to-ship`. The name appears in the address of the page when the user filters a chart or sorts a table. It also names the Inertia prop that holds the data, such as `widget:orders-to-ship`.

If you rename the :rust[type]:go[type]:php[class], links that your team has saved lose that choice. You may keep the old name using :rust[the `widget` attribute]:go[a `Name` method]:php[a `name` method]:

::include[../../rust/examples/shop/docs/widgets/src/index.rs#widgets/index/write-a-widget-4]{meta='title="src/admin/widgets/shipping_queue.rs"'}

::include[../../go/examples/shop/docs/widgets/index/named/shipping_queue.go#widgets/index/write-a-widget-4]{meta='title="admin/shipping_queue.go"'}

::include[../../php/examples/shop/docs/app/Widgets/ShippingQueue.php#widgets/index/write-a-widget-4]{meta='title="app/Admin/Widgets/ShippingQueue.php"'}

Use lowercase words and digits, joined by single hyphens. Give each widget on a page a name of its own. :rust[If a dashboard has two of the same name, the panel refuses to start. On a resource, Halogen doesn't compare the names above the content with the ones below it.]:go[If a dashboard has two of the same name, the panel refuses to start. On a resource, Halogen doesn't compare the names above the content with the ones below it.]:php[If a page has two of the same name, the panel doesn't start.]

## Choosing who sees a widget

Some figures aren't for everyone. The :rust[`visible_for`]:go[`VisibleFor`]:php[`visibleFor`] method takes an ability of a [policy](../users/authorization.md):php[ or a gate]. First, write the ability:

::include[../../rust/examples/shop/src/policies/report.rs#widgets/index/write-a-widget-5]{meta='title="src/policies/report.rs"'}

::include[../../go/examples/shop/docs/widgets/index/policies/reports.go#widgets/index/write-a-widget-5]{meta='title="policies/reports.go"'}

::include[../../php/examples/shop/docs/app/Widgets/AppServiceProvider.php#widgets/index/write-a-widget-5]{meta='title="app/Providers/AppServiceProvider.php"'}

Then, pass it where you place the widget. In this example, only admins see the revenue, and the whole team sees the order statuses:

::include[../../rust/examples/shop/docs/widgets/src/index.rs#widgets/index/write-a-widget-6]{meta='title="src/admin/dashboard.rs"'}

::include[../../go/examples/shop/docs/widgets/index/dashboard/dashboard.go#widgets/index/write-a-widget-6]{meta='title="admin/dashboard.go"'}

::include[../../php/examples/shop/docs/app/Widgets/Visible/ShopDashboard.php#widgets/index/write-a-widget-6]{meta='title="app/Admin/Dashboards/ShopDashboard.php"'}

Users without the ability don't see the widget, and its query never runs for them. Halogen asks again each time the widget reloads.

:::rust
This example also shows the two ways to place a widget. Use `add` for the defaults, and `add_with` to set options in a closure.
:::

:::go
To place a widget, pass it to `widgets.New`. Then, chain the options on what it returns.
:::

:::php
To place a widget with the defaults, add its class. To set options, call `make` on it and chain them.

If the ability is in a policy, pass its model too, as in `visibleFor('viewAny', Order::class)`. On a [resource's page](dashboards.md#resource-widgets), you may leave the model out.
:::

## Loading the data

By default, stats and tables load right after the page appears. Charts wait until the user scrolls to them.

If the figures should be there from the start, use the :rust[`eager`]:go[`Eager`]:php[`eager`] method, as the overview in the last example does. The page then waits for the widget, so only use it for fast queries.

### Reserving space

While a widget loads, it holds a space that is about as tall as its kind. If yours is much taller, the page may move when the data arrives. You may set the height in pixels using the :rust[`placeholder_height`]:go[`PlaceholderHeight`]:php[`placeholderHeight`] method:

::include[../../rust/examples/shop/docs/widgets/src/index.rs#widgets/index/placeholder-height]{meta='title="src/admin/dashboard.rs"'}

::include[../../go/examples/shop/docs/widgets/index/admin/dashboard.go#widgets/index/placeholder-height]{meta='title="admin/dashboard.go"'}

::include[../../php/examples/shop/docs/app/Widgets/Placed/TallDashboard.php#widgets/index/placeholder-height]{meta='title="app/Admin/Dashboards/ShopDashboard.php"'}

## Keeping the figures current

A widget doesn't change while the page is open, unless you ask for it. :rust[The `live` method reloads it when someone changes a record of the model you name, and the `poll` method reloads it at an interval:]:go[The `Live` method reloads it when someone changes a record of the model you name, and the `Poll` method reloads it at an interval:]:php[The `live` method reloads it when someone changes a record of the model you name, and the `poll` method reloads it every so many seconds:]

::include[../../rust/examples/shop/docs/widgets/src/index.rs#widgets/index/write-a-widget-7]{meta='title="src/admin/dashboard.rs"'}

::include[../../go/examples/shop/docs/widgets/index/admin/dashboard.go#widgets/index/write-a-widget-7]{meta='title="admin/dashboard.go"'}

::include[../../php/examples/shop/docs/app/Widgets/Placed/PolledDashboard.php#widgets/index/write-a-widget-7]{meta='title="app/Admin/Dashboards/ShopDashboard.php"'}

:::rust
Live updates need a panel that [broadcasts its changes](../panels/realtime.md#widgets), and the user must be allowed to list the model's records. When both are set, the interval is only used while live updates are unavailable. A table widget follows the changes of its own resource without `live`.
:::

:::go
Live updates need a panel that [broadcasts its changes](../panels/realtime.md#widgets), and the user must be allowed to list the model's records. When both are set, the interval is only used while live updates are unavailable. A table widget follows the changes of its own resource without `Live`.
:::

:::php
Live updates need a panel that [broadcasts its changes](../panels/realtime.md#widgets), and the user must be allowed to list the model's records. When both are set, the interval is only used while live updates are unavailable. A table widget follows the changes of its own resource without `live`.
:::

### Caching a slow query [#cache]

If a query is slow and its result may be a little old, use the :rust[`cache`]:go[`Cache`]:php[`cache`] method. It takes two durations, :rust[such as `10.minutes()` or a `std::time::Duration`]:go[each a `time.Duration`]:php[each in seconds or as a `DateInterval`]:

::include[../../rust/examples/shop/docs/widgets/src/index.rs#widgets/index/write-a-widget-8]{meta='title="src/admin/dashboard.rs"'}

::include[../../go/examples/shop/docs/widgets/index/admin/dashboard.go#widgets/index/write-a-widget-8]{meta='title="admin/dashboard.go"'}

::include[../../php/examples/shop/docs/app/Widgets/Placed/CachedDashboard.php#widgets/index/write-a-widget-8]{meta='title="app/Admin/Dashboards/ShopDashboard.php"'}

For the first ten minutes, the user sees the saved figures. For the rest of the hour, they still see them at once, and Halogen calculates new ones in the background. After an hour, the widget waits for its query again.

Each user has their own copy, because the scope may differ between them. Halogen also keeps a copy for each panel, page, tenant, language and time zone, and for each filter, search or range that the user chooses.

## Drawing a widget yourself

If none of the kinds fits, you may write the component yourself. :rust[Implement `CustomWidget` for the data, and name the component in `COMPONENT`.]:go[Return your data with `widgets.NewCustom`, and name the component in its `Component` method.]:php[Extend `CustomWidget`, return the data from `content`, and name the component in its `component` method.] In this example, the component receives two counts:

::include[../../rust/examples/shop/docs/widgets/src/index.rs#widgets/index/custom-widget]{meta='title="src/admin/widgets/packing_line.rs"'}

::include[../../go/examples/shop/docs/widgets/index/custom/packing_line.go#widgets/index/custom-widget]{meta='title="admin/widgets/packing_line.go"'}

::include[../../php/examples/shop/docs/app/Widgets/PackingLine.php#widgets/index/custom-widget]{meta='title="app/Admin/Widgets/PackingLine.php"'}

The component receives this data as `data`, and the widget's heading and settings as `widget`. The panel already draws the heading, so you only draw the content:

```tsx {title="resources/js/halogen/components/packing-line.tsx"}
import type { CustomWidgetProps } from '@halogenhq/core';

type PackingLineData = { pending: number; processing: number };

export default function PackingLine({ data }: CustomWidgetProps<PackingLineData>) {
    return (
        <p>
            {data.pending} waiting, {data.processing} on the packing table
        </p>
    );
}
```

Then, register the component under the same name:

```ts {title="resources/js/halogen-extensions.ts"}
import { registerHalogenComponent } from '@halogenhq/core/registry';

registerHalogenComponent('PackingLine', () => import('./halogen/components/packing-line'));
```

:::php
Name the component in the `components` method of the panel's [asset module](../panels/custom-pages.md#draw-a-custom-page) too. If no module names it, the panel doesn't start.
:::

By default, the data loads right after the page. Here, :rust[`WHEN_VISIBLE`]:go[the `WhenVisible` method]:php[`isLoadedWhenVisible`] makes it wait until the user scrolls to the widget, as a chart does. To set up the build of your components, read about [custom components](../customization/custom-components.md).

## Available methods

This table lists every option on this page. The options for a widget's width and place are on the [dashboards page](dashboards.md#available-methods).

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Content | `content` | `Content` | `content` | Returns the stats, chart, table or data that the widget shows. |
| Heading | `HEADING`, `heading` | `Heading` | `heading` | Sets the heading, for everyone or from the context. |
| Description | `DESCRIPTION` | `Description` | `description` | Adds a line below the heading. |
| Name | `#[widget(name = "…")]` | `Name` | `name` | Replaces the name taken from the type. |
| Scope | `Context::scope` | `Context.Scope` | `Context::scope()` | Keeps a query to the records the user may reach. |
| User | `Context::user` | `Context.User` | | Returns the user who opened the page. |
| Filters | `Context::filters` | `Context.Filters` | `Context::$filters` | Returns the filters of the dashboard. |
| Place | `Context::table_query`, `record_key`, `page` | `Context.TableQuery`, `RecordKey`, `Page` | `Context::tableQuery()`, `record()`, `$page` | Describes the resource page around the widget. |
| Chart filter | `Context::chart_filter` | `Context.ChartFilter` | `Context::$filter` | Returns the choice made above a chart. |
| Panel | `Context::is_panel` | None | | Tells whether the widget is on a given panel. |
| Placement | `Widgets::add`, `add_with` | `widgets.New` | `Widget::make()` | Places the widget on a page, with its options. |
| Audience | `visible_for` | `VisibleFor` | `visibleFor` | Shows the widget to users with an ability. |
| First load | `eager` | `Eager` | `eager` | Sends the data with the page. |
| Reserved height | `placeholder_height` | `PlaceholderHeight` | `placeholderHeight` | Holds a height in pixels while the data loads. |
| Live updates | `live` | `Live` | `live` | Reloads when a model's records change. |
| Interval | `poll` | `Poll` | `poll` | Reloads at an interval. |
| Cache | `cache` | `Cache` | `cache` | Keeps the data, and refreshes it in the background. |
| Custom component | `CustomWidget`, `COMPONENT` | `NewCustom`, `Component` | `CustomWidget`, `component` | Hands the data to your component. |
| Custom loading | `WHEN_VISIBLE` | `WhenVisible` | `isLoadedWhenVisible` | Waits until the widget is on the screen. |
