# Dashboards & Widgets

Show figures, charts and tables on your panel's pages, and choose who sees them and when they refresh.

## Introduction

A widget is a block on a page that answers a question at a glance, such as how many orders are waiting to ship. This one counts the orders in two states and links each count to its list:

```rs title="src/admin/widgets/orders_to_ship.rs" preview="A widget headed To ship with two linked stat cards, Pending showing 7 and Processing showing 6."
use halogen::Icon;
use halogen::widgets::{Context, ListUrl, Stat, StatsOverviewWidget, Widget};

use crate::admin::resources::OrderResource;
use crate::models::{Order, OrderStatus, User};

/// The orders that wait to leave the warehouse, each figure a link to its tab of the
/// list.
#[derive(Widget)]
pub struct OrdersToShip;

impl Widget for OrdersToShip {
    type User = User;
    type Filters = ();
    type Content = StatsOverviewWidget;

    const HEADING: Option<&'static str> = Some("To ship");

    async fn content(
        context: &Context<'_, Self>,
    ) -> laravel::Result<StatsOverviewWidget> {
        let with_status = |status: OrderStatus| {
            context
                .scope::<Order>(Order::query())
                .filter(Order::status.eq(status))
        };
        Ok(StatsOverviewWidget::new([
            Stat::of(with_status(OrderStatus::Pending))
                .label("Pending")
                .count()
                .await?
                .icon(Icon::Clock)
                .url(ListUrl::<OrderResource>::new().tab("pending").url()?),
            Stat::of(with_status(OrderStatus::Processing))
                .label("Processing")
                .count()
                .await?
                .icon(Icon::Package)
                .url(ListUrl::<OrderResource>::new().tab("processing").url()?),
        ]))
    }
}
```

The widget is a type, and its `content` method returns what it shows. You then place it on a [dashboard](dashboards.md), on the [pages of a resource](dashboards.md#resource-widgets) or on a [custom page](../panels/custom-pages.md#adding-widgets).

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

For a table of five records, pass `--table --resource OrderResource`, and leave out `--model` and `--path`. It shows the latest if the resource's table sorts by `created_at`.

If your panel has a [home of its own](dashboards.md), the command adds the widget there, unless you pass `--without-dashboard`. Otherwise, it prints the line for you to add. If it can't find your model, pass the file, such as `--path src/models/order.rs`. To replace a file that exists, add `--force`.

### Reading the right records

The `content` method receives a context, which knows who is looking at the page. Pass each query through `context.scope`, as the first example does. A user then only counts the records that the [scope of the resource](../users/authorization.md#scoping) lets them reach. In a panel with tenants, they only count those of the current tenant.

:::warning
A query that you don't pass through `scope` only has the conditions that you wrote. The same is true for a model that has no resource in the panel.

The scope also doesn't ask whether the user may list the records at all. The command writes that check for you. In a query of your own, check the ability first, or use `visible_for`, as [explained below](#choosing-who-sees-a-widget).
:::

The context also gives you:

- `user()`, the user who opened the page.
- `filters()`, the [filters of the dashboard](dashboards.md#sharing-filters-between-widgets).
- `table_query()`, `record_key()` and `page()`, which tell you [where on a resource](dashboards.md#resource-widgets) the widget is.
- `chart_filter()`, the choice made [above a chart](charts.md#filtering-one-chart).

If several panels share a widget, `context.is_panel::<P>()` tells you whether it is on the panel `P`.

The types of the user and the filters must match the page. If they don't, your code doesn't compile. On a resource or a custom page, there are no filters, so use `()`.

## Setting the heading

You may show a heading above the widget. Implement `heading` to build it from the context, or set `HEADING` for a fixed one. The `description` method, or `DESCRIPTION` for a fixed text, adds a line below it:

```rs title="src/admin/widgets/orders_to_ship.rs" preview="A widget headed To ship, Olivia Brooks, with a line of text above two stat cards."
const DESCRIPTION: Option<&'static str> =
    Some("Orders that haven't left the warehouse.");

fn heading(context: &Context<'_, Self>) -> Option<String> {
    Some(format!("To ship, {}", context.user().name))
}
```

The page waits for the heading, so don't run a slow query in it. Keep your queries in `content`.

### Naming a widget

Each widget has a name, which comes from its type. For example, `OrdersToShip` becomes `orders-to-ship`. When the user filters a chart or sorts a table, the name appears in the address of the page. It also names the Inertia prop that holds the data, such as `widget:orders-to-ship`.

If you rename the type, links that your team has saved lose that choice. You may keep the old name using the `widget` attribute:

```rs title="src/admin/widgets/shipping_queue.rs"
use halogen::widgets::Widget;

#[derive(Widget)]
#[widget(name = "orders-to-ship")]
pub struct ShippingQueue;
```

Use lowercase words and digits, joined by single hyphens. Give each widget on a page a name of its own. If a dashboard has two of the same name, the panel refuses to start. On a resource, Halogen doesn't compare the names above the content with the ones below it.

## Choosing who sees a widget

Some figures aren't for everyone. The `visible_for` method takes an ability of a [policy](../users/authorization.md). First, write the ability:

```rs title="src/policies/report.rs"
use laravel::auth::policy;

use crate::models::User;

/// What the dashboards show to whom.
pub struct ReportPolicy;

#[policy]
impl ReportPolicy {
    pub fn view_revenue(user: &User) -> bool {
        user.is_admin()
    }
}
```

Then, pass it where you place the widget. In this example, only admins see the revenue, and the whole team sees the order statuses:

```rs title="src/admin/dashboard.rs"
use halogen::widgets::Widgets;
use halogen::{Dashboard, PanelPage};

use crate::admin::widgets::{OrdersByStatus, RevenuePerWeek, ShopOverview};
use crate::models::User;
use crate::policies::ReportPolicy;

pub struct ShopDashboard;

impl PanelPage for ShopDashboard {
    type User = User;
    const SLUG: &'static str = "";
}

impl Dashboard for ShopDashboard {
    type Filters = ();

    fn widgets(widgets: Widgets<User>) -> Widgets<User> {
        widgets
            .add_with::<ShopOverview>(|widget| {
                widget.eager().visible_for(ReportPolicy::view_revenue)
            })
            .add_with::<RevenuePerWeek>(|widget| {
                widget.visible_for(ReportPolicy::view_revenue)
            })
            .add::<OrdersByStatus>()
    }
}
```

Users without the ability don't see the widget, and its query never runs for them. Halogen asks again each time the widget reloads.

To place a widget with the defaults, use `add`. To set options, use `add_with` with a closure.

## Loading the data

By default, stats and tables load right after the page appears. Charts wait until the user scrolls to them.

If the figures should be there from the start, use the `eager` method, as the overview in the last example does. The page then waits for the widget, so only use it for fast queries.

### Reserving space

While a widget loads, it takes up about the height that its kind usually has. If yours is much taller, the page may move when the data arrives. You may set the height in pixels using the `placeholder_height` method:

```rs title="src/admin/dashboard.rs"
use halogen::widgets::Widgets;

use crate::admin::widgets::RevenuePerWeek;
use crate::models::User;

fn widgets(widgets: Widgets<User>) -> Widgets<User> {
    widgets.add_with::<RevenuePerWeek>(|widget| widget.placeholder_height(400))
}
```

## Keeping the figures current

By default, a widget doesn't change while the page is open. The `live` method reloads it when someone changes a record of the model you name, and the `poll` method reloads it at an interval:

```rs title="src/admin/dashboard.rs"
use std::time::Duration;

use halogen::widgets::Widgets;

use crate::models::{Order, User};

fn widgets(widgets: Widgets<User>) -> Widgets<User> {
    widgets.add_with::<OrdersToShip>(|widget| {
        widget.live::<Order>().poll(Duration::from_secs(60))
    })
}
```

Live updates need a panel that [broadcasts its changes](../panels/realtime.md#widgets), and the user must be allowed to list the model's records. If you set both, the interval is only used while live updates are unavailable. A table widget follows the changes of its own resource without `live`.

### Caching a slow query

If a query is slow and its result may be a little old, use the `cache` method. It takes two durations, such as `10.minutes()` or a `std::time::Duration`:

```rs title="src/admin/dashboard.rs"
use halogen::widgets::Widgets;
use laravel::time::ToSpan;

use crate::admin::widgets::RevenuePerWeek;
use crate::models::User;

fn widgets(widgets: Widgets<User>) -> Widgets<User> {
    widgets.add_with::<RevenuePerWeek>(|widget| widget.cache(10.minutes(), 1.hour()))
}
```

For the first ten minutes, the user sees the saved figures. For the rest of the hour, they still see them at once, and Halogen calculates new ones in the background. After an hour, the widget waits for its query again.

Each user has their own copy, because the scope may differ between them. There is also a separate copy for each panel, page, tenant, language and time zone, and for each filter, search or range that the user chooses.

## Drawing a widget yourself

If none of the kinds fits, you may write the component yourself. Implement `CustomWidget` for the data, and name the component in `COMPONENT`. In this example, the component receives two counts:

```rs title="src/admin/widgets/packing_line.rs"
use halogen::widgets::{Context, CustomWidget, Widget};
use serde::Serialize;

use crate::models::{Order, OrderStatus, User};

/// What the `PackingLine` component receives.
#[derive(Serialize)]
pub struct PackingLineData {
    pending: u64,
    processing: u64,
}

impl CustomWidget for PackingLineData {
    const COMPONENT: &'static str = "PackingLine";
    const WHEN_VISIBLE: bool = true;
}

#[derive(Widget)]
pub struct PackingLine;

impl Widget for PackingLine {
    type User = User;
    type Filters = ();
    type Content = PackingLineData;

    const HEADING: Option<&'static str> = Some("Packing line");

    async fn content(
        context: &Context<'_, Self>,
    ) -> laravel::Result<PackingLineData> {
        let with_status = |status: OrderStatus| {
            context
                .scope::<Order>(Order::query())
                .filter(Order::status.eq(status))
        };
        Ok(PackingLineData {
            pending: with_status(OrderStatus::Pending).count().await?,
            processing: with_status(OrderStatus::Processing).count().await?,
        })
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

By default, the data loads right after the page. Here, `WHEN_VISIBLE` makes it wait until the user scrolls to the widget, as a chart does.

To set up the build of your components, read about [custom components](../customization/custom-components.md).

## Available methods

This table lists every option on this page. The options for a widget's width and place are on the [dashboards page](dashboards.md#available-methods).

| Option | Method | Does |
|---|---|---|
| Content | `content` | Returns the stats, chart, table or data that the widget shows. |
| Heading | `HEADING`, `heading` | Sets the heading, for everyone or from the context. |
| Description | `DESCRIPTION`, `description` | Adds a line below the heading. |
| Name | `#[widget(name = "…")]` | Replaces the name taken from the type. |
| Scope | `Context::scope` | Keeps a query to the records the user may reach. |
| User | `Context::user` | Returns the user who opened the page. |
| Filters | `Context::filters` | Returns the filters of the dashboard. |
| Place | `Context::table_query`, `record_key`, `page` | Describes the resource page around the widget. |
| Chart filter | `Context::chart_filter` | Returns the choice made above a chart. |
| Panel | `Context::is_panel` | Tells whether the widget is on a given panel. |
| Placement | `Widgets::add`, `add_with` | Places the widget on a page, with its options. |
| Audience | `visible_for` | Shows the widget to users with an ability. |
| First load | `eager` | Sends the data with the page. |
| Reserved height | `placeholder_height` | Holds a height in pixels while the data loads. |
| Live updates | `live` | Reloads when a model's records change. |
| Interval | `poll` | Reloads at an interval. |
| Cache | `cache` | Keeps the data, and refreshes it in the background. |
| Custom component | `CustomWidget`, `COMPONENT` | Hands the data to your component. |
| Custom loading | `WHEN_VISIBLE` | Waits until the widget is on the screen. |
