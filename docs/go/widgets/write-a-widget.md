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
---

A widget computes content for the acting user and can be placed on several pages without duplicating its query.

Read [Dashboards and widgets](index.md) for the page model. Choose [stats](stats.md), [charts](charts.md) or a [resource table](table-widgets.md) as its content.

## Generate the declaration

Create a stats overview:

```sh
laravel make:halogen-widget OrdersToShip --model Order
```

The generator writes the widget in `admin/widgets/orders_to_ship.go` and prints the line that places it, `widgets.New(widgets.OrdersToShip{})`, in a dashboard's `Widgets` or a resource's `HeaderWidgets` or `FooterWidgets`. Select one kind:

| Flag | Effect |
|---|---|
| `--stats` | Stats overview; the default. |
| `--chart` | A chart. |
| `--table` | A table of the `--model`'s records. |
| `--model Order` | The model of `models` whose records the widget counts or lists. |
| `--dir admin` | The panel's package directory. |

A table requires a model. Inspect the generated query before using its figures for decisions.

## Compute scoped content

A widget is a type, usually an empty struct, with a `Content` method that returns its content for the request:

::include[../../../go/examples/shop/docs/widgets/write-a-widget/widgets/orders_to_ship.go#widgets/write-a-widget/2]{meta='title="admin/widgets/orders_to_ship.go"'}

Pass `c.Scope` queries to aggregates. Aggregates don't infer resource scopes from their columns. Without a registered resource for the model, `Scope` leaves the query unchanged.

| Context method | Value |
|---|---|
| `User()` | Acting panel user. |
| `Filters()` | Validated dashboard filters. |
| `Scope(query)` | Query restricted by the registered model resource. |
| `TableQuery()` | Surrounding resource list state, and whether there is one. |
| `RecordKey()` | Edit or View route key, or empty. |
| `Page()` | Resource page kind, and false on dashboards. |
| `ChartFilter(options...)` | Chart selection, falling back to its default. |

Use `struct{}` as the filters of resource widgets and of dashboards without filters. A `Heading` method gives the widget its heading for the request, from the context when it depends on it:

::include[../../../go/examples/shop/docs/widgets/write-a-widget/heading/orders_to_ship.go#widgets/write-a-widget/3]{meta='title="admin/widgets/orders_to_ship.go"'}

The heading runs with the page, before deferred content. Keep expensive data work in `Content`. A `Description() string` method adds the line under the heading.

## Declare a stable name

The name follows the wire naming rule from the type's name: `OrdersToShip` becomes `orders-to-ship`. It keys the prop and URL state, such as `orders-to-ship[page]=2`. A `Name` method sets it explicitly, so that a renamed type keeps them:

::include[../../../go/examples/shop/docs/widgets/write-a-widget/named/shipping_queue.go#widgets/write-a-widget/4]{meta='title="admin/widgets/shipping_queue.go"'}

Names must use lowercase ASCII words and digits joined by single dashes, and must be distinct within a page; the boot refuses a name that breaks either rule.

## Restrict the audience

Define an ability for figures that only admins may read:

::include[../../../go/examples/shop/docs/widgets/write-a-widget/policies/reports.go#widgets/write-a-widget/5]{meta='title="policies/reports.go"'}

Apply it to the registration:

::include[../../../go/examples/shop/docs/widgets/write-a-widget/dashboard/dashboard.go#widgets/write-a-widget/6]{meta='title="admin/dashboard.go"'}

Halogen checks visibility before content on full visits and partial reloads. Denied users receive neither schema nor data. A table widget additionally requires its resource's `ViewAny`.

## Place and load a widget

| Setter of `widgets.New(w)` | Effect |
|---|---|
| `VisibleFor(ability)` | Authorizes before sending content. |
| `Eager()` | Computes content in the initial response. |
| `Poll(time.Duration)` | Reloads periodically, pausing during writes. |
| `Live[Model]()` | Refreshes after resource broadcasts. |
| `Cache(fresh, stale)` | Uses fresh data, then stale data while recomputing. |
| `ColumnSpan(n)`, `ColumnSpanFull()`, `ResponsiveColumnSpan` | Sets the grid span. |
| `VisibleFrom(schema.ContainerSize)` | Hides below a container width. |
| `PlaceholderHeight(pixels)` | Reserves loading space. |
| `On(pages...)` | Selects resource page kinds, `halogen.WidgetPageIndex`, `WidgetPageEdit` and `WidgetPageView`. |

Most widgets defer data into separate requests. Charts wait until visible and load their drawing code then. Eager content delays the initial response. A content failure stays inside the widget with a retry control.

Responsive hiding isn't authorization. Hidden stats and tables can still load; a hidden chart waits for visibility unless eager.

## Keep content current

Use live updates with a polling fallback:

::include[../../../go/examples/shop/docs/widgets/write-a-widget/loading/dashboard.go#widgets/write-a-widget/7]{meta='title="admin/dashboard.go"'}

Connected live subscriptions replace polling. Without a connected Reverb server, the polling interval applies. A resource subscription requires `ViewAny`. Partial reloads request the widget prop and retain surrounding form and table state. Table widgets follow their own resource automatically.

## Cache expensive queries

Set fresh and stale durations:

::include[../../../go/examples/shop/docs/widgets/write-a-widget/loading/dashboard.go#widgets/write-a-widget/8]{meta='title="admin/dashboard.go"'}

This serves fresh content for ten minutes and stale content while recomputing for the rest of the hour. Keys include widget type, user, tenant, validated filters, surrounding record or table state and widget URL state. Cached figures aren't shared between users.

## Place content beside records

A resource's `HeaderWidgets` and `FooterWidgets` place the same widget types:

::include[../../../go/examples/shop/docs/widgets/write-a-widget/resource/orders.go#widgets/write-a-widget/9]{meta='title="admin/orders.go"'}

Without `On`, a resource widget appears on List, Edit and View. Restrict it when its content requires record or table context. [Add widgets to resource pages](../resources/widgets.md) covers contextual queries.

For custom drawing, return `widgets.NewCustom(data)` and register its component through an [asset module](../extending/asset-modules.md). The component receives the data as `data`, and `halogentest.CustomWidgetData` checks it against the component's schema; Shared's [custom components guide](../../shared/custom-components.md) draws it.

## Troubleshooting

### Repeated registration

```text
halogen: the admin panel's dashboard at "": its widgets place the orders-to-ship widget twice: place it once
```

Place each widget once in a page's list.

### Shared name

```text
halogen: the admin panel's dashboard at "": its widgets widgets.OrdersToShip and widgets.ShippingQueue share the name orders-to-ship: give one of them another with a Name method
```

Give different widget types on one page names of their own, with a `Name` method. `halogentest.AssertWidgetVisible` and `AssertWidgetHidden` tell a denied widget from one that waits to load.

## See also

- Reference: [Stats widgets](stats.md)
- Reference: [Chart widgets](charts.md)
- How-to: [Build a dashboard](dashboards.md)
- How-to: [Add widgets to resource pages](../resources/widgets.md)
