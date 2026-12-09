---
title: Let users undo
description: Offer an Undo under an action's toast that puts back the values the run changed, or that runs another action to reverse it.
type: how-to
related:
  - actions/optimistic
  - actions/results
  - resources/soft-deletes
  - testing/actions
prerequisites:
  - actions
  - core-concepts/writes
filament: Action
---

Let a user take back a run that went to the wrong orders, from the toast that confirms it, rather than asking them to confirm every click.

Before you start: [Write an action](write-an-action.md) shows the action this page makes undoable.

## Make the run undoable

`undoable()` puts an **Undo** under the run's toast, which writes back the values the run changed, on each record it wrote. A staff member who ships the wrong selection puts it back in one click:

```rust,standalone_crate {title="src/admin/actions/mark_as_shipped.rs"}
# use app::*;
use halogen::{Action, ActionDefinition, BulkAction, Icon};
use laravel::auth::Access;

use crate::admin::resources::OrderResource;
use crate::models::{Order, OrderPolicy, OrderStatus, User};

#[derive(Action)]
pub struct MarkSelectedAsShipped;

impl BulkAction<OrderResource> for MarkSelectedAsShipped {
    type Input = ();

    fn definition(definition: ActionDefinition<Order>) -> ActionDefinition<Order> {
        definition
            .label("Mark as shipped")
            .icon(Icon::Truck)
            .deselect_records_after_completion()
            .undoable()
    }

    async fn authorize(user: &User, order: &Order) -> laravel::Result<Access> {
        Ok(OrderPolicy::ship(user, order))
    }

    async fn handle(order: &mut Order, _user: &User, _input: &()) -> laravel::Result<()> {
        order
            .update()
            .status(OrderStatus::Shipped)
            .shipped_at(laravel::now())
            .await
    }
}
# fn main() {}
```

The toast gets **Undo** after the actions its result gives it, and the click closes the toast. A run whose result shows no toast gets the panel's "Done." to carry it. The toast offers the Undo only when the run changed a form field of a record the user may still edit. The rows change at once when the user clicks **Undo**, as an [optimistic](optimistic.md) run's do, and change back if the server refuses.

## Know what an undo puts back

The undo comes from the run's write events. Each record the run writes dispatches `ActionRan` or `BulkActionRan` with the values the run changed in the form's fields, before and after. The run also reads each record's version as it left it, inside its own transaction, so a write that commits after the run never passes for the run's own. Once the run ends, the panel keeps, for each record it wrote, the values from before and that version, in the application's cache, under an ID that works for the user who ran the action alone. A bulk run keeps the records whose outcome is `Succeeded`.

The undo covers the form's fields, since those are what the events report. A column the form doesn't show, a file, or a related record that `handle` writes beside the record stays as the run left it, and so does a secret value, such as a password hash, which the events mask. An action that writes beside its record undoes with [another action](#undo-with-another-action).

The undo lasts as long as its toast. Once the toast closes without the user picking **Undo**, the renderer forgets the undo with a `DELETE` to its URL, and an undo whose toast never told the server expires after ten minutes.

## What the Undo does

**Undo** posts to `/admin/orders/undo/{id}`, under the resource's whole slug. The endpoint:

1. finds the run's undo, once: a second undo, another user's, one through another resource's URL, a forgotten one or an expired one answers `404`;
2. writes, in one transaction, each record's values from before the run through the resource's update of those fields alone, so the policy's `update`, the fields' rules, who may write them, the resource's hooks and `RecordUpdated` apply as they do to a save;
3. keeps the values of a record whose version changed since the run, as a [stale save](../resources/stale-saves.md) writes nothing, and of a record the policy's `update` refuses the user by the time of the undo;
4. goes back with a toast: "Undone." when it put every record back, a warning when it kept some, and "Nothing undone." as a danger when it kept them all. The body counts what it kept, as in "1 order changed since and was kept.", and counts apart the orders the policy doesn't let the user change by then.

A staff member who ships ten orders while a colleague cancels one of them gets nine back, and the cancelled one stays cancelled. A resource that turns its version check off with `without_version_check` has no version to compare, so its undo writes every record back.

A resource's record and bulk actions offer an undo, and so do a relation manager's, under the related resource's slug. A [nested resource](../resources/nested-resources.md)'s runs show no **Undo**, since the undo's URL would name the resource without its parent record. An action that runs on no record has nothing to put back, so one that sets `undoable()` panics while it is listed, and so does a [queued](queued-actions.md) one.

## Undo with another action

Some runs are reversed by another action rather than by their values from before. Cancelling an order puts its items back in stock, which the order's form doesn't hold, so reopening it is an action of its own that takes them out again. `ActionResult::undo::<A>()` puts the record action `A` under the run's toast:

```rust,standalone_crate {title="src/admin/actions/cancel_order.rs"}
# use app::*;
use halogen::{Action, ActionDefinition, ActionResult, Color, Icon};
use laravel::auth::Access;

use crate::admin::resources::OrderResource;
use crate::models::{Order, OrderItem, OrderPolicy, OrderStatus, Product, User};

/// Calls off an open order and puts its items back on the shelf.
#[derive(Action)]
pub struct CancelOrder;

/// Opens a cancelled order again and takes its items off the shelf.
#[derive(Action)]
pub struct ReopenOrder;

impl Action<OrderResource> for CancelOrder {
    type Input = ();

    fn definition(
        definition: ActionDefinition<Order, ()>,
    ) -> ActionDefinition<Order, ()> {
        definition
            .icon(Icon::CircleX)
            .color(Color::Danger)
            .visible(|order: &Order| order.status.is_open())
    }

    async fn authorize(user: &User, order: &Order) -> laravel::Result<Access> {
        Ok(OrderPolicy::update(user, order).into())
    }

    async fn handle(
        order: &mut Order,
        _user: &User,
        _input: (),
    ) -> laravel::Result<ActionResult> {
        restock(order, 1).await?;
        order.update().status(OrderStatus::Cancelled).await?;
        Ok(ActionResult::success("Order cancelled.").undo::<ReopenOrder>())
    }
}

impl Action<OrderResource> for ReopenOrder {
    type Input = ();

    fn definition(
        definition: ActionDefinition<Order, ()>,
    ) -> ActionDefinition<Order, ()> {
        definition
            .label("Reopen")
            .icon(Icon::RotateCcw)
            .visible(|order: &Order| order.status == OrderStatus::Cancelled)
    }

    async fn authorize(user: &User, order: &Order) -> laravel::Result<Access> {
        Ok(OrderPolicy::update(user, order).into())
    }

    async fn handle(
        order: &mut Order,
        _user: &User,
        _input: (),
    ) -> laravel::Result<ActionResult> {
        restock(order, -1).await?;
        order.update().status(OrderStatus::Pending).await?;
        Ok(ActionResult::success("Order reopened."))
    }
}

/// Puts each item of `order` back in stock, or with `-1` takes it out.
async fn restock(order: &Order, sign: i32) -> laravel::Result<()> {
    let items = OrderItem::query()
        .filter(OrderItem::order_id.eq(order.id))
        .get()
        .await?;
    for item in items {
        let found = Product::query()
            .filter(Product::id.eq(item.product_id))
            .first()
            .await?;
        if let Some(mut product) = found {
            let stock = product.stock + sign * item.quantity;
            product.update().stock(stock).await?;
        }
    }
    Ok(())
}
# fn main() {}
```

The toast labels `A` as its trigger does, **Reopen**, then stays on screen until the user closes it, which gives them time to reach it. `A` runs as the record's own trigger runs it, through the same endpoint, under its `authorize`, `visible` and `disabled`, and closes the toast. The toast offers `A` only when the record, as the run left it, offers `A` to the user, so a user whom the policy refuses `A` sees the toast without it. A few rules hold `A` in place:

- `A` is one of the resource's record actions, or of its edit and View pages' headers, or the built-in `RestoreAction` of a resource that soft-deletes its records. The resource lists `ReopenOrder` in `record_actions`, where it shows on cancelled orders.
- A toast has no modal, so `A` collects no input, and an `A` that opens a modal or a URL fails the run.
- An `undoable()` action's own **Undo** takes the place of the one its result names.

The built-in `DeleteAction` of a resource that [soft-deletes](../resources/soft-deletes.md) its records ends this way, with `ActionResult::undo::<RestoreAction>()`, under the panel's **Restore**. Its bulk form, `DeleteBulkAction`, offers the same Restore, which restores in one transaction each record the run put in the trash and the policy's `restore` allows.

## Test an undo

In a test, `undo_url()` reads the URL that the run's **Undo** posts to from the page the run leads to. Post to it as the user who ran the action, and assert on the records and on the toast of the page it goes back to. The panel hears the write events through a listener, so a test that fakes events with `event::fake()` starts the fake after the run it undoes. [Test actions](../testing/actions.md) has the samples.

## See also

- How-to: [Show the outcome at once](optimistic.md)
- How-to: [Delete, trash and restore records](../resources/soft-deletes.md)
- Reference: [`undoable` and `ActionResult::undo`](reference.md#how-the-run-behaves)
- Concept: [The life of a write](../core-concepts/writes.md)
