---
title: Dashboards and widgets
description: Choose a widget, scope its query to the viewer and decide when to load and refresh its data.
type: explanation
related:
  - widgets/dashboards
  - widgets/stats
  - widgets/charts
  - panels/realtime
  - test-and-deploy/test-resources
filament: Widget
api:
  rust: halogen::widgets::Widget
  go: halogenhq.dev/halogen/widgets.Widget
---

Shop puts [stats](stats.md) at the top of its dashboard so the team can check revenue before the [charts](charts.md) load.

::include[../../rust/examples/shop/src/admin/dashboard.rs#widgets/index/2]{meta='title="src/admin/dashboard.rs"'}

::include[../../go/examples/shop/admin/dashboard.go#widgets/index/2]{meta='title="admin/dashboard.go"'}

Use a [table widget](dashboards.md#table-widgets) when the next step is to act on a record. A packing queue can show the oldest orders first and let staff mark each one as shipped.

## How widgets share a page

As in Filament, the [dashboard](dashboards.md) arranges widgets and supplies shared filters. Each widget owns its query. Halogen loads its data as a separate Inertia prop so a slow query needn't delay the page. If the query fails, the user can retry that widget alone.

Stats and tables load after the page arrives. Charts wait until they scroll into view. Load a widget eagerly when the page needs its figures immediately and the query can finish quickly.

## Write a widget

Generate a starting point for the shipping queue.

```sh
laravel make:halogen-widget OrdersToShip --model Order
```

Choose one kind. `--stats` is the default. With `--model`, it counts records and `--chart` plots daily counts.

:::rust
For a table, use `--table --resource OrderResource` without `--model` or `--path`. Use `--path src/models/order.rs` with `--model` if the module tree doesn't lead to the model. The generator exports the widget and adds it to the installed dashboard unless you pass `--without-dashboard`. Use `--force` to replace an existing file.

Derive `Widget` for the name and implement `content` for the data. Rust checks the user and filter types against the page.
:::

:::go
For a table, use `--table --model Order`. Set the panel package directory with `--dir admin`. The generator writes `admin/widgets/orders_to_ship.go` and prints the registration to add.

Implement `Content` for the page's user and filter types. The panel checks them at boot. A widget with `struct{}` filters can also appear on a filtered dashboard.
:::

Count pending and processing orders separately so each figure can link to its own tab.

::include[../../rust/examples/shop/docs/widgets/src/index.rs#widgets/index/write-a-widget-2]{meta='title="src/admin/widgets/orders_to_ship.rs"'}

::include[../../go/examples/shop/docs/widgets/index/widgets/orders_to_ship.go#widgets/index/write-a-widget-2]{meta='title="admin/widgets/orders_to_ship.go"'}

Apply :rust[`context.scope`]:go[`c.Scope`] to each query that needs the resource's [user and tenant restrictions](../users-and-access/authorization.md#scoping). An aggregate alone applies none. A model without a registered resource keeps its original query.

### Set the heading and name

Read the viewer with :rust[`context.user()`]:go[`c.User()`]. Replace :rust[the fixed `HEADING` with `heading`]:go[the `Heading` method] to greet them by name. The heading runs with the page, so keep queries in :rust[`content`]:go[`Content`]. Add a line beneath it with :rust[`DESCRIPTION`]:go[`Description`].

::include[../../rust/examples/shop/docs/widgets/src/index.rs#widgets/index/write-a-widget-3]{meta='title="src/admin/widgets/orders_to_ship.rs"'}

::include[../../go/examples/shop/docs/widgets/index/heading/orders_to_ship.go#widgets/index/write-a-widget-3]{meta='title="admin/widgets/orders_to_ship.go"'}

The widget's name identifies its prop and URL state. `OrdersToShip` becomes `orders-to-ship`. Give each widget a unique name on the page. To keep links working through a type rename, set the name explicitly with :rust[`#[widget(name = "orders-to-ship")]`]:go[`Name`]. Use lowercase words and digits separated by single hyphens.

::include[../../rust/examples/shop/docs/widgets/src/index.rs#widgets/index/write-a-widget-4]{meta='title="src/admin/widgets/orders_to_ship.rs"'}

::include[../../go/examples/shop/docs/widgets/index/named/shipping_queue.go#widgets/index/write-a-widget-4]{meta='title="admin/widgets/shipping_queue.go"'}

### Choose who sees each figure

Shop's order counts can stay visible to staff while revenue stays private. Apply the same ability to the overview and the revenue chart.

::include[../../rust/examples/shop/src/policies/report.rs#widgets/index/write-a-widget-5]{meta='title="src/policies/report.rs"'}

::include[../../go/examples/shop/docs/widgets/index/policies/reports.go#widgets/index/write-a-widget-5]{meta='title="policies/reports.go"'}

::include[../../rust/examples/shop/docs/widgets/src/index.rs#widgets/index/write-a-widget-6]{meta='title="src/admin/dashboard.rs"'}

::include[../../go/examples/shop/docs/widgets/index/dashboard/dashboard.go#widgets/index/write-a-widget-6]{meta='title="admin/dashboard.go"'}

## Place and load a widget

Use :rust[`Filters = ()`]:go[`struct{}` filters] for resource widgets.

:::rust
In the dashboard's `widgets` method, use `add` for the defaults or `add_with` to configure a placement.
:::

:::go
Configure each placement with `widgets.New` and pass it to the dashboard's `Widgets`.
:::

| Option | Rust | Go | Does |
|---|---|---|---|
| Access | `visible_for` | `VisibleFor` | Checks the ability before sending the widget or its data, including on reloads. |
| Initial response | `eager` | `Eager` | Makes the page wait for this widget. |
| Polling | `poll` | `Poll` | Sets the refresh interval. |
| Live updates | `live` | `Live` | Reloads on a model's resource broadcasts. |
| Cache | `cache` | `Cache` | Sets the fresh duration and total lifetime. |
| Width | `column_span`, `column_span_full` | `ColumnSpan`, `ResponsiveColumnSpan`, `ColumnSpanFull` | Spans a fixed or responsive number of columns or the whole row. |
| Minimum width | `visible_from` | `VisibleFrom` | Hides the widget in narrower containers. Data can still load. |
| Loading height | `placeholder_height` | `PlaceholderHeight` | Reserves space in pixels. |
| Resource pages | `on` | `On` | Limits placement to selected [resource pages](dashboards.md#resource-widgets). |

### Refresh a queue or cache a report

Polling and caching take :rust[`std::time::Duration` or spans such as `10.minutes()` with `laravel::time::ToSpan` in scope]:go[`time.Duration` values].

With [broadcasting](../panels/realtime.md#live-data), a live subscription replaces polling and requires :rust[`view_any`]:go[`ViewAny`]. Tables follow their own resource automatically. Keep a one-minute polling fallback for the queue.

::include[../../rust/examples/shop/docs/widgets/src/index.rs#widgets/index/write-a-widget-7]{meta='title="src/admin/dashboard.rs"'}

::include[../../go/examples/shop/docs/widgets/index/loading/dashboard.go#widgets/index/write-a-widget-7]{meta='title="admin/dashboard.go"'}

For weekly revenue, serve cached figures for ten minutes. For the rest of the hour, serve them while refreshing in the background. The cache key includes the panel, viewer, tenant, locale, filters, record or list context and widget URL state.

::include[../../rust/examples/shop/docs/widgets/src/index.rs#widgets/index/write-a-widget-8]{meta='title="src/admin/dashboard.rs"'}

::include[../../go/examples/shop/docs/widgets/index/loading/dashboard.go#widgets/index/write-a-widget-8]{meta='title="admin/dashboard.go"'}

### Reuse a widget on another page

On resource pages, :rust[`context.page()`]:go[`c.Page()`] identifies List, Edit or View.

:::rust
Use `context.is_panel::<P>()` when the same widget serves several panels.
:::

Place the order status chart above the orders list. A [schema page](../panels/pages.md#schema-pages) can also host widgets.

::include[../../rust/examples/shop/docs/widgets/src/index.rs#widgets/index/write-a-widget-9]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/widgets/index/resource/orders.go#widgets/index/write-a-widget-9]{meta='title="admin/orders.go"'}

For a custom display, :rust[implement `CustomWidget` on serializable content and set `COMPONENT`.]:go[return `widgets.NewCustom` with a value whose `Component` method names the component.] [Register the component](../extending/custom-components.md) in your asset module. It receives the content as `data`.
