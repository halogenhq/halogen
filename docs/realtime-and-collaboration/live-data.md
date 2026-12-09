---
title: Keep lists, records and widgets live
description: Choose refresh pills, automatic list reloads, live widgets and navigation badges, or polling for data that changes outside the panel.
type: how-to
related:
  - realtime-and-collaboration/set-up
  - realtime-and-collaboration/presence
  - dashboards-and-widgets/stats
  - tables/index
prerequisites:
  - realtime-and-collaboration
roadmap: [P38]
---

Keep the shop's lists, dashboard and navigation counts current as the team works through orders.

Before you start: [Set up broadcasting](set-up.md) to connect the panel's browsers to Reverb.

## Refresh a list at once

Add `Table::auto_refresh()` when users need changes to appear without clicking **Refresh**:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Order, OrderPolicy};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((TextInput::new(Order::number).required().max_length(20),))
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table
            .columns((
                TextColumn::new(Order::number).prefix("#").searchable(),
                TextColumn::new(Order::status).badge(),
            ))
            // The team ships from this list together, and each sees the others' work go.
            .auto_refresh()
    }
}
# fn main() {}
```

In a connected broadcasting panel, another browser's write reloads the list through the viewing user's query scope, projection and policies. Search, sort, filters, tab and page stay in the query. An infinitely scrolling list refreshes from its first page.

## Count the changes in a list

Leave `auto_refresh` off to keep the rows still while users select records and actions. A resource list subscribes automatically and shows **3 updated · Refresh** when another browser writes its records. The count is the number of distinct changed records, including creates, updates, deletes and actions.

**Refresh** reloads the records, row actions and groups through a partial reload. The list's live props use a two-second throttle to gather bursts of writes. Widgets and navigation badges can refresh while the list waits for the user.

## Poll where no broadcaster reaches

A broadcasting panel without a configured Reverb connection polls lists every 15 seconds. This covers connections such as `log` in development. A configured socket disconnecting doesn't enable polling.

Use `Table::poll` for an explicit interval, including data written outside the panel. For example, stock levels may come from a warehouse system. In the product resource's `table`:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use std::time::Duration;

use halogen::table::{Table, TextColumn};

use crate::models::Product;

fn table(table: Table<Product>) -> Table<Product> {
    table
        .columns((TextColumn::new(Product::name), TextColumn::new(Product::stock)))
        .poll(Duration::from_secs(30))
        .with_polling_toggle()
}
# fn main() {}
```

Polling reloads records while preserving selection. It pauses during a save and, for an infinitely scrolling list, after the user loads beyond the first page.

`with_polling_toggle` adds a pause/resume button above the list. The browser remembers the choice per user. The panel fails its boot check if the toggle has no `poll` interval to control. An interval shorter than one millisecond panics when the table is built.

## Keep a widget live

A [table widget](../dashboards-and-widgets/table-widgets.md) follows its resource's writes automatically. It reloads its own prop, preserving its search, sort, filters and page, without a refresh pill.

For another widget, declare the models it follows with `live::<M>()` in its dashboard options:

```rust,standalone_crate {title="src/admin/dashboard.rs"}
# use app::*;
use halogen::widgets::Widgets;
use halogen::{Dashboard, PanelPage};

use crate::admin::widgets::{OrdersByStatus, RevenuePerWeek, ShopOverview};
use crate::models::{Order, User};

pub struct ShopDashboard;

impl PanelPage for ShopDashboard {
    type User = User;
    const SLUG: &'static str = "";
}

impl Dashboard for ShopDashboard {
    type Filters = ();

    fn widgets(widgets: Widgets<User>) -> Widgets<User> {
        widgets
            .add_with::<ShopOverview>(|widget| widget.eager().live::<Order>())
            .add_with::<OrdersByStatus>(|widget| widget.live::<Order>())
            .add::<RevenuePerWeek>()
    }
}
# fn main() {}
```

The example refreshes `ShopOverview` and `OrdersByStatus` when Order records change. Each widget reloads its own prop with a throttle, retains the dashboard filters and runs its content as the viewing user. Subscriptions require the resource's `view_any` access.

Call `context.scope::<Order>(Order::query())` inside the widget to apply the resource's query scope, as Shop's widgets do. A live subscription doesn't scope a widget's queries. Repeat `live` for each model the widget follows.

A widget with broadcast listeners suppresses its polling interval. Its `poll(Duration)` applies when it has no listeners and also serves data with no resource, such as a payment provider's balance.

## Keep the navigation's badges live

A resource's [navigation badge](../panels/navigation.md) follows its resource channel without another option. This Orders badge counts pending orders:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::{Badge, Color};

use crate::models::{Order, OrderPolicy, OrderStatus, User};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl OrderResource {
    async fn navigation_badge(user: &User) -> laravel::Result<Option<Badge>> {
        let pending = Self::scoped_query(user)?
            .filter(Order::status.eq(OrderStatus::Pending))
            .count()
            .await?;
        Ok((pending > 0).then(|| Badge::new(pending).color(Color::Warning)))
    }

    fn form(form: Form<Order>) -> Form<Order> {
        form.components((TextInput::new(Order::number).required().max_length(20),))
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns((TextColumn::new(Order::number),))
    }
}
# fn main() {}
```

Badge reloads run at most once every two seconds, as the viewing user. The scoped query therefore counts that user's visible orders.

## Refresh a list on your own event

Writes outside the panel don't dispatch its record-change broadcasts. Define an application broadcast event for orders placed through a storefront:

```rust,standalone_crate {title="src/events.rs"}
use laravel::event::Event;

/// A customer placed an order at the storefront's checkout.
#[derive(Event)]
#[event(broadcast(private = "storefront.orders"))]
pub struct OrderPlaced {
    pub order_id: i64,
}
# fn main() {}
```

Listen to the event alongside the resource's own channel with `Table::live_on::<E>(channel)`, in the order resource's `table`:

```rust,ignore {title="src/admin/resources/orders.rs"}
use halogen::table::{Table, TextColumn};

use crate::events::OrderPlaced;
use crate::models::Order;

fn table(table: Table<Order>) -> Table<Order> {
    table
        .columns((TextColumn::new(Order::number), TextColumn::new(Order::status).badge()))
        .live_on::<OrderPlaced>("storefront.orders")
}
```

Authorize `storefront.orders` in your application's broadcast channel definitions for users allowed to read orders. The resource macro supplies the table's event listeners to the list's live props. An event contributes to the refresh pill or triggers `auto_refresh`.

Keep the payload to identifiers: every subscriber receives it. The subsequent reload applies each viewer's access checks, as it does for `RecordsChanged`.

## Troubleshooting

### A list polls although Reverb runs

Check the application's default broadcast connection and key. The panel supplies a browser connection only for Reverb with a nonempty key. Restart the application after changing `.env`.

### A widget doesn't change when orders are shipped

Add `live::<Order>()` to its dashboard options and check the viewing user's `view_any` access to the order resource.

## See also

- Guide: [Show who else is editing](presence.md)
- Reference: [Stats widgets](../dashboards-and-widgets/stats.md)
- Concept: [Realtime and collaboration](index.md)
- Testing: [Test events, notifications and realtime](../testing/events-and-notifications.md)
