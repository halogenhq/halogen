---
title: Show the outcome at once
description: Show an action's outcome in its row before the server answers, and run actions on the record as the user saw it, never on one changed since.
type: how-to
related:
  - actions/undo
  - resources/stale-saves
  - actions/bulk-actions
  - actions/reference
prerequisites:
  - actions
  - core-concepts/writes
filament: Action
---

Let the team work down a list without waiting for the server after each click: the row shows the action's outcome as soon as the user starts it. And make sure an action runs on the record the user looked at, not on one a colleague changed in the meantime.

Before you start: [Write an action](write-an-action.md) shows the action this page makes optimistic.

## Patch the row at once

`optimistic(|record| ..)` returns a `RowPatch` of the values the row shows while the run goes out. Shop's `MarkAsShipped` shows the order as shipped as soon as the user clicks:

```rust,standalone_crate {title="src/admin/actions/mark_as_shipped.rs"}
# use app::*;
use halogen::{Action, ActionDefinition, ActionResult, Icon, RowPatch};
use laravel::auth::Access;

use crate::admin::resources::OrderResource;
use crate::models::{Order, OrderPolicy, OrderStatus, User};

#[derive(Action)]
pub struct MarkAsShipped;

impl Action<OrderResource> for MarkAsShipped {
    type Input = ();

    fn definition(
        definition: ActionDefinition<Order, ()>,
    ) -> ActionDefinition<Order, ()> {
        definition.icon(Icon::Truck).optimistic(|_order: &Order| {
            RowPatch::new().set(Order::status, OrderStatus::Shipped)
        })
    }

    async fn authorize(user: &User, order: &Order) -> laravel::Result<Access> {
        Ok(OrderPolicy::ship(user, order))
    }

    async fn handle(
        order: &mut Order,
        _user: &User,
        _input: (),
    ) -> laravel::Result<ActionResult> {
        order
            .update()
            .status(OrderStatus::Shipped)
            .shipped_at(laravel::now())
            .await?;
        Ok(ActionResult::success(format!(
            "Order #{} shipped.",
            order.number
        )))
    }
}
# fn main() {}
```

`RowPatch::new().set(Order::status, OrderStatus::Shipped)` names each value by its typed column, so the compiler checks that the value fits the column, and the row receives it as the record's JSON holds it. The status badge turns to **Shipped** with its truck icon at once, and the trigger doesn't spin. The patch should say what `handle` writes, so the row doesn't change a second time when the server answers.

Each row that offers the action carries its patch, computed from its record. The run is one of Inertia's optimistic visits, which shows the patched row until the server answers and keeps the row it replaced, to put back:

- It waits, as every write does, until no other request is in flight.
- It sends the row's version, since `optimistic` turns on [`requires_version`](#run-on-the-record-as-the-user-saw-it) too, so a patch never stands in for a record another user changed meanwhile. Such a run writes nothing, and the page lands with the record as the colleague left it, under the toast "The order changed since you opened it."
- It puts the row back when the server refuses the run, and shows the refusal in a danger toast while the page stays where it is. A staff member who ships an order that a colleague cancelled a moment earlier sees the row go back as it was, and the toast "Only a pending or processing order ships."
- Once the run goes through, the page lands as the server answers it, with the action's toast and, for an [undoable](undo.md) action, its **Undo**.

The patch shows on the rows and cards of the resource's list, of a relation manager's table and of a [table widget](../dashboards-and-widgets/table-widgets.md). The headers of the edit and View pages have no row: there the modal closes at once, a refusal shows as a toast, and the page shows the outcome when the server answers.

## Know when a run can't be optimistic

Only a record action without input shows its outcome at once. `optimistic` belongs to a definition whose `Input` is `()`, since a modal with fields stays open until its input is valid. A bulk action has no single row to patch, so one that sets `optimistic` panics while it is listed, and the panel doesn't boot. A [queued](queued-actions.md) action runs after the request, so it shows its progress instead.

## Run on the record as the user saw it

A run locks the record as the database holds it, which is what most actions need. An action that approves what the user read needs the record as the user saw it, and `requires_version()` asks for that. An admin who refunds an order refunds the total they read on the screen, so a refund must stop if someone edited the total in between:

```rust,standalone_crate {title="src/admin/actions/refund_order.rs"}
# use app::*;
# use halogen::{Action, ActionResult};
# use laravel::auth::Access;
# use crate::admin::resources::OrderResource;
# use crate::models::User;
use halogen::{ActionDefinition, Color, Icon};

use crate::models::Order;

# #[derive(Action)]
# pub struct RefundOrder;
# impl Action<OrderResource> for RefundOrder {
#     type Input = ();
fn definition(definition: ActionDefinition<Order, ()>) -> ActionDefinition<Order, ()> {
    definition
        .label("Refund")
        .icon(Icon::Undo2)
        .color(Color::Danger)
        .requires_confirmation()
        .requires_version()
}
#     async fn authorize(_user: &User, _order: &Order) -> laravel::Result<Access> {
#         Ok(Access::allow())
#     }
#     async fn handle(_order: &mut Order, _user: &User, _input: ()) -> laravel::Result<ActionResult> {
#         Ok(ActionResult::none())
#     }
# }
# fn main() {}
```

Wherever the page offers such an action, in a list's row, in the header of the edit or View page, beside a View page's entry or in a relation manager's row, the action's state carries the record's version, and the run sends it back. The version is the token that keeps one save from overwriting another (see [Handle concurrent edits](../resources/stale-saves.md)).

Once the locked record is authorized inside the run's transaction, a version other than the one the page showed stops the run before `handle`. Nothing is written, and a danger toast says so in the words of the resource's model label: "The order changed since you opened it." A run that sends no version, such as a script's, goes unchecked, as a save without its version does. A resource that turns the check off with `without_version_check` has no token, so its actions all run unchecked.

A [bulk action](bulk-actions.md#run-on-the-rows-as-the-user-saw-them) that requires versions checks each selected row the same way.

## Troubleshooting

### The row flips back after a moment

The patch and `handle` disagree: the server's answer replaced the patched row with what `handle` wrote. Make the patch set the values `handle` writes.

### The toast says the record changed, but nobody touched it

Something wrote the record between the page's load and the run: a hook, a job, or another action of the same user in another tab. The version counts every write through the model.

## See also

- How-to: [Let users undo](undo.md)
- How-to: [Handle concurrent edits](../resources/stale-saves.md)
- Reference: [`RowPatch` and `requires_version`](reference.md#how-the-run-behaves)
- Concept: [The life of a write](../core-concepts/writes.md)
