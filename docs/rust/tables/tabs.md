---
title: Add tabs to a list
description: Divide a list into named tabs with typed conditions, query methods and optional count badges.
type: how-to
related:
  - tables
  - tables/saved-views
  - resources/list-page
  - testing/tables
prerequisites:
  - tables
filament: Tab
---

Put named order queues above the list and give the queues that need attention a count badge.

Before you start, declare a resource and its typed table as described in [Tables, queries and filters](index.md).

## Add the tabs

Declare `Table::tabs` with stable names for `?tab=name`. A label defaults to sentence case; `label` accepts other wording or a catalog key. `filter` takes a model column and a value of its type. On a nullable column, `None` matches null.

The selected tab combines with the search and the filters. An unknown tab name is ignored.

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

## Count each tab's records

Call `badge_count()` for a count beside the tab's label, which the page loads after the list as a deferred prop, and `badge_color` to replace its default gray. Each counted tab adds one count query, whatever the list's pagination, which reads no record. A count follows the resource's scope and the current search and filters, and leaves out the records in the trash.

On a table with a [`count_limit`](large-tables.md#stop-the-count-early), a badge counts up to one record past the limit and reads as the limit and more, such as **10000+**, so a tab over a large table costs what the list's own capped count does.

## Keep records by a condition

Use `constraint` with `Is::Null`, `NotNull`, `Above`, `AtLeast`, `Below`, `AtMost` or `OneOf`. Every declared filter and constraint must hold for the record.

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

Use `query` to pair a tab with a resource method marked `#[tab]`. The method receives the query and the user, so it expresses request-dependent restrictions. An unpaired declaration or method fails the boot check.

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

## Open another tab first

Set `default_tab` to a declared name. Otherwise the first tab opens. An unknown default name fails the boot check. Saved views keep the selected tab.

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

## Test a tab

Request the tab through the list helper and assert both the record keys it holds and those it leaves out. Check counts under the same resource scope: the `tabCounts` prop holds each counted tab's figure by name. [Test tables](../testing/tables.md) covers the tab helpers.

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

- How-to: [Keep large tables fast](large-tables.md)
- How-to: [Save and share views](saved-views.md)
- Explanation: [Policies and record scopes](../concepts/authorization.md)
- Testing: [Test tables](../testing/tables.md)
