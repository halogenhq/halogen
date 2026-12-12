---
title: Keep lists, records and widgets live
description: Choose refresh pills, automatic list reloads, your own broadcast events, live widgets and badges, or polling for data that changes outside the panel.
type: how-to
related:
  - realtime/set-up
  - realtime/presence
  - widgets/stats
  - tables
  - testing/events-and-notifications
prerequisites:
  - realtime
---

Keep the team's order lists, counts and dashboards in step with the records they show. A panel that [broadcasts](set-up.md) tells every open list of a resource about each write that the panel makes to its records, and the list reloads under each viewer's own policy and query scope. Writes that happen elsewhere, such as the storefront's checkout, reach the panel through an event of your own, and a panel without a Reverb server keeps its lists current by polling.

## Refresh a list at once

By default a list collects the changes that arrive while it's open behind a **3 updated · Refresh** pill, so no row moves while the user selects or reads. Opt into immediate reloads with `Table::auto_refresh`:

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

Each reload runs the list's current query again, with its search, filters, sort and page, and each response applies the recipient's scope and visible columns. A list that scrolls infinitely reloads from its first page, since Inertia merges its rows rather than replacing them.

## Follow your own event

The panel broadcasts its own writes. A write that your application makes outside the panel, such as an order that the storefront's checkout saves, reaches an open list through a broadcast event of yours. Declare the event on a private channel:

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

Dispatch it where the checkout saves the order, with `OrderPlaced { order_id: order.id }.dispatch().await?`, as [Laravel for Rust's broadcasting guide](https://laravel.com/rust/docs/0.x/broadcasting#broadcasting-events) describes. Then have the table follow it with `Table::live_on_channel`, naming the channel without its `private-` prefix:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
# mod events {
#     use laravel::event::Event;
#
#     #[derive(Event)]
#     #[event(broadcast(private = "storefront.orders"))]
#     pub struct OrderPlaced {
#         pub order_id: i64,
#     }
# }
use halogen::table::{Table, TextColumn};

use crate::events::OrderPlaced;
use crate::models::Order;

fn table(table: Table<Order>) -> Table<Order> {
    table
        .columns((TextColumn::new(Order::number), TextColumn::new(Order::status).badge()))
        // Orders arrive from the storefront while the team works the list.
        .live_on_channel::<OrderPlaced>("storefront.orders")
}
# fn main() {}
```

The list takes the event as it takes the panel's own writes: behind the refresh pill, which counts each event as one change, since the event names no record the list could match, or at once with `auto_refresh`. The resource's navigation badge and the widgets that follow its records reload on the event too. The list listens under the name that `#[derive(Event)]` gives the event, its `name` or else the struct's name, so an event that implements `broadcast_as` itself isn't heard. Call `live_on_channel` once for each event the list follows.

You don't authorize the channel yourself. The panel's broadcasting endpoint lets a user subscribe when the policy of a resource whose list follows the channel lets them `view_any`. Every subscriber receives the same payload, so give the event IDs alone: the list reloads its rows from the server, and the payload is never permission to read a record.

### Events under tenants

In a panel with [tenants](../tenancy/index.md), each tenant's lists hear their own tenant's events alone. Put `{tenant}` in the channel, and the panel fills it with the list's tenant's segment in the panel's URLs, such as `acme` in `/admin/acme/orders`. The table follows `"orders.{tenant}"`, and the event broadcasts on `"orders.{store}"` from a field that holds the same segment. The panel authorizes the channel at the tenant's endpoint, `POST {panel}/{tenant}/broadcasting/auth`, for a member of that tenant, and refuses another tenant's channel there.

### Channels the panel refuses

The panel refuses to boot when a list follows a channel that it can't listen on. Each problem names the resource and the channel:

```text
OrderResource's list follows the channel `halogen.orders`, which is a name of the panel's own channels: give the event a channel outside `halogen.` and `halogen-`
OrderResource's list follows the channel `orders.{order}`, whose `{order}` the list can't fill: name it with fixed segments and `{tenant}`
OrderResource's list follows the channel `orders/placed`, which isn't a channel's name: give it segments of ASCII letters, digits and `_ - = @ , ;`, joined by dots
OrderResource's list follows the channel `orders`, which every tenant's lists would share: add the tenant's segment, as `orders.{tenant}`
OrderResource's list follows the channel `orders.{tenant}`, whose `{tenant}` a panel without tenants has none of: drop it
OrderResource's list follows the channel `orders.{tenant}.{tenant}`, which holds `{tenant}` twice: keep one
```

## Poll data that changes outside the panel

Polling reloads a list on a timer, for a panel that no Reverb server reaches:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use std::time::Duration;

use halogen::table::{Table, TextColumn};

use crate::models::Product;

fn table(table: Table<Product>) -> Table<Product> {
    table
        .columns((TextColumn::new(Product::name), TextColumn::new(Product::stock)))
        .poll(Duration::from_secs(30))
        .polling_toggle()
}
# fn main() {}
```

`polling_toggle` lets the user pause the updates, and the browser keeps the pause for them. Each poll costs a request and the list's query, so choose an interval that fits how fast the data changes and what its query costs.

A list keeps one way of staying current. In a panel that broadcasts to a configured Reverb server, the list reloads on its channels, and sends neither its interval nor its toggle, so it never polls as well. The same table polls in a panel without that connection, such as a deploy that runs no Reverb server. A write that broadcasts nothing, such as a script that updates the stock in the database, reaches a live list through [an event of your own](#follow-your-own-event).

## Follow a widget's sources

Declare the models whose writes change a widget:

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

`live::<Order>` reloads the widget on each write of an order, and on each event that the orders list follows. Halogen doesn't infer the models from the widget's query. A table widget follows its resource with no declaration. A live widget, as a live list does, reloads on its channels rather than on its poll interval, which it keeps for a panel without a broadcast connection.

## Keep navigation counts current

Build the badge from the user's scoped query:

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

The badge reloads on the resource's channel and on the events its list follows. Count within the same boundary as the list it leads to: an unscoped count reveals how many records the user can't see.

The badges of a sub-navigation reload the same way. On a record's pages, a [nested resource's](../resources/nested-resources.md) badge reloads as the nested resource's records under that record change, on the channel where their writes broadcast. On the pages of a [cluster](../panels/clusters.md), each member resource's badge reloads as its records change, for a user whom the resource lets `view_any`. Each badge loads after its page shows, so counting never holds up a visit.

## Keep open records current

An edit form merges saved values independently of the list's settings. Untouched fields take the saved values, edited fields keep the user's input, and a field that both changed waits for the user's review. [Presence](presence.md#take-the-others-saves) explains that merge and its version check.

## See also

- How-to: [Set up broadcasting](set-up.md)
- Reference: [Stats widgets](../widgets/stats.md)
- How-to: [Handle concurrent edits](../resources/stale-saves.md)
- Testing: [Test events and notifications](../testing/events-and-notifications.md)
- Explanation: [Where a panel spends its time](../concepts/performance.md)
