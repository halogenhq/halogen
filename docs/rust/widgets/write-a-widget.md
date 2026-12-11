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
laravel make:halogen-widget OrdersToShip
```

The generator exports the widget and registers it on the installed home dashboard. Select one kind:

| Flag | Effect |
|---|---|
| `--stats` | Stats overview; the default. |
| `--chart` | Line chart. |
| `--table --resource OrderResource` | Table over the named resource. |
| `--model Order` | Starts counts for stats or a timestamp-based chart. |
| `--path src/models/order.rs` | Resolves a model not reachable from `src/lib.rs`; requires `--model`. |
| `--without-dashboard` | Omits dashboard registration. |
| `--force` | Overwrites the file. |

A table requires a resource and rejects model/path flags. Inspect the generated query before using its figures for decisions.

## Compute scoped content

Derive `Widget` to supply a name, then implement its user, filters, content and asynchronous content function:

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

Pass `context.scope` queries to aggregates. Aggregates don't infer resource scopes from their columns. Without a registered resource for the model, `scope` leaves the query unchanged.

| Context method | Value |
|---|---|
| `user()` | Acting panel user. |
| `filters()` | Validated dashboard filters. |
| `scope::<M>(query)` | Query restricted by the registered model resource. |
| `table_query()` | Surrounding resource list state, or `None`. |
| `record_key()` | Edit or View route key, or `None`. |
| `page()` | Resource page kind, or `None` on dashboards. |
| `is_panel::<P>()` | Whether this request belongs to panel `P`. |
| `chart_filter::<F>()` | Chart selection, falling back to its default. |

Use `Filters = ()` for resource widgets and dashboards without filters. Override the heading when it depends on context:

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

The heading runs with the page, before deferred content. Keep expensive data work in `content`.

## Declare a stable name

The derived name follows the [wire naming rule](../reference/routes.md): `OrdersToShip` becomes `orders-to-ship`. It keys the prop and URL state, such as `orders-to-ship[page]=2`. Override it explicitly when necessary:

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

Names must use lowercase ASCII words and digits joined by single dashes. Invalid names fail compilation. Names must also be distinct within a page.

## Restrict the audience

Define an ability for figures that only admins may read:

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

Apply it to the registration:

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

Halogen checks visibility before content on full visits and partial reloads. Denied users receive neither schema nor data. A table widget additionally requires its resource's `view_any`.

## Place and load a widget

| Registration method | Effect |
|---|---|
| `visible_for(ability)` | Authorizes before sending content. |
| `eager()` | Computes content in the initial response. |
| `poll(Duration)` | Reloads periodically, pausing during writes. |
| `live::<Model>()` | Refreshes after resource broadcasts. |
| `cache(fresh, stale)` | Uses fresh data, then stale data while recomputing. |
| `column_span(n)`, `column_span_full()` | Sets the grid span. |
| `visible_from(ContainerSize)` | Hides below a container width. |
| `placeholder_height(pixels)` | Reserves loading space. |
| `on(WidgetPage)` | Selects resource page kinds; repeat for several kinds. |

Most widgets defer data into separate requests. Charts wait until visible and load their drawing code then. Eager content delays the initial response. A content failure stays inside the widget with a retry control.

Responsive hiding isn't authorization. Hidden stats and tables can still load; a hidden chart waits for visibility unless eager.

## Keep content current

Use live updates with a polling fallback:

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

Connected live subscriptions replace polling. Without a connected Reverb server, the polling interval applies. A resource subscription requires `view_any`. Partial reloads request the widget prop and retain surrounding form and table state. Table widgets follow their own resource automatically.

## Cache expensive queries

Set fresh and stale durations:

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

This serves fresh content for ten minutes and stale content while recomputing for the rest of the hour. Keys include widget type, user, tenant, validated filters, surrounding record or table state and widget URL state. Cached figures aren't shared between users.

## Place content beside records

Resource header and footer hooks register the same widget types:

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

Without `on`, a resource widget appears on List, Edit and View. Restrict it when its content requires record or table context. Overlapping header/footer placement fails boot. [Resource widgets](../resources/widgets.md) covers contextual queries.

For custom drawing, return serializable content implementing `CustomWidget` and register its component through an asset module. The component receives the content as `data`; the [server integration guide](../extending/custom-components.md) covers registration.

## Troubleshooting

### Repeated registration

```text
the widget `orders-to-ship` is added twice
```

Register each widget once in a page's list.

### Shared name

```text
the widgets `crate::admin::widgets::OrdersToShip` and `crate::reports::OrdersToShip` share the name `orders-to-ship`: declare another for one of them with `#[widget(name = "..")]`
```

Declare distinct names for different widget types on one page. A type that implements `Widget` without deriving its name also fails compilation. Visibility assertions help distinguish a denied widget from one waiting to load.


## See also

- How-to: [Build a dashboard](dashboards.md)
- Reference: [Stats widgets](stats.md)
- Testing: [Test pages, dashboards and widgets](../testing/pages-and-widgets.md)
