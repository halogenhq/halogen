# Dashboards & Widgets

Show figures, charts and tables on your panel's pages, and choose who sees them and when they refresh.

## Introduction

A widget is a block on a page that answers a question at a glance, such as how many orders are waiting to ship. This one counts the orders in two states and links each count to its list:

```go title="admin/orders_to_ship.go" preview="A widget headed To ship with two linked stat cards, Pending showing 7 and Processing showing 6."
import (
	"context"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/widgets"

	"shop/models"
)

// OrdersToShip is the orders that wait to leave the warehouse, each figure a
// link to its tab of the list.
type OrdersToShip struct{}

func (OrdersToShip) Heading(context.Context, *widgets.Context[models.User, struct{}]) string {
	return "To ship"
}

func (OrdersToShip) Content(ctx context.Context, c *widgets.Context[models.User, struct{}]) (*widgets.StatsOverview, error) {
	orders := Orders()
	figure := func(status models.OrderStatus, label string, icon schema.Icon, tab string) (*widgets.Stat, error) {
		stat, err := widgets.NewStatAggregate(c.Scope(model.Query[models.Order]()).WhereEq("status", status)).
			Label(label).
			Count(ctx)
		if err != nil {
			return nil, err
		}
		url, err := widgets.NewListURL(orders).Tab(tab).URL(ctx)
		if err != nil {
			return nil, err
		}

		return stat.Icon(icon).URL(url), nil
	}
	pending, err := figure(models.OrderStatusPending, "Pending", schema.IconClock, "pending")
	if err != nil {
		return nil, err
	}
	processing, err := figure(models.OrderStatusProcessing, "Processing", schema.IconPackage, "processing")
	if err != nil {
		return nil, err
	}

	return widgets.NewStatsOverview(pending, processing), nil
}

```

This widget is in the `admin` package because it uses the orders resource, which is there too. A widget in `admin/widgets` can't import `admin`, because your dashboard already imports `admin/widgets`.

The widget is a type, and its `Content` method returns what it shows. You then place it on a [dashboard](dashboards.md), on the [pages of a resource](dashboards.md#resource-widgets) or on a [custom page](../panels/custom-pages.md#adding-widgets).

There are four kinds of widget:

- [Stats](stats.md) show single figures, with a comparison, a small line or a goal.
- [Charts](charts.md) draw series, shares and trends over time.
- [Table widgets](dashboards.md#table-widgets) list a resource's records, with the actions of each row.
- [Custom widgets](#drawing-a-widget-yourself) pass your data to a component that you write.

Each widget loads its own data. If one query is slow, the rest of the page doesn't wait for it. If a query fails, only that widget shows an error, and the user may press **Try again**.

## Writing a widget

You may create a widget with a command. In this example, it counts the records of the `Order` model:

```sh
laravel make:halogen-widget OrdersToShip --model Order
```

By default, you get stats, as you do with `--stats`. To count several models side by side, repeat the option, as in `--model Order --model Customer`. Pass `--chart` for a chart instead, which counts the records of each day. You may only pass one kind.

If a resource of your panel lists the model, only users who may list its records see the figures. If none does, everyone who opens the page sees them.

If you leave out the model, the widget says "No data yet" until you give it your own figures.

For a table of five records, pass `--table --model Order`. It shows the latest if the model has a `created_at` time.

The command writes `admin/widgets/orders_to_ship.go` and prints the line to add to your dashboard. If your panel is in another package, pass the name of that package with `--dir`.

### Reading the right records

The `Content` method receives a context, which knows who is looking at the page. Pass each query through `c.Scope`, as the first example does. A user then only counts the records that the [scope of the resource](../users/authorization.md#scoping) lets them reach. In a panel with tenants, they only count those of the current tenant.

:::warning
A query that you don't pass through `Scope` only has the conditions that you wrote. The same is true for a model that has no resource in the panel.

The scope also doesn't ask whether the user may list the records at all. The command writes that check for you. In a query of your own, check the ability first, or use `VisibleFor`, as [explained below](#choosing-who-sees-a-widget).
:::

The context also gives you:

- `User()`, the user who opened the page.
- `Filters()`, the [filters of the dashboard](dashboards.md#sharing-filters-between-widgets).
- `TableQuery()`, `RecordKey()` and `Page()`, which tell you [where on a resource](dashboards.md#resource-widgets) the widget is.
- `ChartFilter()`, the choice made [above a chart](charts.md#filtering-one-chart).

The types of the user and the filters must match the page. If they don't, the panel refuses to start. On a resource or a custom page, there are no filters, so use `struct{}`.

## Setting the heading

You may show a heading above the widget. Add a `Heading` method, which receives the context. The `Description` method, which receives the same, adds a line below it:

```go title="admin/orders_to_ship.go" preview="A widget headed To ship, Olivia Brooks, with a line of text above two stat cards."

func (OrdersToShip) Heading(_ context.Context, c *widgets.Context[models.User, struct{}]) string {
	return "To ship, " + c.User().Name
}

func (OrdersToShip) Description(context.Context, *widgets.Context[models.User, struct{}]) string {
	return "Orders that haven't left the warehouse."
}

```

The page waits for the heading, so don't run a slow query in it. Keep your queries in `Content`.

### Naming a widget

Each widget has a name, which comes from its type. For example, `OrdersToShip` becomes `orders-to-ship`. When the user filters a chart or sorts a table, the name appears in the address of the page. It also names the Inertia prop that holds the data, such as `widget:orders-to-ship`.

If you rename the type, links that your team has saved lose that choice. You may keep the old name using a `Name` method:

```go title="admin/shipping_queue.go"

// ShippingQueue keeps the name orders-to-ship, and with it the prop and the
// query string of its earlier type.
type ShippingQueue struct{}

func (ShippingQueue) Name() string { return "orders-to-ship" }

```

Use lowercase words and digits, joined by single hyphens. Give each widget on a page a name of its own. If a dashboard has two of the same name, the panel refuses to start. On a resource, Halogen doesn't compare the names above the content with the ones below it.

## Choosing who sees a widget

Some figures aren't for everyone. The `VisibleFor` method takes an ability of a [policy](../users/authorization.md). First, write the ability:

```go title="policies/reports.go"
import (
	"context"

	"go.laravel.com/auth"

	"shop/models"
)

// ViewRevenue lets the admins read the shop's revenue.
func ViewRevenue() auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		return auth.Allow(user.Role == models.RoleAdmin)
	}
}

```

Then, pass it where you place the widget. In this example, only admins see the revenue, and the whole team sees the order statuses:

```go title="admin/dashboard.go"

// ShopDashboard shows the shop's figures, its revenue to the admins alone.
func ShopDashboard() *halogen.Dashboard[models.User, struct{}] {
	return panels.NewDashboard[struct{}]("").
		Widgets(
			halogenwidgets.New(widgets.ShopOverview{}).Eager().VisibleFor(policies.ViewRevenue),
			halogenwidgets.New(widgets.RevenuePerWeek{}).VisibleFor(policies.ViewRevenue),
			halogenwidgets.New(widgets.OrdersByStatus{}),
		)
}

```

Users without the ability don't see the widget, and its query never runs for them. Halogen asks again each time the widget reloads.

To place a widget, pass it to `widgets.New`. Then, chain the options on what it returns.

## Loading the data

By default, stats and tables load right after the page appears. Charts wait until the user scrolls to them.

If the figures should be there from the start, use the `Eager` method, as the overview in the last example does. The page then waits for the widget, so only use it for fast queries.

### Reserving space

While a widget loads, it takes up about the height that its kind usually has. If yours is much taller, the page may move when the data arrives. You may set the height in pixels using the `PlaceholderHeight` method:

```go title="admin/dashboard.go"

// tallRevenue holds 400 pixels for the chart while it loads.
func tallRevenue() *halogenwidgets.Item {
	return halogenwidgets.New(widgets.RevenuePerWeek{}).PlaceholderHeight(400)
}

```

## Keeping the figures current

By default, a widget doesn't change while the page is open. The `Live` method reloads it when someone changes a record of the model you name, and the `Poll` method reloads it at an interval:

```go title="admin/dashboard.go"

// ordersToShip refreshes as orders change, and every minute without a
// broadcast server.
func ordersToShip() *halogenwidgets.Item {
	return halogenwidgets.New(OrdersToShip{}).Live[models.Order]().Poll(time.Minute)
}

```

Live updates need a panel that [broadcasts its changes](../panels/realtime.md#widgets), and the user must be allowed to list the model's records. If you set both, the interval is only used while live updates are unavailable. A table widget follows the changes of its own resource without `Live`.

### Caching a slow query

If a query is slow and its result may be a little old, use the `Cache` method. It takes two durations, each a `time.Duration`:

```go title="admin/dashboard.go"

// revenuePerWeek serves its chart fresh for ten minutes, then stale while it
// recomputes, for the rest of the hour.
func revenuePerWeek() *halogenwidgets.Item {
	return halogenwidgets.New(widgets.RevenuePerWeek{}).Cache(10*time.Minute, time.Hour)
}

```

For the first ten minutes, the user sees the saved figures. For the rest of the hour, they still see them at once, and Halogen calculates new ones in the background. After an hour, the widget waits for its query again.

Each user has their own copy, because the scope may differ between them. There is also a separate copy for each panel, page, tenant, language and time zone, and for each filter, search or range that the user chooses.

## Drawing a widget yourself

If none of the kinds fits, you may write the component yourself. Return your data with `widgets.NewCustom`, and name the component in its `Component` method. In this example, the component receives two counts:

```go title="admin/widgets/packing_line.go"
import (
	"context"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/widgets"

	"shop/models"
)

// PackingLineData is what the PackingLine component receives.
type PackingLineData struct {
	Pending    int `json:"pending"`
	Processing int `json:"processing"`
}

func (PackingLineData) Component() string { return "PackingLine" }
func (PackingLineData) WhenVisible() bool { return true }

// PackingLine is the orders on their way through the warehouse.
type PackingLine struct{}

func (PackingLine) Heading(context.Context, *widgets.Context[models.User, struct{}]) string {
	return "Packing line"
}

func (PackingLine) Content(ctx context.Context, c *widgets.Context[models.User, struct{}]) (*widgets.Custom[PackingLineData], error) {
	orders := c.Scope(model.Query[models.Order]())
	pending, err := orders.WhereEq("status", models.OrderStatusPending).Count(ctx)
	if err != nil {
		return nil, err
	}
	processing, err := orders.WhereEq("status", models.OrderStatusProcessing).Count(ctx)
	if err != nil {
		return nil, err
	}

	return widgets.NewCustom(PackingLineData{Pending: pending, Processing: processing}), nil
}

```

The component receives this data as `props`, and the widget's heading and settings as `widget`. The panel already draws the heading, so you only draw the content:

```tsx title="resources/js/halogen/components/packing-line.tsx" tab="React" tab-group="renderer"
import type { CustomWidgetProps } from '@halogenhq/core';

type PackingLineData = { pending: number; processing: number };

export default function PackingLine({ props }: CustomWidgetProps<PackingLineData>) {
    return (
        <p>
            {props.pending} waiting, {props.processing} on the packing table
        </p>
    );
}
```

```svelte title="resources/js/halogen/components/packing-line.svelte" tab="Svelte" tab-group="renderer"
<script lang="ts">
    import type { CustomWidgetProps } from '@halogenhq/core';

    type PackingLineData = { pending: number; processing: number };

    let { props }: CustomWidgetProps<PackingLineData> = $props();
</script>

<p>{props.pending} waiting, {props.processing} on the packing table</p>
```

```vue title="resources/js/halogen/components/packing-line.vue" tab="Vue" tab-group="renderer"
<script setup lang="ts">
import type { CustomWidgetProps } from '@halogenhq/core';

type PackingLineData = { pending: number; processing: number };

defineProps<CustomWidgetProps<PackingLineData>>();
</script>

<template>
    <p>{{ props.pending }} waiting, {{ props.processing }} on the packing table</p>
</template>
```

Then, register the component under the same name:

```ts title="resources/js/halogen-extensions.ts" tab="React" tab-group="renderer"
import { registerHalogenComponent } from '@halogenhq/core/registry';

registerHalogenComponent('PackingLine', () => import('./halogen/components/packing-line'));
```

```ts title="resources/js/halogen-extensions.ts" tab="Svelte" tab-group="renderer"
import { registerHalogenComponent } from '@halogenhq/core/registry';

registerHalogenComponent('PackingLine', () => import('./halogen/components/packing-line.svelte'));
```

```ts title="resources/js/halogen-extensions.ts" tab="Vue" tab-group="renderer"
import { registerHalogenComponent } from '@halogenhq/core/registry';

registerHalogenComponent('PackingLine', () => import('./halogen/components/packing-line.vue'));
```

By default, the data loads right after the page. Here, the `WhenVisible` method makes it wait until the user scrolls to the widget, as a chart does.

To set up the build of your components, read about [custom components](../customization/custom-components.md).

## Available methods

This table lists every option on this page. The options for a widget's width and place are on the [dashboards page](dashboards.md#available-methods).

| Option | Method | Does |
|---|---|---|
| Content | `Content` | Returns the stats, chart, table or data that the widget shows. |
| Heading | `Heading` | Sets the heading, for everyone or from the context. |
| Description | `Description` | Adds a line below the heading. |
| Name | `Name` | Replaces the name taken from the type. |
| Scope | `Context.Scope` | Keeps a query to the records the user may reach. |
| User | `Context.User` | Returns the user who opened the page. |
| Filters | `Context.Filters` | Returns the filters of the dashboard. |
| Place | `Context.TableQuery`, `RecordKey`, `Page` | Describes the resource page around the widget. |
| Chart filter | `Context.ChartFilter` | Returns the choice made above a chart. |

| Placement | `widgets.New` | Places the widget on a page, with its options. |
| Audience | `VisibleFor` | Shows the widget to users with an ability. |
| First load | `Eager` | Sends the data with the page. |
| Reserved height | `PlaceholderHeight` | Holds a height in pixels while the data loads. |
| Live updates | `Live` | Reloads when a model's records change. |
| Interval | `Poll` | Reloads at an interval. |
| Cache | `Cache` | Keeps the data, and refreshes it in the background. |
| Custom component | `NewCustom`, `Component` | Hands the data to your component. |
| Custom loading | `WhenVisible` | Waits until the widget is on the screen. |
