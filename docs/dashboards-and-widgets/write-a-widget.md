---
title: Write a widget
description: Define widget content, scope its queries, and configure visibility, placement, loading, caching and refreshes.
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

Write a widget that computes data for the panel user and loads wherever your team needs it.

Before you start: [Dashboards and widgets](index.md) explains the relationship between pages, widgets and their data.

## Generate a widget

Generate a stats overview in `src/admin/widgets/`:

```sh
laravel make:halogen-widget OrdersToShip
```

The command exports the widget from `widgets/mod.rs` and registers it on the home dashboard produced by `halogen:install`. Choose a kind and data source with these flags:

| Flag | Result |
|---|---|
| `--stats` | Stats overview; the default kind. With `--model Order`, starts with `Stat::count::<Order>()`. |
| `--chart` | Line chart. With a model, counts records for each of the last 30 days using `created_at`, or the first timestamp column. |
| `--table --resource OrderResource` | Table widget using that resource. |
| `--model Order` | Model for a stats overview or chart. |
| `--path src/models/order.rs` | Model file when `src/lib.rs` does not lead to it; requires `--model`. |
| `--without-dashboard` | Exports the widget without registering it on the home dashboard. |
| `--force` | Overwrites an existing widget file. |

Choose one kind. A table requires `--resource` and accepts neither `--model` nor `--path`. [Console commands](../reference/commands.md) covers the generators.

## Compute what it shows

Implement `Widget` with the panel's user model, the filters it reads and its content type. This overview links pending and processing order counts to their list tabs:

```rust,standalone_crate {title="src/admin/widgets/orders_to_ship.rs"}
# use app::*;
use halogen::Icon;
use halogen::widgets::{Context, ListUrl, Stat, StatsOverviewWidget, Widget};

use crate::admin::resources::OrderResource;
use crate::models::{Order, OrderStatus, User};

/// The orders that wait to leave the warehouse, each figure a link to its tab of the list.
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

`Content` can be a [`StatsOverviewWidget`](stats.md), [`ChartWidget`](charts.md), [`TableWidget`](table-widgets.md), or a [custom widget](#draw-it-with-your-own-component). `Filters` must match the [dashboard's filters](dashboards.md#filter-the-widgets); use `()` for a resource page or a dashboard without filters. `HEADING` and `DESCRIPTION` supply the widget's title and supporting text.

The content function receives a `Context`:

| Method | Returns |
|---|---|
| `user()` | The panel user. |
| `filters()` | Validated dashboard filters, with defaults applied. |
| `scope::<M>(query)` | The query after the model's resource applies its user and tenant scope. A model without a registered resource keeps the supplied query. |
| `table_query()` | The surrounding resource list's search, filters and sort, or `None`. |
| `record_key()` | The route key on an edit or View page, or `None`. |
| `page()` | `Some(WidgetPage::Index)`, `Edit` or `View` on a resource page; `None` on a dashboard. |
| `is_panel::<P>()` | Whether this request belongs to panel `P`. |
| `chart_filter::<F>()` | The selected [chart filter](charts.md#a-charts-filter), or its default. |

Pass scoped queries to aggregates explicitly. `context.scope` applies the registered resource's query scope; it does not replace widget authorization. Outside a widget, `OrderResource::scoped_query(&user)` exposes the resource's scope. A widget shared by [several panels](../panels/multiple-panels.md) can branch on `is_panel`.

Override `heading` for a title that depends on the user or filters. It runs with the page, before content loads:

```rust,standalone_crate {title="src/admin/widgets/orders_to_ship.rs"}
# use app::*;
# use halogen::widgets::{Context, StatsOverviewWidget, Widget};
# use crate::models::User;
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

The type's kebab-case name identifies its data and URL state: `OrdersToShip` becomes `orders-to-ship`. Charts and tables keep their individual state under that name.

## Choose who sees it

Define a policy ability for figures that only admins may read:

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

Apply it with `visible_for` when registering the widgets:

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

Halogen checks the ability before running content, including on partial reloads. A denied user receives neither the widget's schema nor its data. Table widgets additionally require their resource's `view_any` ability.

## Place and load a widget [#place-and-load-a-widget]

Configure registration options through `add_with`:

| Option | Effect |
|---|---|
| `visible_for(ReportPolicy::view_revenue)` | Requires the policy ability before exposing the widget. |
| `eager()` | Includes content in the initial page response. |
| `poll(Duration::from_secs(30))` | Reloads on an interval, pausing during saves. |
| `live::<Order>()` | Follows writes to the model's resource when broadcasting is connected. |
| `cache(10.minutes(), 1.hour())` | Serves fresh data for the first duration and stale data during background recomputation until the second. |
| `column_span(2)`, `column_span_full()` | Sets the widget's grid span. |
| `visible_from(ContainerSize::Lg)` | Hides the widget below a grid width of 32 rem. |
| `placeholder_height(320)` | Reserves 320 pixels while data loads. |
| `on(WidgetPage::Index)` | Restricts a resource widget to that page. Repeat for other pages. |

Most widgets load after the page in independent requests. Charts wait until they scroll into view, then load their data and drawing code. An `eager` widget runs with the initial request, so the page waits for it. A failed content request shows an error and retry button within that widget.

`visible_from` controls display by container width. It does not authorize data: deferred stats and tables can still load while hidden. A hidden chart waits for visibility unless eager.

## Keep it current

Combine live updates with a polling fallback:

```rust,standalone_crate {title="src/admin/dashboard.rs"}
# use app::*;
# use halogen::widgets::{Context, StatsOverviewWidget, Widget, Widgets};
# use crate::models::User;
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

In a panel that [broadcasts](../realtime-and-collaboration/set-up.md), `live::<Order>()` listens for writes to the orders resource by other browsers. Subscriptions require that resource's `view_any` ability. A reload requests only this widget's prop and preserves page filters and input.

Connected live widgets use broadcasts instead of polling. Without a connected Reverb server, the configured `poll` interval applies. Polling also suits data that does not come from a resource. Table widgets follow their own resource automatically. [Keep lists, records and widgets live](../realtime-and-collaboration/live-data.md) explains the broadcast behavior.

## Cache expensive figures

Use `cache(fresh, stale)` to cache computed content:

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

This serves cached data for 10 minutes. During the remainder of the hour, it serves stale data while recomputing in the background. The key includes the widget type, user, tenant scope, validated filters, surrounding table query or record, and the widget's URL state. Users do not share cached figures.

## Show it on a resource's page

Register widgets in a resource's `header_widgets` or `footer_widgets`. Use `on` to select the list, edit or View page:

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

Without `on`, the widget appears on all three page kinds. Excluded pages receive neither its data nor its component code. A widget can appear in the header and footer on different page kinds; overlapping placement fails the boot check.

Use `table_query()` to read the surrounding list state and `record_key()` to identify the surrounding record. [Add widgets to a resource's pages](../resources/widgets.md) covers these contexts. A [schema page](../panels/schema-pages.md) also supports header and footer widgets.

## Draw it with your own component

Set `Content` to a struct implementing `CustomWidget` to render through your [asset module](../extending/asset-modules.md). The registered component receives the struct as `data`. [Write a custom field, column or entry](../extending/custom-components.md) describes the Rust props and component registration.

## Troubleshooting

### The panel panics: "is added twice"

```text
the widget `orders-to-ship` is added twice
```

Remove the repeated registration from the page's widget list.

### A widget never shows for some users

Check `visible_for` and, for a table widget, the resource's `view_any`. Assert the result with `assert_widget_visible` or `assert_widget_hidden` in [Test pages, dashboards and widgets](../testing/pages-and-widgets.md).

### A chart's queries run late

Charts load when they scroll into view. Set `eager()` to include the data in the initial response.

## See also

- Reference: [Stats widgets](stats.md)
- Reference: [Chart widgets](charts.md)
- Reference: [Table widgets](table-widgets.md)
- Testing: [Test pages, dashboards and widgets](../testing/pages-and-widgets.md)
