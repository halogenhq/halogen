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

Build a **To ship** widget that counts pending and processing orders and links each count to its list tab. Use the same declaration on a [dashboard](index.md) or a resource page.

## Generate the declaration

Generate a stats overview for the shipping queue.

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

## Compute scoped content

Derive `Widget` for the name. Implement the trait with `User`, no filters and `StatsOverviewWidget` content. The async method builds both counts from scoped order queries and links them with `ListUrl<OrderResource>`.

::include[../../../rust/examples/shop/docs/widgets/src/write_a_widget.rs#widgets/write-a-widget/2]{meta='title="src/admin/widgets/orders_to_ship.rs"'}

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

::include[../../../rust/examples/shop/docs/widgets/src/write_a_widget.rs#widgets/write-a-widget/3]{meta='title="src/admin/widgets/orders_to_ship.rs"'}

The heading runs with the page. Keep expensive queries in `content` so they can load separately.

## Declare a stable name

The [naming rule](../reference/routes.md) turns `OrdersToShip` into `orders-to-ship`. The name identifies the prop and URL state such as `orders-to-ship[page]=2`. To retain it when renaming the type, set it explicitly.

::include[../../../rust/examples/shop/docs/widgets/src/write_a_widget.rs#widgets/write-a-widget/4]{meta='title="src/admin/widgets/orders_to_ship.rs"'}

Use lowercase ASCII words and digits joined by single dashes. Invalid names fail compilation. Keep names unique within a page.

## Restrict the audience

Define `ReportPolicy::view_revenue` to admit admins.

::include[../../../rust/examples/shop/src/policies/report.rs#widgets/write-a-widget/5]{meta='title="src/policies/report.rs"'}

Export the policy from `crate::policies`. Apply it to both widgets that include revenue. Leave `OrdersByStatus` available to everyone on the dashboard.

::include[../../../rust/examples/shop/docs/widgets/src/write_a_widget.rs#widgets/write-a-widget/6]{meta='title="src/admin/dashboard.rs"'}

Full visits and partial reloads check visibility before computing content. Denied users receive neither schema nor data. A [table widget](table-widgets.md) also checks `view_any`.

## Place and load a widget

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

## Keep content current

This registration combines order broadcasts with a one-minute polling fallback. The local widget returns an empty overview. Use the same `add_with` call with the counts defined above in your dashboard's `widgets` method.

::include[../../../rust/examples/shop/docs/widgets/src/write_a_widget.rs#widgets/write-a-widget/7]{meta='title="src/admin/dashboard.rs"'}

A connected Reverb subscription replaces polling and requires `view_any`. A partial reload fetches the widget prop while keeping form and table state. Table widgets follow their own resource automatically.

## Cache expensive queries

In the dashboard, register `RevenuePerWeek` with ten minutes of freshness and a one-hour cache window.

::include[../../../rust/examples/shop/docs/widgets/src/write_a_widget.rs#widgets/write-a-widget/8]{meta='title="src/admin/dashboard.rs"'}

During the rest of the hour, users can see stale data while the query runs again. The key includes widget type, user, tenant, validated filters, record or table context and widget URL state.

## Place content beside records

In `OrderResource::header_widgets`, add `OrdersByStatus` to List alone. Keep the required rule for the order number in your form.

::include[../../../rust/examples/shop/docs/widgets/src/write_a_widget.rs#widgets/write-a-widget/9]{meta='title="src/admin/resources/orders.rs"'}

Without `on`, the widget appears on List, Edit and View. Overlapping header and footer registrations fail boot. See [resource context](../resources/widgets.md) for record keys and list filters.

For custom drawing, implement `CustomWidget` on serializable content. [Register its component](../extending/custom-components.md) in your asset module. It receives the content as `data`.

## Troubleshooting

### Repeated registration

```text
the widget `orders-to-ship` is added twice
```

Keep one registration of the widget in the page's list.

### Shared name

```text
the widgets `crate::admin::widgets::OrdersToShip` and `crate::reports::OrdersToShip` share the name `orders-to-ship`: declare another for one of them with `#[widget(name = "..")]`
```

Assign distinct names with `#[widget(name = "..")]`. Implementing the trait without deriving the widget name also fails compilation. Test visibility separately from deferred loading.

## See also

- How-to: [Build a dashboard](dashboards.md)
- Reference: [Stats widgets](stats.md)
- Testing: [Test pages, dashboards and widgets](../testing/pages-and-widgets.md)
