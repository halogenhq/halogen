---
title: Add tabs to a list
description: Divide a list into named tabs with typed conditions, query methods and optional count badges.
type: how-to
related:
  - tables/filters
  - tables/saved-views
  - resources/list-page
  - testing/tables
prerequisites:
  - tables
filament: Tab
---

Give the orders list separate queues for pending, processing and shipped orders, with counts beside the queues that need attention.

Before you start: declare a resource table as described in [Tables](index.md).

## Add the tabs

Add tabs with `Table::tabs`. Each name becomes a URL value such as `?tab=pending`:

```rust,standalone_crate {title="src/admin/resources/orders.rs" preview="Orders 10263, 10264 and 10265 under the tabs All, Pending, Processing and Shipped with their icons, open on All, with a count of 1 on Pending and on Processing."}
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{Tab, Table, TextColumn};
use halogen::{Color, Icon};

use crate::models::{Order, OrderPolicy, OrderStatus};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((TextInput::new(Order::number).required(),))
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns((TextColumn::new(Order::number),)).tabs([
            Tab::new("all"),
            Tab::new("pending")
                .icon(Icon::Clock)
                .filter(Order::status, OrderStatus::Pending)
                .badge_count()
                .badge_color(Color::Warning),
            Tab::new("processing")
                .icon(Icon::Package)
                .filter(Order::status, OrderStatus::Processing)
                .badge_count()
                .badge_color(Color::Info),
            Tab::new("shipped")
                .icon(Icon::Truck)
                .filter(Order::status, OrderStatus::Shipped),
        ])
    }
}
# fn main() {}
```

A tab's label defaults to its name in sentence case. Use `label` for different text or a catalog key. `filter` compares a model column with a value of its own type; a string cannot stand in for an `OrderStatus` variant. On nullable columns, `None` matches `NULL`.

The active tab combines with the list's search and filters. Unknown tab names are ignored.

## Count each tab's records

Add `badge_count()` to display a count and `badge_color` to choose its color; the default badge is gray. Each counted tab runs a deferred count query, independently of pagination. Counts follow the resource's scope and exclude soft-deleted records. See [Delete, trash and restore records](../resources/soft-deletes.md).

## Keep records by a condition

Use `constraint` for null checks, comparisons or membership. `Is` offers `Null`, `NotNull`, `Above`, `AtLeast`, `Below`, `AtMost` and `OneOf`. Every constraint and filter on a tab must match:

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn tabs() -> Vec<Tab<Order>> { vec![
Tab::new("to_ship")
    .label("To ship")
    .constraint(
        Order::status,
        Is::OneOf(vec![OrderStatus::Pending, OrderStatus::Processing]),
    )
    .constraint(Order::shipped_at, Is::Null)
    .badge_count(),
# ] }
# fn main() {}
```

## Keep records through a method

Use `query` for a condition that needs a resource method, such as a deadline relative to the request time:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{Is, Tab, Table, TextColumn};
use halogen::{Color, Icon};
use laravel::db::Builder;
use laravel::time::{Timestamp, ToSpan};

use crate::models::{Order, OrderPolicy, OrderStatus, User};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((TextInput::new(Order::number).required(),))
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns((TextColumn::new(Order::number),)).tabs([
            Tab::new("all"),
            Tab::new("late")
                .icon(Icon::AlarmClock)
                .constraint(Order::shipped_at, Is::Null)
                .query("late")
                .badge_count()
                .badge_color(Color::Danger),
        ])
    }

    /// Open orders placed more than three days ago, which the team ships first.
    #[tab("late")]
    fn late(query: Builder<Order>, _user: &User) -> Builder<Order> {
        query
            .filter(Order::status.is_in([OrderStatus::Pending, OrderStatus::Processing]))
            .filter(Order::placed_at.lt(Timestamp::now() - 3.days()))
    }
}
# fn main() {}
```

The `#[tab]` method receives the query and user. A declaration without its matching method, or a marked method without a declaration, fails the boot check.

## Open another tab first

The first declared tab opens by default. Set `default_tab` to another declared name:

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Order>) -> Table<Order> {
table.default_tab("pending")
# }
# fn main() {}
```

An unknown default name fails at boot. A [saved view](saved-views.md) also preserves the active tab.

## Test a tab

Request the tab and assert which records the list returns:

```rust,no_run,test_harness {title="tests/orders.rs"}
use app::admin::resources::OrderResource;
use app::models::{Order, OrderStatus, User};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_pending_tab_holds_pending_orders(app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let pending = create!(Order::factory() { status: OrderStatus::Pending }).await?;
    let shipped = create!(Order::factory() { status: OrderStatus::Shipped }).await?;

    app.halogen()
        .query([("tab", "pending")])
        .index::<OrderResource>()
        .acting_as(&staff)
        .await
        .assert_halogen()
        .resource::<OrderResource>()
        .assert_can_see_table_records([&pending.number])
        .assert_can_not_see_table_records([&shipped.number]);
    Ok(())
}
```

## See also

- Concept: [Filters](filters.md)
- Guide: [Save and share views](saved-views.md)
- Guide: [Customize the List page](../resources/list-page.md)
- Testing: [Test tables](../testing/tables.md)
