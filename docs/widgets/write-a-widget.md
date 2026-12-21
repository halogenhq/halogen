---
title: Write a widget
description: Compute scoped widget content and configure its identity, audience, placement, loading, refreshes and cache.
type: how-to
related:
  - widgets/stats
  - widgets/charts
  - testing/pages-and-widgets
prerequisites:
  - widgets
filament: Widget
api:
  rust: halogen::widgets::Widget
  go: halogenhq.dev/halogen/widgets.Widget
---

:::rust
Build a **To ship** widget that counts pending and processing orders and links each count to its list tab. Use the same declaration on a [dashboard](index.md) or a resource page.
:::

:::go
Build a **To ship** widget that counts the orders waiting to ship, and place the same declaration on a [dashboard](index.md) or a resource page. Choose [stats](stats.md), [charts](charts.md) or a [resource table](table-widgets.md) as its content.
:::

## Generate the declaration

Generate a stats overview for the shipping queue.

:::rust
```sh
laravel make:halogen-widget OrdersToShip
```

The command exports the widget and registers it on the installed home dashboard.

| Flag | Result |
|---|---|
| `--stats` | Stats overview, the default |
| `--chart` | Line chart |
| `--table --resource OrderResource` | Table for the specified resource |
| `--model Order` | Model counts or a chart over timestamps |
| `--path src/models/order.rs` | Find a model outside the module tree. Requires `--model`. |
| `--without-dashboard` | Skip home registration |
| `--force` | Replace the file |

Choose one widget kind. Table generation requires a resource and rejects model and path flags.
:::

:::go
```sh
laravel make:halogen-widget OrdersToShip --model Order
```

The generator writes the widget in `admin/widgets/orders_to_ship.go` and prints the line that places it, `widgets.New(widgets.OrdersToShip{})`, in a dashboard's `Widgets` or a resource's `HeaderWidgets` or `FooterWidgets`.

| Flag | Result |
|---|---|
| `--stats` | Stats overview, the default |
| `--chart` | A chart |
| `--table` | A table of the `--model`'s records |
| `--model Order` | The model of `models` whose records the widget counts or lists |
| `--dir admin` | The panel's package directory |

Choose one widget kind. A table requires a model. Read the generated query before you trust its figures.
:::

## Compute scoped content

:::rust
Derive `Widget` for the name. Implement the trait with `User`, no filters and `StatsOverviewWidget` content. The async method builds both counts from scoped order queries and links them with `ListUrl<OrderResource>`.
:::

:::go
A widget is a type, usually an empty struct, with a `Content` method that returns its content for the request. Its context gives the user, the filters and the queries' scope.
:::

::include[../../rust/examples/shop/docs/widgets/src/write_a_widget.rs#widgets/write-a-widget/2]{meta='title="src/admin/widgets/orders_to_ship.rs"'}

::include[../../go/examples/shop/docs/widgets/write-a-widget/widgets/orders_to_ship.go#widgets/write-a-widget/2]{meta='title="admin/widgets/orders_to_ship.go"'}

:::rust
Aggregates don't infer access from a column. Pass a scoped query to each one. If the panel has no resource for that model, `scope` leaves the builder unchanged.

| Context method | Returns |
|---|---|
| `user()` | Acting user |
| `filters()` | Validated dashboard input |
| `scope::<M>(query)` | Builder with the registered resource's restrictions |
| `table_query()` | Surrounding list state, if present |
| `record_key()` | Edit or View key, if present |
| `page()` | Resource page kind or `None` on dashboards |
| `is_panel::<P>()` | Whether the request belongs to panel `P` |
| `chart_filter::<F>()` | Selected chart option or its default |

Use `Filters = ()` for resource widgets and unfiltered dashboards. To address the user by name, add this method to the widget implementation.
:::

:::go
Pass `c.Scope` queries to aggregates. An aggregate doesn't infer a resource's scope from its columns, and without a registered resource for the model, `Scope` leaves the query unchanged.

| Context method | Value |
|---|---|
| `User()` | The acting panel user |
| `Filters()` | The dashboard's validated filters |
| `Scope(query)` | The query restricted by the model's registered resource |
| `TableQuery()` | The surrounding resource list's state, and whether there is one |
| `RecordKey()` | The Edit or View page's route key, or empty |
| `Page()` | The resource page's kind, and false on a dashboard |
| `ChartFilter(options...)` | The chart's selection, or its default |

Resource widgets and dashboards without filters take `struct{}` as their filters. A `Heading(ctx, c)` method gives the widget its heading for the request, from `c` when it depends on the user or the filters. It reads the request's locale from `ctx`, as a catalog's `Message(ctx, key)` does.
:::

::include[../../rust/examples/shop/docs/widgets/src/write_a_widget.rs#widgets/write-a-widget/3]{meta='title="src/admin/widgets/orders_to_ship.rs"'}

::include[../../go/examples/shop/docs/widgets/write-a-widget/heading/orders_to_ship.go#widgets/write-a-widget/3]{meta='title="admin/widgets/orders_to_ship.go"'}

:::rust
The heading runs with the page. Keep expensive queries in `content` so they can load separately.
:::

:::go
The heading runs with the page, before deferred content, so keep expensive work in `Content`. A `Description() string` method adds the line under the heading.
:::

## Declare a stable name

:::rust
The [naming rule](../resources/labels-and-urls.md#routes) turns `OrdersToShip` into `orders-to-ship`. The name identifies the prop and URL state such as `orders-to-ship[page]=2`. To retain it when renaming the type, set it explicitly.
:::

:::go
The name follows the wire naming rule from the type's name: `OrdersToShip` becomes `orders-to-ship`. It keys the prop and the URL's state, such as `orders-to-ship[page]=2`. A `Name` method sets it explicitly, so a renamed type keeps them.
:::

::include[../../rust/examples/shop/docs/widgets/src/write_a_widget.rs#widgets/write-a-widget/4]{meta='title="src/admin/widgets/orders_to_ship.rs"'}

::include[../../go/examples/shop/docs/widgets/write-a-widget/named/shipping_queue.go#widgets/write-a-widget/4]{meta='title="admin/widgets/shipping_queue.go"'}

:::rust
Use lowercase ASCII words and digits joined by single dashes. Invalid names fail compilation. Keep names unique within a page.
:::

:::go
A name uses lowercase ASCII words and digits joined by single dashes, and is distinct within a page. The boot refuses a name that breaks either rule.
:::

## Restrict the audience

:::rust
Define `ReportPolicy::view_revenue` to admit admins.
:::

:::go
Define an ability for figures that only admins may read.
:::

::include[../../rust/examples/shop/src/policies/report.rs#widgets/write-a-widget/5]{meta='title="src/policies/report.rs"'}

::include[../../go/examples/shop/docs/widgets/write-a-widget/policies/reports.go#widgets/write-a-widget/5]{meta='title="policies/reports.go"'}

:::rust
Export the policy from `crate::policies`. Apply it to both widgets that include revenue. Leave `OrdersByStatus` available to everyone on the dashboard.
:::

:::go
Apply it to the placement.
:::

::include[../../rust/examples/shop/docs/widgets/src/write_a_widget.rs#widgets/write-a-widget/6]{meta='title="src/admin/dashboard.rs"'}

::include[../../go/examples/shop/docs/widgets/write-a-widget/dashboard/dashboard.go#widgets/write-a-widget/6]{meta='title="admin/dashboard.go"'}

:::rust
Full visits and partial reloads check visibility before computing content. Denied users receive neither schema nor data. A [table widget](table-widgets.md) also checks `view_any`.
:::

:::go
Halogen checks visibility before content on full visits and partial reloads. A denied user receives neither the schema nor the data. A table widget also requires its resource's `ViewAny`.
:::

## Place and load a widget

:::rust
| Registration option | Effect |
|---|---|
| `visible_for(ability)` | Check access before loading |
| `eager()` | Include data in the initial response |
| `poll(interval)` | Refresh periodically between writes |
| `live::<Model>()` | Refresh on resource broadcasts |
| `cache(fresh, stale)` | Serve cached data while refreshing stale values |
| `column_span(n)`, `column_span_full()` | Choose grid width |
| `visible_from(ContainerSize)` | Hide below a container width |
| `placeholder_height(pixels)` | Reserve space during loading |
| `on(WidgetPage)` | Select one resource page kind per call |

`poll` and `cache` take lengths of time: a `std::time::Duration`, or a span such as `10.minutes()` with `laravel::time::ToSpan` imported.

Most content loads in a separate request. [Charts](charts.md) wait until visible to load their data and drawing code. A failed request leaves a retry control in that widget.

Responsive hiding can still load stats and tables. Use an ability to restrict private content.
:::

:::go
| Setter of `widgets.New(w)` | Effect |
|---|---|
| `VisibleFor(ability)` | Authorizes before sending content |
| `Eager()` | Computes the content in the initial response |
| `Poll(time.Duration)` | Reloads periodically, pausing during writes |
| `Live[Model]()` | Refreshes after the resource's broadcasts |
| `Cache(fresh, stale)` | Serves fresh data, then stale data while recomputing |
| `ColumnSpan(n)`, `ColumnSpanFull()`, `ResponsiveColumnSpan` | Sets the grid span |
| `VisibleFrom(schema.ContainerSize)` | Hides below a container width |
| `PlaceholderHeight(pixels)` | Reserves loading space |
| `On(pages...)` | Selects resource page kinds: `widgets.PageIndex`, `widgets.PageEdit` and `widgets.PageView` |

Most widgets defer their data into separate requests. Charts wait until visible and load their drawing code then. Eager content delays the initial response. A content failure stays inside the widget, with a retry control.

Responsive hiding isn't authorization. Hidden stats and tables still load, and a hidden chart waits for visibility unless it's eager.
:::

## Keep content current

:::rust
This registration combines order broadcasts with a one-minute polling fallback. The local widget returns an empty overview. Use the same `add_with` call with the counts defined above in your dashboard's `widgets` method.
:::

:::go
Use live updates with a polling fallback.
:::

::include[../../rust/examples/shop/docs/widgets/src/write_a_widget.rs#widgets/write-a-widget/7]{meta='title="src/admin/dashboard.rs"'}

::include[../../go/examples/shop/docs/widgets/write-a-widget/loading/dashboard.go#widgets/write-a-widget/7]{meta='title="admin/dashboard.go"'}

:::rust
A connected Reverb subscription replaces polling and requires `view_any`. A partial reload fetches the widget prop while keeping form and table state. Table widgets follow their own resource automatically.
:::

:::go
A connected live subscription replaces polling, and without a connected Reverb server the polling interval applies. A resource's subscription requires `ViewAny`. A partial reload requests the widget's prop and keeps the surrounding form's and table's state. Table widgets follow their own resource.
:::

## Cache expensive queries

:::rust
In the dashboard, register `RevenuePerWeek` with ten minutes of freshness and a one-hour cache window.
:::

:::go
Set fresh and stale durations.
:::

::include[../../rust/examples/shop/docs/widgets/src/write_a_widget.rs#widgets/write-a-widget/8]{meta='title="src/admin/dashboard.rs"'}

::include[../../go/examples/shop/docs/widgets/write-a-widget/loading/dashboard.go#widgets/write-a-widget/8]{meta='title="admin/dashboard.go"'}

:::rust
During the rest of the hour, users can see stale data while the query runs again. The key includes widget type, user, tenant, validated filters, record or table context and widget URL state.
:::

:::go
This serves fresh content for ten minutes, and stale content while recomputing for the rest of the hour. A key holds the widget's type, the user, the tenant, the validated filters, the surrounding record's or table's state and the widget's URL state, so cached figures aren't shared between users.
:::

## Place content beside records

:::rust
In `OrderResource::header_widgets`, add `OrdersByStatus` to List alone. Keep the required rule for the order number in your form.
:::

:::go
A resource's `HeaderWidgets` and `FooterWidgets` place the same widget types.
:::

::include[../../rust/examples/shop/docs/widgets/src/write_a_widget.rs#widgets/write-a-widget/9]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/widgets/write-a-widget/resource/orders.go#widgets/write-a-widget/9]{meta='title="admin/orders.go"'}

:::rust
Without `on`, the widget appears on List, Edit and View. Overlapping header and footer registrations fail boot. See [resource context](../resources/widgets.md#select-resource-page-kinds) for record keys and list filters.

For custom drawing, implement `CustomWidget` on serializable content. [Register its component](../rust/extending/custom-components.md) in your asset module. It receives the content as `data`.
:::

:::go
Without `On`, a resource widget appears on List, Edit and View. Restrict it when its content needs a record's or a table's context. [Add widgets to resource pages](../resources/widgets.md#select-resource-page-kinds) covers record keys and list filters.

For custom drawing, return `widgets.NewCustom(data)` and [register its component](../rust/extending/custom-components.md) in your asset module. The component receives the data as `data`, and `halogentest.CustomWidgetData` checks it against the component's schema.
:::

## Troubleshooting

### Repeated registration

:::rust
```text
the widget `orders-to-ship` is added twice
```
:::

:::go
```text
halogen: the admin panel's dashboard at "": its widgets place the orders-to-ship widget twice: place it once
```
:::

Keep one :rust[registration]:go[placement] of the widget in the page's list.

### Shared name

:::rust
```text
the widgets `crate::admin::widgets::OrdersToShip` and `crate::reports::OrdersToShip` share the name `orders-to-ship`: declare another for one of them with `#[widget(name = "..")]`
```

Assign distinct names with `#[widget(name = "..")]`. Implementing the trait without deriving the widget name also fails compilation. Test visibility separately from deferred loading.
:::

:::go
```text
halogen: the admin panel's dashboard at "": its widgets widgets.OrdersToShip and widgets.ShippingQueue share the name orders-to-ship: give one of them another with a Name method
```

Give different widget types on one page names of their own, with a `Name` method. Test visibility apart from deferred loading: `halogentest.AssertWidgetVisible` and `AssertWidgetHidden` tell a denied widget from one that waits to load, as [Test pages, dashboards and widgets](../rust/testing/pages-and-widgets.md) shows.
:::

## See also

:::rust
- How-to: [Build a dashboard](dashboards.md)
- Reference: [Stats widgets](stats.md)
- Testing: [Test pages, dashboards and widgets](../rust/testing/pages-and-widgets.md)
:::

:::go
- How-to: [Build a dashboard](dashboards.md)
- Reference: [Stats widgets](stats.md)
- How-to: [Add widgets to resource pages](../resources/widgets.md#register-a-list-summary)
- Testing: [Test pages, dashboards and widgets](../rust/testing/pages-and-widgets.md)
:::
