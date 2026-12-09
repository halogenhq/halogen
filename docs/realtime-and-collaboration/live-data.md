---
title: Keep lists, records and widgets live
description: Refresh a resource's list, its widgets and its navigation badge as others write its records, or poll where no broadcaster reaches.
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

Keep the shop's order list, its dashboard and the sidebar's counts current while the team ships, with each refresh run as the user who sees it.

Before you start: [Set up broadcasting](set-up.md), so the panel has a Reverb connection.

## Count the changes in a list

A resource's list is live as soon as the panel broadcasts, with no option on the table. When another user creates, updates, deletes or runs an action on one of its records, the list doesn't move its rows: it shows a pill that counts the changes, **3 updated · Refresh**, and **Refresh** reloads the records, their row actions and their groups. The rows stay where they are under the pointer, so nobody marks the wrong order as shipped because the list shifted.

The pill counts distinct changed records. Reloads are throttled to two seconds, so a bulk action coalesces reloads during the burst. Each reload is a partial reload of the list's own props, run as the viewing user with the resource's query scope, projection and policies, and it keeps the search, sort, filters, tab and page.

## Refresh a list at once

`Table::auto_refresh` reloads the list as soon as the changes arrive, rather than offering the pill. It suits a list that several people work through together, such as the orders waiting to ship, where each wants the others' work to drop out of their view:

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

It takes effect in a panel that broadcasts. Without a configured Reverb connection, the list polls as below. A disconnected socket alone does not enable this fallback.

## Poll where no broadcaster reaches

A list in a broadcasting panel without a configured Reverb connection polls its records every 15 seconds, so development with `BROADCAST_CONNECTION=log` still shows others' work. `Table::poll` sets a list's own interval, for data that changes without the panel's writes, such as stock levels that the warehouse's system updates:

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

Each poll reloads the records and keeps the selection. Polling pauses while a save is in flight. An infinitely scrolling list polls only while it shows its first page; loading more rows pauses polling.

`with_polling_toggle` adds a switch above the list that pauses the polling and resumes it, which the browser keeps per user, so someone reading a long note can stop the rows moving. The panel refuses to boot with a polling toggle on a table that doesn't poll. An interval shorter than a millisecond panics when the panel is built.

## Keep a widget live

A [table widget](../dashboards-and-widgets/table-widgets.md) reloads its own prop on its resource's writes, keeping its search, sort, filters and page. It refreshes directly, without the list page's refresh pill.

For a widget whose numbers come from a resource's records, such as Shop's overview of revenue and orders, `live::<M>()` among its options reloads it whenever another browser writes a record of the resource whose model is `M`:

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

The reload is a partial reload of the widget's own prop, throttled, for a user whom that resource's `view_any` allows. It keeps the dashboard's filters and runs the widget's content again for the user. Use `context.scope::<Order>(Order::query())` inside the widget to apply the resource's query scope, as Shop's widgets do. A live subscription doesn't scope arbitrary queries in the widget. A widget can follow several models, one `live` call each.

A live widget doesn't poll while it has broadcast listeners. Its `poll(Duration)` takes over without those listeners, and stays the way to follow data that comes from no resource, such as a payment provider's balance.

## Keep the navigation's badges live

A resource whose item has a [navigation badge](../panels/navigation.md) reloads the badge on the resource's channel, at most once every two seconds, with no option. The Orders badge below counts the pending orders, and drops as the team ships them:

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

Each user's badge counts what their own scope lets them see, since the reload runs the badge as them.

## Refresh a list on your own event

The panel broadcasts only its own writes. Shop's storefront writes orders outside the panel, at checkout, so the Orders list doesn't hear of a new order until it reloads. `Table::live_on::<E>(channel)` makes the list listen on a broadcast event that your application dispatches, on that event's channel, beside the resource's own:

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

Authorize `storefront.orders` in your application's broadcast channel definitions for the users allowed to read orders.

The `#[halogen::resource]` macro reads the table's `live_on` events, and the list's live props listen on their channels too, so a new order counts in the pill, or refreshes the list with `auto_refresh`. The list still reloads its records as each user, so keep the event to IDs, as the panel's own `RecordsChanged` does: everyone on the channel receives its payload.

## Troubleshooting

### A list polls although Reverb runs

The page didn't get the connection: the default broadcast connection isn't `reverb`, or it has no key. Restart the application after changing `.env`.

### A widget doesn't change when orders are shipped

The widget isn't live on the model its numbers come from. Add `live::<Order>()` to its options in the dashboard, and check that the user may `view_any` the order resource, since the widget subscribes to that resource's channel.

## See also

- Guide: [Show who else is editing](presence.md)
- Reference: [Stats widgets](../dashboards-and-widgets/stats.md)
- Concept: [Realtime and collaboration](index.md)
- Testing: [Test events, notifications and realtime](../testing/events-and-notifications.md)
