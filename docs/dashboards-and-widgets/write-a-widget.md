---
title: Write a widget
description: Generate a widget, compute it from the user's own records, and choose who sees it, when it loads, how it reloads and where it shows.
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

Write a widget that counts what its user may see, and decide who sees it, when its data arrives and how it stays current.

Before you start: [Dashboards and widgets](index.md) explains where widgets show and how each one loads on its own.

## Generate a widget

`make:halogen-widget` writes a widget into `src/admin/widgets/`, exports it from that folder's `mod.rs`, and adds it to the home dashboard that `halogen:install` wrote:

```sh
laravel make:halogen-widget OrdersToShip
```

The widget is a stats overview unless a flag picks another kind:

| Flag | Writes |
|---|---|
| `--stats` | A stats overview, the default. With `--model Order`, it counts the model's records with `Stat::count::<Order>()`. |
| `--chart` | A line chart. With `--model Order`, the records created on each of the last 30 days, by the model's `created_at` or else its first timestamp. |
| `--table --resource OrderResource` | A table of that resource's records. |
| `--model Order` | Starts a stats overview or a chart from the model. |
| `--path src/models/order.rs` | The model's file, when the modules of `src/lib.rs` don't lead to it. |
| `--without-dashboard` | Leaves the widget off the dashboard, for a resource's page or another dashboard. |
| `--force` | Overwrites a widget file that exists. |

[Console commands](../reference/commands.md) lists every generator.

## Compute what it shows

A widget is a type that implements `Widget`. Shop's staff start the day with the orders waiting to leave the warehouse:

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

The trait has three types and two constants:

- `type User` is the panel's user model.
- `type Filters` is the [dashboard's filters](dashboards.md#filter-the-widgets) that the widget reads, or `()` for none.
- `type Content` is what it shows: a [`StatsOverviewWidget`](stats.md), a [`ChartWidget`](charts.md), a [`TableWidget`](table-widgets.md), or a [custom widget](#draw-it-with-your-own-component).
- `HEADING` and `DESCRIPTION` put a title and a line under it above the widget.

`content` builds the content from a `Context`:

| Method | Gives |
|---|---|
| `user()` | The user who sees the widget. |
| `filters()` | The dashboard's filters, validated, with their defaults filled in. |
| `scope::<M>(query)` | `query` narrowed to the records that the user may list on `M`'s resource, through that resource's tenant and its `query` function. A model with no resource in the panel keeps its query. |
| `table_query()` | On a resource's list, the list's query: its search, filters and sort. |
| `record_key()` | On a record's edit or View page, the record's route key. |
| `page()` | The resource's page it shows on, `WidgetPage::Index`, `Edit` or `View`, or none on a dashboard. |
| `is_panel::<P>()` | Whether it shows in the panel `P`, for a widget that [several panels](../panels/multiple-panels.md) list. |
| `chart_filter::<F>()` | The option of a [chart's filter](charts.md#a-charts-filter) that the viewer picked. |

Always count through `context.scope`, so a widget counts what its user may see. Code outside a widget reads the same scope through `OrderResource::scoped_query(&user)`.

A heading can follow the user or the filters. `fn heading(context)` returns it in place of `HEADING`, and runs with the page, before the content does:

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

A widget goes by its type's name in kebab case, `orders-to-ship` for `OrdersToShip`. The page's query string keeps the widget's own state under that name, such as a chart's filter or a table's page.

## Choose who sees it

`can_view` shows a widget only to the users whom a policy method allows. To keep the revenue for Shop's admins, write the policy method:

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

Then name it in the widgets' options:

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
                widget.eager().can_view(ReportPolicy::view_revenue)
            })
            .add_with::<RevenuePerWeek>(|widget| {
                widget.can_view(ReportPolicy::view_revenue)
            })
            .add::<OrdersByStatus>()
    }
}
# fn main() {}
```

The panel runs the policy method before any of the widget's queries. A member of the staff neither sees the revenue nor receives its data, and its `content` never runs for them. Every reload of the widget's data checks again. A table widget shows only to a user whom its resource lets list the records, with no `can_view` of yours.

## Place and load a widget [#place-and-load-a-widget]

`add_with` takes a closure over the widget's options. Each returns the options, so they chain:

| Option | Does |
|---|---|
| `can_view(ReportPolicy::view_revenue)` | Shows the widget to the users whom the policy method allows, and sends nobody else its data. |
| `eager()` | Sends its data with the page rather than right after it. |
| `poll(Duration::from_secs(30))` | Reloads its data at that interval while the page is open, pausing while a save is in flight. |
| `live::<Order>()` | Reloads its data as the records of `Order`'s resource change, in a panel that broadcasts. |
| `cache(10.minutes(), 1.hour())` | Caches its data: fresh for the first span, then shown while it computes again, until the second. |
| `column_span(2)`, `column_span_full()` | How many of the grid's columns it covers. |
| `visible_from(ContainerSize::Lg)` | Shows it only once the grid is that wide, 32 rem for `Lg`. |
| `placeholder_height(320)` | Holds its place at that many pixels while its data loads, so the page doesn't shift. |
| `on(WidgetPage::Index)` | On a resource's page, shows it on that page alone. |

The page renders first, and each widget's data follows as a page prop of its own, which the browser asks for right after the page. A chart asks once it scrolls into view, and its drawing code loads with its data, so a chart below the fold costs neither a query nor a download until the user reaches it. A slow widget holds no other up, and a widget whose content fails shows its error in its own place.

`eager()` suits the figures a user reads first, as Shop's overview is: they arrive with the page, with no placeholder in between, at the cost of the page waiting for their queries.

## Keep it current

A widget reloads on a timer with `poll`, and as records change with `live`:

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

`live::<Order>()` reloads the widget whenever another browser writes an order through the panel, in a panel that [broadcasts](../realtime-and-collaboration/set-up.md). The reload asks for that widget's prop alone, runs its `content` for its user again, and keeps the dashboard's filters. It listens on the channel of the resource whose model is `Order`, for a user whom that resource's `view_any` allows. A [table widget](table-widgets.md) is live with no option. Where no Reverb server reaches the panel, a live widget polls at its `poll` interval instead, and `poll` stays the way to follow data that comes from no resource. [Keep lists, records and widgets live](../realtime-and-collaboration/live-data.md) covers the rest.

## Cache expensive figures

`cache(fresh, stale)` keeps a widget's data in the application's cache:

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

For the first 10 minutes the cached data shows as it is. Until the hour is up, it still shows while it computes again in the background. The cache key holds the widget, the validated filters, the table query or the record, the user, whose scope the data follows, and the tenant in a panel with tenants. Two users never share a cached figure.

## Show it on a resource's page

A resource lists widgets above its pages in `header_widgets` and below them in `footer_widgets`. Each shows on the list and on every record's edit and View pages, unless `on` places it:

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

The other pages neither show the widget, nor compute its data, nor load its code. On the list, the widget reads the table's query through `context.table_query()`, and on a record's page, the record's key through `context.record_key()`. A widget in both the header and the footer of one page fails the boot. [Add widgets to a resource's pages](../resources/widgets.md) covers the rest, and a [schema page](../panels/schema-pages.md) holds widgets above and below its content in the same way.

## Draw it with your own component

A widget whose content is a struct that implements `CustomWidget` renders with a component of your [asset module](../extending/asset-modules.md), which receives the struct as its data. [Write a custom field, column or entry](../extending/custom-components.md) shows the Rust and the TSX sides.

## Troubleshooting

### The panel panics: "is added twice"

```text
the widget `orders-to-ship` is added twice
```

A page lists each widget once. Remove the second `add`.

### A widget never shows for some users

Its `can_view` refuses them, or, for a table widget, its resource's `view_any` does. Check the policy method with the user in a test: [Test pages, dashboards and widgets](../testing/pages-and-widgets.md) shows `assert_widget_visible` and `assert_widget_hidden`.

### A chart's queries run late

A chart loads once it scrolls into view. Make it `eager()` to load it with the page.

## See also

- Reference: [Stats widgets](stats.md)
- Reference: [Chart widgets](charts.md)
- Reference: [Table widgets](table-widgets.md)
- Testing: [Test pages, dashboards and widgets](../testing/pages-and-widgets.md)
