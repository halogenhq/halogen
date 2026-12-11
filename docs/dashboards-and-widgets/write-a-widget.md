---
title: Write a widget
description: Define a widget's content and name, scope its queries, and configure its visibility, placement, loading, caching and refreshes.
type: how-to
related:
  - dashboards-and-widgets/stats
  - dashboards-and-widgets/charts
  - dashboards-and-widgets/table-widgets
  - resources/widgets
  - testing/pages-and-widgets
prerequisites:
  - dashboards-and-widgets
filament: Widget
---

Write a widget that computes its figures for the panel's user and loads wherever your team needs it.

Before you start: [Dashboards and widgets](index.md) explains how pages, widgets and their data relate.

## Generate a widget

Generate a stats overview in `src/admin/widgets/`:

```sh
laravel make:halogen-widget OrdersToShip
```

The command exports the widget from `widgets/mod.rs` and registers it on the home dashboard that `halogen:install` wrote. These flags choose its kind and its data:

| Flag | Result |
|---|---|
| `--stats` | A stats overview, the default kind. With `--model Order`, it starts with `Stat::count::<Order>()`. |
| `--chart` | A line chart. With a model, it counts the records of each of the last 30 days by `created_at`, or by the first timestamp column. |
| `--table --resource OrderResource` | A table widget over that resource. |
| `--model Order` | The model of a stats overview or a chart. |
| `--path src/models/order.rs` | The model's file, when `src/lib.rs` doesn't lead to it; needs `--model`. |
| `--without-dashboard` | Exports the widget without registering it on the home dashboard. |
| `--force` | Overwrites an existing widget file. |

Choose one kind. A table needs `--resource` and takes neither `--model` nor `--path`. [Console commands](../reference/commands.md) covers the generators.

## Compute what it shows

A widget is a type that derives `Widget`, which gives it its name, and implements `Widget` with the panel's user model, the filters it reads and its content. This overview links the counts of pending and processing orders to their tabs of the list:

```rust,standalone_crate {title="src/admin/widgets/orders_to_ship.rs"}
# use app::*;
use halogen::Icon;
use halogen::widgets::{Context, ListUrl, Stat, StatsOverviewWidget, Widget};

use crate::admin::resources::OrderResource;
use crate::models::{Order, OrderStatus, User};

/// The orders that wait to leave the warehouse, each figure a link to its tab of the list.
#[derive(Widget)]
pub struct OrdersToShip;

impl Widget for OrdersToShip {
    type User = User;
    type Filters = ();
    type Content = StatsOverviewWidget;

    const HEADING: Option<&'static str> = Some("To ship");

    async fn content(context: &Context<'_, Self>) -> laravel::Result<StatsOverviewWidget> {
        let with_status = |status: OrderStatus| {
            context
                .scope::<Order>(Order::query())
                .filter(Order::status.eq(status))
        };
        Ok(StatsOverviewWidget::new([
            Stat::count::<Order>()
                .query(with_status(OrderStatus::Pending))
                .label("Pending")
                .await?
                .icon(Icon::Clock)
                .url(ListUrl::<OrderResource>::new().tab("pending").url()?),
            Stat::count::<Order>()
                .query(with_status(OrderStatus::Processing))
                .label("Processing")
                .await?
                .icon(Icon::Package)
                .url(ListUrl::<OrderResource>::new().tab("processing").url()?),
        ]))
    }
}
# fn main() {}
```

`Content` is a [`StatsOverviewWidget`](stats.md), a [`ChartWidget`](charts.md), a [`TableWidget`](table-widgets.md) or a [custom widget](#draw-it-with-your-own-component). `Filters` matches the [dashboard's filters](dashboards.md#filter-the-widgets); use `()` on a resource's page or on a dashboard without filters. `HEADING` and `DESCRIPTION` give the widget's title and its supporting text.

The content function receives a `Context`:

| Method | Returns |
|---|---|
| `user()` | The panel's user. |
| `filters()` | The dashboard's validated filters, with their defaults. |
| `scope::<M>(query)` | The query after the model's resource applies its user and tenant scope. A model without a registered resource keeps the query as given. |
| `table_query()` | The surrounding resource list's search, filters and sort, or `None`. |
| `record_key()` | The route key on an edit or View page, or `None`. |
| `page()` | `Some(WidgetPage::Index)`, `Edit` or `View` on a resource's page; `None` on a dashboard. |
| `is_panel::<P>()` | Whether the request belongs to the panel `P`. |
| `chart_filter::<F>()` | The selected [chart filter](charts.md#a-charts-filter), or its default. |

Pass scoped queries to the aggregates yourself. `context.scope` applies the registered resource's query scope; it doesn't replace the widget's authorization. Outside a widget, `OrderResource::scoped_query(&user)` gives the resource's scope. A widget that [several panels](../panels/multiple-panels.md) share can branch on `is_panel`.

Override `heading` for a title that depends on the user or the filters. It runs with the page, before the content loads:

```rust,standalone_crate {title="src/admin/widgets/orders_to_ship.rs"}
# use app::*;
# use halogen::widgets::{Context, StatsOverviewWidget, Widget};
# use crate::models::User;
# #[derive(Widget)]
# pub struct OrdersToShip;
# impl Widget for OrdersToShip {
#     type User = User;
#     type Filters = ();
#     type Content = StatsOverviewWidget;
#     async fn content(_: &Context<'_, Self>) -> laravel::Result<StatsOverviewWidget> {
#         Ok(StatsOverviewWidget::new([]))
#     }
fn heading(context: &Context<'_, Self>) -> Option<String> {
    Some(format!("To ship, {}", context.user().name))
}
# }
# fn main() {}
```

## Name it

The widget's name keys its data in the page's props and its state in the URL, such as a chart's choice or a table's page: `OrdersToShip` is `orders-to-ship`, so its table's second page is `orders-to-ship[page]=2`. `#[derive(Widget)]` derives the name from the type's name by [Halogen's naming rule](../reference/routes.md#how-names-become-urls), which splits it into words before each capital and joins them with dashes, a run of capitals counting as one word.

Declare the name with `#[widget(name = "..")]` to keep a URL that people have bookmarked after you rename the type, or when the type's name has letters outside ASCII:

```rust,standalone_crate {title="src/admin/widgets/orders_to_ship.rs"}
# use app::*;
# use halogen::widgets::{Context, StatsOverviewWidget};
# use crate::models::User;
use halogen::widgets::Widget;

#[derive(Widget)]
#[widget(name = "orders-to-ship")]
pub struct ShippingQueue;
# impl Widget for ShippingQueue {
#     type User = User;
#     type Filters = ();
#     type Content = StatsOverviewWidget;
#     async fn content(_: &Context<'_, Self>) -> laravel::Result<StatsOverviewWidget> {
#         Ok(StatsOverviewWidget::new([]))
#     }
# }
# fn main() {}
```

A name is in kebab case: lowercase ASCII letters and digits in words joined by single dashes. A name that isn't fails to compile.

## Choose who sees it

Define a policy ability for the figures that only admins may read:

```rust,standalone_crate {title="src/policies/report.rs"}
# use app::*;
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
# fn main() {}
```

Apply it with `visible_for` where the widgets are registered:

```rust,standalone_crate {title="src/admin/dashboard.rs"}
# use app::*;
# mod policies {
#     use app::models::User;
#     use laravel::auth::policy;
#     pub struct ReportPolicy;
#     #[policy]
#     impl ReportPolicy {
#         pub fn view_revenue(user: &User) -> bool {
#             user.is_admin()
#         }
#     }
# }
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
# fn main() {}
```

Halogen checks the ability before it runs the content, on partial reloads too. A user it denies receives neither the widget's schema nor its data. A table widget also needs its resource's `view_any` ability.

## Place and load a widget [#place-and-load-a-widget]

`add_with` takes the registration's options:

| Option | Effect |
|---|---|
| `visible_for(ReportPolicy::view_revenue)` | Needs the policy ability before it shows the widget. |
| `eager()` | Puts the content in the page's first response. |
| `poll(Duration::from_secs(30))` | Reloads on an interval, pausing during saves. |
| `live::<Order>()` | Follows the writes to the model's resource when broadcasting is connected. |
| `cache(10.minutes(), 1.hour())` | Serves fresh data for the first duration, and stale data while it computes again in the background until the second. |
| `column_span(2)`, `column_span_full()` | Sets the widget's span in the grid. |
| `visible_from(ContainerSize::Lg)` | Hides the widget below a grid 32 rem wide. |
| `placeholder_height(320)` | Keeps 320 pixels while the data loads. |
| `on(WidgetPage::Index)` | Keeps a resource's widget to that page. Repeat it for other pages. |

Most widgets load after the page, each in its own request. Charts wait until they scroll into view, then load their data and their drawing code. An `eager` widget runs with the first request, so the page waits for it. A content request that fails shows an error and a retry button inside its widget.

`visible_from` controls the display by the container's width. It doesn't authorize the data: deferred stats and tables still load while hidden. A hidden chart waits until it shows, unless it is eager.

## Keep it current

Combine live updates with polling as a fallback:

```rust,standalone_crate {title="src/admin/dashboard.rs"}
# use app::*;
# use halogen::widgets::{Context, StatsOverviewWidget, Widget, Widgets};
# use crate::models::User;
# #[derive(Widget)]
# pub struct OrdersToShip;
# impl Widget for OrdersToShip {
#     type User = User;
#     type Filters = ();
#     type Content = StatsOverviewWidget;
#     async fn content(_: &Context<'_, Self>) -> laravel::Result<StatsOverviewWidget> {
#         Ok(StatsOverviewWidget::new([]))
#     }
# }
use std::time::Duration;

use crate::models::Order;

# fn widgets(widgets: Widgets<User>) -> Widgets<User> {
widgets.add_with::<OrdersToShip>(|widget| {
    widget.live::<Order>().poll(Duration::from_secs(60))
})
# }
# fn main() {}
```

In a panel that [broadcasts](../realtime-and-collaboration/set-up.md), `live::<Order>()` listens for other browsers' writes to the orders resource. The subscription needs that resource's `view_any` ability. A reload asks for this widget's prop alone and keeps the page's filters and input.

A connected live widget takes broadcasts in place of polling. Without a connected Reverb server, the `poll` interval applies. Polling also suits data that doesn't come from a resource. Table widgets follow their own resource by themselves. [Keep lists, records and widgets live](../realtime-and-collaboration/live-data.md) explains the broadcasts.

## Cache expensive figures

`cache(fresh, stale)` caches the computed content:

```rust,standalone_crate {title="src/admin/dashboard.rs"}
# use app::*;
# use halogen::widgets::Widgets;
# use crate::admin::widgets::RevenuePerWeek;
# use crate::models::User;
use laravel::time::ToSpan;

# fn widgets(widgets: Widgets<User>) -> Widgets<User> {
widgets.add_with::<RevenuePerWeek>(|widget| widget.cache(10.minutes(), 1.hour()))
# }
# fn main() {}
```

This serves the cached data for 10 minutes. For the rest of the hour, it serves the stale data while it computes them again in the background. The key holds the widget's type, the user, the tenant's scope, the validated filters, the surrounding table's query or record, and the widget's URL state. Users don't share cached figures.

## Show it on a resource's page

Register widgets in a resource's `header_widgets` or `footer_widgets`. `on` selects the list, edit or View page:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
# use halogen::form::{Form, TextInput};
# use halogen::table::{Table, TextColumn};
use halogen::widgets::{WidgetPage, Widgets};

use crate::admin::widgets::OrdersByStatus;
use crate::models::{Order, OrderPolicy, User};

#[halogen::resource(model = Order, policy = OrderPolicy)]
impl OrderResource {
#     fn form(form: Form<Order>) -> Form<Order> {
#         form.components((TextInput::new(Order::number),))
#     }
#     fn table(table: Table<Order>) -> Table<Order> {
#         table.columns((TextColumn::new(Order::number),))
#     }
    fn header_widgets(widgets: Widgets<User>) -> Widgets<User> {
        widgets.add_with::<OrdersByStatus>(|widget| widget.on(WidgetPage::Index))
    }
}
# fn main() {}
```

Without `on`, the widget shows on all three kinds of page. The pages it leaves out receive neither its data nor its component's code. A widget can sit in the header and the footer on different kinds of page; a placement that overlaps fails the boot.

`table_query()` reads the surrounding list's state, and `record_key()` names the surrounding record. [Add widgets to a resource's pages](../resources/widgets.md) covers these contexts. A [schema page](../panels/schema-pages.md) has header and footer widgets too.

## Draw it with your own component

Set `Content` to a struct that implements `CustomWidget` to draw it through your [asset module](../extending/asset-modules.md). The registered component receives the struct as `data`. [Write a custom field, column or entry](../extending/custom-components.md) describes the Rust props and the component's registration.

## Troubleshooting

### The panel panics: "is added twice"

```text
the widget `orders-to-ship` is added twice
```

Remove the repeated registration from the page's widget list.

### The panel panics: "share the name"

```text
the widgets `crate::admin::widgets::OrdersToShip` and `crate::reports::OrdersToShip` share the name `orders-to-ship`: declare another for one of them with `#[widget(name = "..")]`
```

Two widgets on one page derive the same name, which keys both their data. Declare another name for one of them.

### The compiler says a type "has no widget name"

The type implements `Widget` without deriving its name. Add `#[derive(Widget)]` to it.

### A widget never shows for some users

Check `visible_for` and, for a table widget, its resource's `view_any`. Assert the outcome with `assert_widget_visible` or `assert_widget_hidden`, as [Test pages, dashboards and widgets](../testing/pages-and-widgets.md) shows.

### A chart's queries run late

Charts load when they scroll into view. Set `eager()` to put their data in the first response.

## See also

- Reference: [Stats widgets](stats.md)
- Reference: [Chart widgets](charts.md)
- Reference: [Table widgets](table-widgets.md)
- Reference: [Routes and query strings](../reference/routes.md)
- Testing: [Test pages, dashboards and widgets](../testing/pages-and-widgets.md)
