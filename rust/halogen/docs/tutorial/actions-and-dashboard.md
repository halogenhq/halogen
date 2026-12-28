# Actions and the Dashboard

Add a button that ships orders and a dashboard with the sales.

## Introduction

In the [last chapter](customers-and-orders.md) you gave each order a page. To ship one, Sam still has to open the form, choose a status and fill in the date. In this chapter you give him a button that does it in one click, and you build a dashboard with Olivia's sales.

## Shipping one order

An [action](../actions/index.md) is a button that runs your code. This one ships an order from its row in the list.

### Deciding who may ship

Anyone on the team may ship an order, as long as it is still open. Add this rule to `OrderPolicy`, beside the methods it has:

```rs title="src/models/order.rs"
/// Hands an order to the carrier, once it has been paid for or packed.
pub fn ship(_user: &User, order: &Order) -> Access {
    if order.status.is_open() {
        Access::allow()
    } else {
        Access::deny("Only a pending or processing order ships.")
    }
}
```

Halogen asks the rule when it draws the list, and again when someone clicks. If Olivia has just shipped the same order, Sam's click is refused, even though his list still says **Pending**.

### Writing the action

The action sets the status and the shipping date together, and then shows a message:

```rs title="src/admin/actions/mark_as_shipped.rs"
use halogen::{Action, ActionDefinition, ActionResult, Icon, RowPatch};
use laravel::auth::Access;

use crate::models::{Order, OrderPolicy, OrderStatus, User};

/// Hands a pending or processing order to the carrier. The row shows it shipped at
/// once, while the server writes it.
#[derive(Action)]
pub struct MarkAsShipped;

impl Action for MarkAsShipped {
    type Model = Order;
    type User = User;
    type Input = ();

    fn definition(
        definition: ActionDefinition<Order, ()>,
    ) -> ActionDefinition<Order, ()> {
        definition
            .icon(Icon::Truck)
            .optimistic(RowPatch::new().set(Order::status, OrderStatus::Shipped))
    }

    async fn authorize(user: &User, order: &Order) -> laravel::Result<Access> {
        Ok(OrderPolicy::ship(user, order))
    }

    async fn handle(
        order: &mut Order,
        _user: &User,
        _input: (),
    ) -> laravel::Result<ActionResult> {
        ship(order).await?;
        Ok(ActionResult::success(format!(
            "Order #{} shipped.",
            order.number
        )))
    }
}

async fn ship(order: &mut Order) -> laravel::Result<()> {
    order
        .update()
        .status(OrderStatus::Shipped)
        .shipped_at(laravel::now())
        .await
}
```

The `optimistic` method changes the status on the screen at once, before the server answers. If the action is refused, the row goes back to what it was. You may read more in [Results and Undo](../actions/results-and-undo.md).

Declare `mod mark_as_shipped;` and `pub use mark_as_shipped::MarkAsShipped;` in `src/admin/actions/mod.rs`, and add `pub mod actions;` to `src/admin/mod.rs`. Then import `MarkAsShipped` from `crate::admin::actions` in `src/admin/resources/orders.rs`.

### Adding it to the list

Replace the `record_actions` method of your order resource. The action goes beside the menu, so it takes one click:

```rs title="src/admin/resources/orders.rs" preview="An orders list where each row has a truck button that ships it, beside its menu."
fn record_actions(actions: Actions<Self>) -> Actions<Self> {
    actions.add::<MarkAsShipped>().group(
        ActionGroup::new()
            .add::<ViewAction>()
            .add::<EditAction>()
            .add::<DeleteAction>(),
    )
}
```

Open **Orders** and ship a pending one. The message names the order, and you find it under **Shipped** with its shipping date filled in. Orders that have left the warehouse don't have the button.

## Shipping several orders

On a busy morning Sam wants to select twenty orders and ship them together. A [bulk action](../actions/bulk-actions.md) works on a selection. It checks the same rule for each order, ships those that pass and skips the rest:

```rs title="src/admin/actions/mark_as_shipped.rs"
use halogen::{Action, ActionDefinition, ActionResult, BulkAction, Icon, RowPatch};
use laravel::auth::Access;

use crate::models::{Order, OrderPolicy, OrderStatus, User};

/// Hands a pending or processing order to the carrier. The row shows it shipped at
/// once, while the server writes it.
#[derive(Action)]
pub struct MarkAsShipped;

impl Action for MarkAsShipped {
    type Model = Order;
    type User = User;
    type Input = ();

    fn definition(
        definition: ActionDefinition<Order, ()>,
    ) -> ActionDefinition<Order, ()> {
        definition
            .icon(Icon::Truck)
            .optimistic(RowPatch::new().set(Order::status, OrderStatus::Shipped))
    }

    async fn authorize(user: &User, order: &Order) -> laravel::Result<Access> {
        Ok(OrderPolicy::ship(user, order))
    }

    async fn handle(
        order: &mut Order,
        _user: &User,
        _input: (),
    ) -> laravel::Result<ActionResult> {
        ship(order).await?;
        Ok(ActionResult::success(format!(
            "Order #{} shipped.",
            order.number
        )))
    }
}

/// Hands every selected order that is still open to the carrier, and skips the
/// others. The selected rows show the orders shipped at once, while the server writes
/// them.
#[derive(Action)]
pub struct MarkSelectedAsShipped;

impl BulkAction for MarkSelectedAsShipped {
    type Model = Order;
    type User = User;
    type Input = ();

    fn definition(definition: ActionDefinition<Order>) -> ActionDefinition<Order> {
        definition
            .label("Mark as shipped")
            .icon(Icon::Truck)
            .deselect_records_after_completion()
            .optimistic(RowPatch::new().set(Order::status, OrderStatus::Shipped))
    }

    async fn authorize(user: &User, order: &Order) -> laravel::Result<Access> {
        Ok(OrderPolicy::ship(user, order))
    }

    async fn handle(
        order: &mut Order,
        _user: &User,
        _input: &(),
    ) -> laravel::Result<()> {
        ship(order).await
    }
}

async fn ship(order: &mut Order) -> laravel::Result<()> {
    order
        .update()
        .status(OrderStatus::Shipped)
        .shipped_at(laravel::now())
        .await
}
```

This is the whole file, so it replaces the one above. Export `MarkSelectedAsShipped` beside `MarkAsShipped`. Then add the `toolbar_actions` method to your order resource. Import `MarkSelectedAsShipped` there too, with `BulkActions` and `DeleteBulkAction` from `halogen::action`:

```rs title="src/admin/resources/orders.rs" preview="An orders list with one row selected, and a toolbar offering Mark as shipped and Delete."
fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
    actions
        .add::<MarkSelectedAsShipped>()
        .add::<DeleteBulkAction>()
}
```

Go to **All** and select one pending order and one that is already delivered. Choose **Mark as shipped**. The message says that one order was shipped and one was skipped, and the delivered order hasn't changed.

The `deselect_records_after_completion` method clears the selection when the action is done.

## The dashboard

Olivia wants to see how the store is doing without opening each order. At the end of this section, her home page looks like this:

![Shop's dashboard, with four figures, the revenue of each week and the orders by status.](../../art/dashboard-light.webp)

Each block on the dashboard is a [widget](../widgets/index.md). You will write three.

### Showing the key figures

The first one is a row of [stats](../widgets/stats.md): revenue, orders, new customers and the average order. Each compares the last 30 days with the 30 days before them:

```rs title="src/admin/widgets/shop_overview.rs"
use halogen::widgets::{
    Context, Interval, Stat, StatsOverviewWidget, Trend, TrendValue, Widget,
};
use halogen::{Color, Icon};

use crate::models::{Customer, Order, OrderStatus, User};

/// The last 30 days' revenue, orders, new customers and average order, each against the
/// 30 days before, with its day-by-day trend. Cancelled orders count for none of them.
#[derive(Widget)]
pub struct ShopOverview;

impl Widget for ShopOverview {
    type User = User;
    type Filters = ();
    type Content = StatsOverviewWidget;

    async fn content(
        context: &Context<'_, Self>,
    ) -> laravel::Result<StatsOverviewWidget> {
        let paid = || {
            context
                .scope::<Order>(Order::query())
                .filter(Order::status.ne(OrderStatus::Cancelled))
        };
        let customers = || context.scope::<Customer>(Customer::query());

        let revenue = Trend::of(paid(), Order::placed_at)
            .per(Interval::Day)
            .last(30)
            .sum(Order::total)
            .await?;
        let orders = Trend::of(paid(), Order::placed_at)
            .per(Interval::Day)
            .last(30)
            .count()
            .await?;
        let signups = Trend::of(customers(), Customer::created_at)
            .per(Interval::Day)
            .last(30)
            .count()
            .await?;
        let average = Trend::of(paid(), Order::placed_at)
            .per(Interval::Day)
            .last(30)
            .avg(Order::total)
            .await?;

        Ok(StatsOverviewWidget::new([
            Stat::of(paid())
                .label("Revenue")
                .compare_previous(Order::placed_at, 30)
                .sum(Order::total)
                .await?
                .money("USD")
                .icon(Icon::DollarSign)
                .chart_color(Color::Success)
                .chart(daily(&revenue)),
            Stat::of(paid())
                .label("New orders")
                .compare_previous(Order::placed_at, 30)
                .count()
                .await?
                .icon(Icon::ShoppingCart)
                .chart_color(Color::Primary)
                .chart(daily(&orders)),
            Stat::of(customers())
                .label("New customers")
                .compare_previous(Customer::created_at, 30)
                .count()
                .await?
                .icon(Icon::UserPlus)
                .chart_color(Color::Info)
                .chart(daily(&signups)),
            Stat::of(paid())
                .label("Average order")
                .compare_previous(Order::placed_at, 30)
                .avg(Order::total)
                .await?
                .money("USD")
                .icon(Icon::Receipt)
                .chart_color(Color::Warning)
                .chart(daily(&average)),
        ]))
    }
}

fn daily(trend: &[TrendValue]) -> impl Iterator<Item = f64> {
    trend.iter().map(|day| day.aggregate)
}
```

A cancelled order brings in no money, so the widget leaves those out. New customers count from the day they signed up, even if they haven't ordered yet. Every query starts from what the signed-in user may see.

Declare `mod shop_overview;` and `pub use shop_overview::ShopOverview;` in `src/admin/widgets/mod.rs`, and add `pub mod widgets;` to `src/admin/mod.rs`. Then put the widget on the dashboard:

```rs title="src/admin/dashboard.rs"
use halogen::widgets::Widgets;
use halogen::{Dashboard, PanelPage};

use crate::admin::widgets::ShopOverview; // [!code ++]
use crate::models::User;

/// The panel's home page: how the shop did over the last month.
pub struct ShopDashboard;

impl PanelPage for ShopDashboard {
    type User = User;
    const SLUG: &'static str = "";
}

impl Dashboard for ShopDashboard {
    type Filters = ();

    fn widgets(widgets: Widgets<User>) -> Widgets<User> {
        widgets.add_with::<ShopOverview>(|widget| widget.eager()) // [!code ++]
    }
}
```

By default, a widget loads after the page. The `eager` method sends these figures with the page, because they are the first thing Olivia looks at.

### Drawing the revenue

The second widget is a [chart](../widgets/charts.md) of the revenue in dollars, over 16 weeks. It counts each order in the week it was placed, and leaves out the cancelled ones:

```rs title="src/admin/widgets/revenue_per_week.rs"
use halogen::schema::NumberFormat;
use halogen::widgets::{ChartWidget, Context, Curve, Interval, Trend, Widget};

use crate::models::{Order, OrderStatus, User};

/// The revenue of each of the last 16 weeks.
#[derive(Widget)]
pub struct RevenuePerWeek;

impl Widget for RevenuePerWeek {
    type User = User;
    type Filters = ();
    type Content = ChartWidget;

    const HEADING: Option<&'static str> = Some("Revenue per week");
    const DESCRIPTION: Option<&'static str> =
        Some("The last 16 weeks, cancelled orders excluded.");

    async fn content(context: &Context<'_, Self>) -> laravel::Result<ChartWidget> {
        let paid = context
            .scope::<Order>(Order::query())
            .filter(Order::status.ne(OrderStatus::Cancelled));
        let weeks = Trend::of(paid, Order::placed_at)
            .per(Interval::Week)
            .last(16)
            .sum(Order::total)
            .await?;
        Ok(ChartWidget::area()
            .trend("Revenue", &weeks)
            .curve(Curve::Smooth)
            .y_axis(NumberFormat {
                currency: Some("USD".into()),
                decimal_places: Some(0),
                ..NumberFormat::default()
            }))
    }
}
```

Declare and export it in the widgets module as before, and add it after the stats:

```rs title="src/admin/dashboard.rs"
use halogen::widgets::Widgets;
use halogen::{Dashboard, PanelPage};

use crate::admin::widgets::{RevenuePerWeek, ShopOverview};
use crate::models::User;

/// The panel's home page: how the shop did over the last month.
pub struct ShopDashboard;

impl PanelPage for ShopDashboard {
    type User = User;
    const SLUG: &'static str = "";
}

impl Dashboard for ShopDashboard {
    type Filters = ();

    fn widgets(widgets: Widgets<User>) -> Widgets<User> {
        widgets
            .add_with::<ShopOverview>(|widget| widget.eager())
            .add::<RevenuePerWeek>() // [!code ++]
    }
}
```

A chart loads its data when it scrolls into view, so it doesn't slow down the rest of the page.

### Counting the orders by status

The last widget shows how many orders of the last 30 days are in each status. This one counts the cancelled orders too, and a status without any orders shows a zero:

```rs title="src/admin/widgets/orders_by_status.rs"
use halogen::widgets::{ChartWidget, Context, Partition, Widget};
use laravel::time::ToSpan;

use crate::models::{Order, User};

/// How the orders of the last 30 days stand, one slice per status.
#[derive(Widget)]
pub struct OrdersByStatus;

impl Widget for OrdersByStatus {
    type User = User;
    type Filters = ();
    type Content = ChartWidget;

    const HEADING: Option<&'static str> = Some("Orders by status");
    const DESCRIPTION: Option<&'static str> = Some("Placed in the last 30 days.");

    async fn content(context: &Context<'_, Self>) -> laravel::Result<ChartWidget> {
        let since = laravel::now() - 30.days();
        let orders = context
            .scope::<Order>(Order::query())
            .filter(Order::placed_at.ge(&since));
        let statuses = Partition::of(orders, Order::status).count().await?;
        Ok(ChartWidget::doughnut().partition("Orders", &statuses))
    }
}
```

Declare and export it too. This is the finished dashboard:

```rs title="src/admin/dashboard.rs"
use halogen::widgets::Widgets;
use halogen::{Dashboard, PanelPage};

use crate::admin::widgets::{OrdersByStatus, RevenuePerWeek, ShopOverview};
use crate::models::User;

/// The panel's home page: how the shop did over the last month.
pub struct ShopDashboard;

impl PanelPage for ShopDashboard {
    type User = User;
    const SLUG: &'static str = "";
}

impl Dashboard for ShopDashboard {
    type Filters = ();

    fn widgets(widgets: Widgets<User>) -> Widgets<User> {
        widgets
            .add_with::<ShopOverview>(|widget| widget.eager())
            .add::<RevenuePerWeek>()
            .add::<OrdersByStatus>()
    }
}
```

Open `/admin`. Ship a pending order that was placed in the last 30 days and come back: **Pending** has one order less, and **Shipped** has one more. The revenue is the same, because a pending order already counted.

## Next steps

Shop does everything that Olivia and Sam asked for. In the last chapter, you [test it and ship it](testing-and-shipping.md).
