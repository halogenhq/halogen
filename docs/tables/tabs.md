---
title: Add tabs to a list
description: Put a row of tabs above a list, each keeping the records of a column's value, a condition or a method of yours, with a count in its badge.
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

Split the orders list into the queues the team works through, Pending, Processing, Shipped, each tab with how many orders it holds.

Before you start: a resource with a table, as in [Tables](index.md).

## Add the tabs

`tabs` puts a row of tabs above the list. `Tab::new("pending")` names the tab in the URL, as `?tab=pending`, and takes its label from the name, **Pending**, until `label` gives other words or a catalog key. `filter` keeps the records whose column equals a value:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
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

`filter` takes a value of the column's own type, so `filter(Order::status, "pending")` doesn't compile. A value of `None` on an `Option` column keeps the records where the column is `NULL`. The open tab narrows the list along with its search and filters, and the server takes `tab` only when it names one of the table's tabs.

## Count each tab's records

`badge_count()` shows how many records the tab keeps beside its label, whatever the table's pagination, and `badge_color` colors the badge, which is gray without it. The counts load once the list is there, one count query for each counted tab, so they never keep the list waiting. They count within the resource's query scope, so a user sees the counts of the records they may see. A resource that [soft-deletes](../resources/soft-deletes.md) its records leaves the trashed ones out of the counts.

## Keep records by a condition

`constraint` keeps the records whose column is as an `Is` says: `Null`, `NotNull`, `Above`, `AtLeast`, `Below` or `AtMost` a value, or `OneOf` several. A record has to meet every `filter` and `constraint` that its tab sets:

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

For a condition that no column holds, such as one on the time of the request, `query("late")` keeps the records that the resource's method marked `#[tab("late")]` keeps. The method receives the query and the user:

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

The panel refuses to boot when a tab names a method that the resource doesn't mark, or the resource marks one that no tab names.

## Open another tab first

The first tab is open when the URL names none. `default_tab("pending")` opens another, and a name that no tab has stops the panel's boot:

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Order>) -> Table<Order> {
table.default_tab("pending")
# }
# fn main() {}
```

A [saved view](saved-views.md) keeps its tab with the rest of the list's query, and a user's default view opens on it.

## Test a tab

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
