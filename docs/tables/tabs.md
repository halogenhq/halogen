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

Give the team named order queues, with count badges on the statuses that need attention.

Before you start: define a resource table as described in [Tables](index.md).

## Add the tabs

Declare `Table::tabs` above the list. Each name identifies a URL value, such as `?tab=pending`:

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

Labels default to sentence case. Use `label` for other wording or a catalog key. `filter` compares a model column to a value of its type, so an `OrderStatus` column takes an enum variant rather than a string. On nullable columns, `None` matches `NULL`.

The active tab combines with search and filters. The server ignores unknown tab names.

## Count each tab's records

`badge_count()` adds a count badge; `badge_color` sets its color, which defaults to gray. Each counted tab has a deferred count query independent of pagination.

Counts follow the resource's scope and exclude soft-deleted records. See [Delete, trash and restore records](../resources/soft-deletes.md).

## Keep records by a condition

Use `constraint` for null checks, comparisons and membership. `Is` supplies `Null`, `NotNull`, `Above`, `AtLeast`, `Below`, `AtMost` and `OneOf`. Records must satisfy every filter and constraint on the tab:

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

For conditions relative to request time, name a resource method with `query`:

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

A `#[tab]` method receives the query and user. Missing declarations or matching methods fail the boot check.

## Open another tab first

The first declared tab opens by default. Use `default_tab` to open a different declared name. This list offers **Pending** first but opens **All**, showing all three orders:

```rust,standalone_crate {preview="The Pending and All tabs with All selected above orders 10263, 10264 and 10265 and their statuses."}
# use app::*;
use halogen::table::{Tab, Table, TextColumn};
use crate::models::*;

fn table(table: Table<Order>) -> Table<Order> {
    table
        .columns((
            TextColumn::new(Order::number),
            TextColumn::new(Order::status),
        ))
        .tabs([
            Tab::new("pending").filter(Order::status, OrderStatus::Pending),
            Tab::new("all"),
        ])
        .default_tab("all")
}
# fn main() {}
```

An undeclared default name fails at boot. [Saved views](saved-views.md) preserve the active tab too.

## Test a tab

Request a tab and assert the records it returns:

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
