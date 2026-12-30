# Dashboards & Widgets

Show figures, charts and tables on your panel's pages, and choose who sees them and when they refresh.

## Introduction

A widget is a block on a page that answers a question at a glance, such as how many orders are waiting to ship. This one counts the orders in two states and links each count to its list:

```php title="app/Admin/Widgets/OrdersToShip.php" preview="A widget headed To ship with two linked stat cards, Pending showing 7 and Processing showing 6."
use App\Admin\OrderResource;
use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Schema\Icon;
use Halogen\Widgets\Context;
use Halogen\Widgets\ListUrl;
use Halogen\Widgets\Stat;
use Halogen\Widgets\StatsOverview;
use Halogen\Widgets\StatsOverviewWidget;

final class OrdersToShip extends StatsOverviewWidget
{
    public function heading(Context $context): string
    {
        return 'To ship';
    }

    public function content(Context $context): StatsOverview
    {
        $orders = $context->scope(Order::query());

        return StatsOverview::make([
            Stat::count('Pending', $orders->clone()->where('status', OrderStatus::Pending))
                ->icon(Icon::Clock)
                ->url(ListUrl::to(OrderResource::class)->tab('pending')),
            Stat::count('Processing', $orders->clone()->where('status', OrderStatus::Processing))
                ->icon(Icon::Package)
                ->url(ListUrl::to(OrderResource::class)->tab('processing')),
        ]);
    }
}
```

The widget is a class, and its `content` method returns what it shows. You then place it on a [dashboard](dashboards.md), on the [pages of a resource](dashboards.md#resource-widgets) or on a [custom page](../panels/custom-pages.md#adding-widgets).

There are four kinds of widget:

- [Stats](stats.md) show single figures, with a comparison, a small line or a goal.
- [Charts](charts.md) draw series, shares and trends over time.
- [Table widgets](dashboards.md#table-widgets) list a resource's records, with the actions of each row.
- [Custom widgets](#drawing-a-widget-yourself) pass your data to a component that you write.

Each widget loads its own data. If one query is slow, the rest of the page doesn't wait for it. If a query fails, only that widget shows an error, and the user may press **Try again**.

## Writing a widget

You may create a widget with a command. In this example, it counts the records of the `Order` model:

```sh
php artisan make:halogen-widget OrdersToShip --model=Order
```

By default, you get stats, as you do with `--stats`. To count several models side by side, repeat the option, as in `--model=Order --model=Customer`. Pass `--chart` for a chart instead, which counts the records of each day. You may only pass one kind.

If a resource of your panel lists the model, only users who may list its records see the figures. If none does, everyone who opens the page sees them.

If you leave out the model, the widget says "No data yet" until you give it your own figures.

For a table of five records, pass `--table --resource=OrderResource`, and leave out `--model`. It shows the latest if the model has timestamps.

The command writes `app/Admin/Widgets/OrdersToShip.php` and tells you where to add it. In a panel with another ID, name it with `--panel`. To replace a file that exists, add `--force`.

### Reading the right records

The `content` method receives a context, which knows who is looking at the page. Pass each query through `$context->scope`, as the first example does. A user then only counts the records that the [scope of the resource](../users/authorization.md#scoping) lets them reach. In a panel with tenants, they only count those of the current tenant.

:::warning
A query that you don't pass through `scope` only has the conditions that you wrote. The same is true for a model that has no resource in the panel. In a panel with tenants, `scope` refuses such a model, because nothing says which tenant its records belong to.

The scope also doesn't ask whether the user may list the records at all. The command writes that check for you. In a query of your own, check the ability first, or use `visibleFor`, as [explained below](#choosing-who-sees-a-widget).
:::

The context also gives you:

- `$context->filters`, the [filters of the dashboard](dashboards.md#sharing-filters-between-widgets).
- `$context->tableQuery()`, `$context->record()` and `$context->page`, which tell you [where on a resource](dashboards.md#resource-widgets) the widget is.
- `$context->filter`, the choice made [above a chart](charts.md#filtering-one-chart).

For the user who opened the page, use `Auth::user()`.

## Setting the heading

You may show a heading above the widget. Add a `heading` method, which receives the context. The `description` method adds a line below it:

```php title="app/Admin/Widgets/OrdersToShip.php" preview="A widget headed To ship, Olivia Brooks, with a line of text above two stat cards."
use Halogen\Widgets\Context;
use Illuminate\Support\Facades\Auth;

public function heading(Context $context): string
{
    return 'To ship, '.Auth::user()?->name;
}

public function description(Context $context): string
{
    return "Orders that haven't left the warehouse.";
}
```

The page waits for the heading, so don't run a slow query in it. Keep your queries in `content`.

### Naming a widget

Each widget has a name, which comes from its class. For example, `OrdersToShip` becomes `orders-to-ship`. When the user filters a chart or sorts a table, the name appears in the address of the page. It also names the Inertia prop that holds the data, such as `widget:orders-to-ship`.

If you rename the class, links that your team has saved lose that choice. You may keep the old name using a `name` method:

```php title="app/Admin/Widgets/ShippingQueue.php"
public function name(): string
{
    return 'orders-to-ship';
}
```

Use lowercase words and digits, joined by single hyphens. Give each widget on a page a name of its own. If a page has two of the same name, it shows an error.

## Choosing who sees a widget

Some figures aren't for everyone. The `visibleFor` method takes an ability of a [policy](../users/authorization.md) or a gate. First, write the ability:

```php title="app/Providers/AppServiceProvider.php"
use App\Models\User;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\ServiceProvider;

final class AppServiceProvider extends ServiceProvider
{
    public function boot(): void
    {
        Gate::define('view-revenue', fn (User $user): bool => $user->isAdmin());
    }
}
```

Then, pass it where you place the widget. In this example, only admins see the revenue, and the whole team sees the order statuses:

```php title="app/Admin/Dashboards/ShopDashboard.php"
use App\Admin\Widgets\OrdersByStatus;
use App\Admin\Widgets\RevenuePerWeek;
use App\Admin\Widgets\ShopOverview;
use Halogen\Attributes\Slug;
use Halogen\Dashboard;

#[Slug('')]
final class ShopDashboard extends Dashboard
{
    public function ability(): string
    {
        return 'open-admin';
    }

    public function widgets(): array
    {
        return [
            ShopOverview::make()->eager()->visibleFor('view-revenue'),
            RevenuePerWeek::make()->visibleFor('view-revenue'),
            OrdersByStatus::class,
        ];
    }
}
```

Users without the ability don't see the widget, and its query never runs for them. Halogen asks again each time the widget reloads.

To place a widget with the defaults, add its class. To set options, call `make` on it and chain them.

If the ability is in a policy, pass its model too, as in `visibleFor('viewAny', Order::class)`. On a [resource's page](dashboards.md#resource-widgets), you may leave the model out.

## Loading the data

By default, stats and tables load right after the page appears. Charts wait until the user scrolls to them.

If the figures should be there from the start, use the `eager` method, as the overview in the last example does. The page then waits for the widget, so only use it for fast queries.

### Reserving space

While a widget loads, it takes up about the height that its kind usually has. If yours is much taller, the page may move when the data arrives. You may set the height in pixels using the `placeholderHeight` method:

```php title="app/Admin/Dashboards/ShopDashboard.php"
use App\Admin\Widgets\RevenuePerWeek;

public function widgets(): array
{
    return [RevenuePerWeek::make()->placeholderHeight(400)];
}
```

## Keeping the figures current

By default, a widget doesn't change while the page is open. The `live` method reloads it when someone changes a record of the model you name, and the `poll` method reloads it every so many seconds:

```php title="app/Admin/Dashboards/ShopDashboard.php"
use App\Admin\Widgets\OrdersToShip;
use App\Models\Order;

public function widgets(): array
{
    return [OrdersToShip::make()->live(Order::class)->poll(60)];
}
```

Live updates need a panel that [broadcasts its changes](../panels/realtime.md#widgets), and the user must be allowed to list the model's records. If you set both, the interval is only used while live updates are unavailable. A table widget follows the changes of its own resource without `live`.

### Caching a slow query

If a query is slow and its result may be a little old, use the `cache` method. It takes two durations, each in seconds or as a `DateInterval`:

```php title="app/Admin/Dashboards/ShopDashboard.php"
use App\Admin\Widgets\RevenuePerWeek;

public function widgets(): array
{
    return [RevenuePerWeek::make()->cache(600, 3600)];
}
```

For the first ten minutes, the user sees the saved figures. For the rest of the hour, they still see them at once, and Halogen calculates new ones in the background. After an hour, the widget waits for its query again.

Each user has their own copy, because the scope may differ between them. There is also a separate copy for each panel, page, tenant, language and time zone, and for each filter, search or range that the user chooses.

## Drawing a widget yourself

If none of the kinds fits, you may write the component yourself. Extend `CustomWidget`, return the data from `content`, and name the component in its `component` method. In this example, the component receives two counts:

```php title="app/Admin/Widgets/PackingLine.php"
use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Widgets\Context;
use Halogen\Widgets\CustomWidget;

final class PackingLine extends CustomWidget
{
    public function component(): string
    {
        return 'PackingLine';
    }

    public function heading(Context $context): string
    {
        return 'Packing line';
    }

    public function content(Context $context): array
    {
        $orders = $context->scope(Order::query());

        return [
            'pending' => $orders->clone()->where('status', OrderStatus::Pending)->count(),
            'processing' => $orders->clone()->where('status', OrderStatus::Processing)->count(),
        ];
    }

    public function isLoadedWhenVisible(): bool
    {
        return true;
    }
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

Name the component in the `components` method of the panel's [asset module](../panels/custom-pages.md#draw-a-custom-page) too. If no module names it, the panel shows an error while `APP_DEBUG` is on.

By default, the data loads right after the page. Here, `isLoadedWhenVisible` makes it wait until the user scrolls to the widget, as a chart does.

To set up the build of your components, read about [custom components](../customization/custom-components.md).

## Available methods

This table lists every option on this page. The options for a widget's width and place are on the [dashboards page](dashboards.md#available-methods).

| Option | Method | Does |
|---|---|---|
| Content | `content` | Returns the stats, chart, table or data that the widget shows. |
| Heading | `heading` | Sets the heading, for everyone or from the context. |
| Description | `description` | Adds a line below the heading. |
| Name | `name` | Replaces the name taken from the type. |
| Scope | `Context::scope()` | Keeps a query to the records the user may reach. |

| Filters | `Context::$filters` | Returns the filters of the dashboard. |
| Place | `Context::tableQuery()`, `record()`, `$page` | Describes the resource page around the widget. |
| Chart filter | `Context::$filter` | Returns the choice made above a chart. |

| Placement | `Widget::make()` | Places the widget on a page, with its options. |
| Audience | `visibleFor` | Shows the widget to users with an ability. |
| First load | `eager` | Sends the data with the page. |
| Reserved height | `placeholderHeight` | Holds a height in pixels while the data loads. |
| Live updates | `live` | Reloads when a model's records change. |
| Interval | `poll` | Reloads at an interval. |
| Cache | `cache` | Keeps the data, and refreshes it in the background. |
| Custom component | `CustomWidget`, `component` | Hands the data to your component. |
| Custom loading | `isLoadedWhenVisible` | Waits until the widget is on the screen. |
