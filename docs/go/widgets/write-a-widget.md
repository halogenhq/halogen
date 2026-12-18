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

Build a **To ship** widget that counts the orders waiting to ship, and place the same declaration on a [dashboard](index.md) or a resource page. Choose [stats](stats.md), [charts](charts.md) or a [resource table](table-widgets.md) as its content.

## Generate the declaration

Generate a stats overview for the shipping queue.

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

## Compute scoped content

A widget is a type, usually an empty struct, with a `Content` method that returns its content for the request. Its context gives the user, the filters and the queries' scope.

::include[../../../go/examples/shop/docs/widgets/write-a-widget/widgets/orders_to_ship.go#widgets/write-a-widget/2]{meta='title="admin/widgets/orders_to_ship.go"'}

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

::include[../../../go/examples/shop/docs/widgets/write-a-widget/heading/orders_to_ship.go#widgets/write-a-widget/3]{meta='title="admin/widgets/orders_to_ship.go"'}

The heading runs with the page, before deferred content, so keep expensive work in `Content`. A `Description() string` method adds the line under the heading.

## Declare a stable name

The name follows the wire naming rule from the type's name: `OrdersToShip` becomes `orders-to-ship`. It keys the prop and the URL's state, such as `orders-to-ship[page]=2`. A `Name` method sets it explicitly, so a renamed type keeps them.

::include[../../../go/examples/shop/docs/widgets/write-a-widget/named/shipping_queue.go#widgets/write-a-widget/4]{meta='title="admin/widgets/shipping_queue.go"'}

A name uses lowercase ASCII words and digits joined by single dashes, and is distinct within a page. The boot refuses a name that breaks either rule.

## Restrict the audience

Define an ability for figures that only admins may read.

::include[../../../go/examples/shop/docs/widgets/write-a-widget/policies/reports.go#widgets/write-a-widget/5]{meta='title="policies/reports.go"'}

Apply it to the placement.

::include[../../../go/examples/shop/docs/widgets/write-a-widget/dashboard/dashboard.go#widgets/write-a-widget/6]{meta='title="admin/dashboard.go"'}

Halogen checks visibility before content on full visits and partial reloads. A denied user receives neither the schema nor the data. A table widget also requires its resource's `ViewAny`.

## Place and load a widget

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

## Keep content current

Use live updates with a polling fallback.

::include[../../../go/examples/shop/docs/widgets/write-a-widget/loading/dashboard.go#widgets/write-a-widget/7]{meta='title="admin/dashboard.go"'}

A connected live subscription replaces polling, and without a connected Reverb server the polling interval applies. A resource's subscription requires `ViewAny`. A partial reload requests the widget's prop and keeps the surrounding form's and table's state. Table widgets follow their own resource.

## Cache expensive queries

Set fresh and stale durations.

::include[../../../go/examples/shop/docs/widgets/write-a-widget/loading/dashboard.go#widgets/write-a-widget/8]{meta='title="admin/dashboard.go"'}

This serves fresh content for ten minutes, and stale content while recomputing for the rest of the hour. A key holds the widget's type, the user, the tenant, the validated filters, the surrounding record's or table's state and the widget's URL state, so cached figures aren't shared between users.

## Place content beside records

A resource's `HeaderWidgets` and `FooterWidgets` place the same widget types.

::include[../../../go/examples/shop/docs/widgets/write-a-widget/resource/orders.go#widgets/write-a-widget/9]{meta='title="admin/orders.go"'}

Without `On`, a resource widget appears on List, Edit and View. Restrict it when its content needs a record's or a table's context. [Add widgets to resource pages](../resources/widgets.md) covers record keys and list filters.

For custom drawing, return `widgets.NewCustom(data)` and [register its component](../extending/custom-components.md) in your asset module. The component receives the data as `data`, and `halogentest.CustomWidgetData` checks it against the component's schema.

## Troubleshooting

### Repeated registration

```text
halogen: the admin panel's dashboard at "": its widgets place the orders-to-ship widget twice: place it once
```

Keep one placement of the widget in the page's list.

### Shared name

```text
halogen: the admin panel's dashboard at "": its widgets widgets.OrdersToShip and widgets.ShippingQueue share the name orders-to-ship: give one of them another with a Name method
```

Give different widget types on one page names of their own, with a `Name` method. Test visibility apart from deferred loading: `halogentest.AssertWidgetVisible` and `AssertWidgetHidden` tell a denied widget from one that waits to load, as [Test pages, dashboards and widgets](../testing/pages-and-widgets.md) shows.

## See also

- How-to: [Build a dashboard](dashboards.md)
- Reference: [Stats widgets](stats.md)
- How-to: [Add widgets to resource pages](../resources/widgets.md)
- Testing: [Test pages, dashboards and widgets](../testing/pages-and-widgets.md)
