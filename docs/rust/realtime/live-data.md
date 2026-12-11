---
title: Keep lists, records and widgets live
description: Choose refresh pills, automatic list reloads, live widgets and navigation badges, or polling for data that changes outside the panel.
type: how-to
related:
  - realtime/set-up
  - realtime/presence
  - widgets/stats
  - tables
prerequisites:
  - realtime
roadmap: [P38]
---

Keep order lists, counts and dashboards aligned with saved records. [Set up broadcasting](set-up.md) before choosing live sources, and use polling for changes that emit no panel event.

## Refresh a list at once

Opt into automatic list reloads:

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

Without `auto_refresh`, list changes accumulate behind **Refresh** so rows don't move during selection. Automatic refresh reloads the current list query. Each response applies the recipient's scope and visible columns.

## Poll data that changes outside the panel

Use a bounded interval for storefront or external writes:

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

`polling_toggle` lets the user pause updates. Polling consumes a request and query each time; select an interval that fits the team's need and query cost. It complements broadcasts when changes originate elsewhere.

## Follow a widget's sources

Declare the models that affect a widget:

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

`live::<Order>` subscribes to order changes; it doesn't infer dependencies from the widget's query. Table widgets follow their resource. Ordinary widgets can use configured polling when they lack a live connection.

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

The resource's channel prompts badge reloads. A count must use the same visibility boundary as its destination; an unscoped count can reveal records hidden from that user.

## Refresh a list on your own event

Declare an application broadcast event for work outside panel handlers:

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

Then subscribe the table to it:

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

Authorize the application channel separately. Receiving an event requests a reload; its payload must not be treated as permission to read records. Panel write events already drive the built-in resource channels.

## Keep open records current

Edit forms merge saved record values independently of list refresh settings. Untouched fields adopt saved values, edited fields keep local input, and conflicting values require review. [Presence](presence.md#take-the-others-saves) explains that merge and its version protection.

## See also

- Reference: [Stats widgets](../widgets/stats.md)
- How-to: [Handle concurrent edits](../resources/stale-saves.md)
- Explanation: [Where a panel spends its time](../concepts/performance.md)
- Testing: [Test events and notifications](../testing/events-and-notifications.md)
