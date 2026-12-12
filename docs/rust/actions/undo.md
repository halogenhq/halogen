---
title: Let users undo
description: Restore an action’s changed form fields from its toast, or offer another authorized action that reverses the work.
type: how-to
related:
  - actions/optimistic
  - actions/results
  - resources/soft-deletes
  - testing/actions
prerequisites:
  - actions
  - concepts/writes
filament: Action
---

Offer a reversal after a completed action, either by restoring the form fields it changed or by running another action. Start with an [authorized action](write-an-action.md) and decide which changes can safely be reversed.

## Make the run undoable

Add `undoable` to the action definition:

```rust,standalone_crate {title="src/admin/actions/mark_as_shipped.rs"}
# use app::*;
use halogen::{Action, ActionDefinition, BulkAction, Icon, RowPatch};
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
            .optimistic(RowPatch::new().set(Order::status, OrderStatus::Shipped))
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

The result toast gains **Undo** after its other buttons. If the action returns no toast, the panel supplies **Done.** The offer covers the changed form fields that the user can still update. With [`optimistic`](optimistic.md#patch-the-selected-rows) beside it, the selected rows show the orders shipped before the server answers, and the Undo puts them back.

The same action on a [relation manager](../resources/relation-managers.md)'s rows or toolbar, such as a customer's Orders tab, offers the same Undo. The orders' own resource holds the offer under its slug, reads the earlier values of its form's fields and puts them back through its update path, as it does for a run from the orders list.

## Understand which values are restored [#know-what-an-undo-puts-back]

The panel's listeners collect the changes of `ActionRan` and `BulkActionRan`. They keep each record's earlier form values on the server, with the version that the run left. A run from a relation manager reports the related resource's form fields and its version, so the undo compares what that resource's edit page compares. A bulk Undo holds the records that the run changed, never the ones it skipped. The offer belongs to the user who ran the action and expires after ten minutes.

Files, masked secrets, columns outside the form and related records aren't restored. Closing the toast forgets the offer on the server. Use an explicit reversal when the operation includes stock adjustments or external side effects.

## Restore the changed fields [#what-the-undo-does]

Undo uses its offer once and restores the fields through the resource's update path in one transaction. Update policies, field access, validation, hooks and write events apply.

| Situation | Result |
|---|---|
| Another user's, an expired or a used offer | `404` |
| A record whose version changed since the run | Record kept |
| A record whose update policy refuses | Record kept |
| Every record restored | **Undone.** |
| Some records restored | A warning that counts the changed and the refused records |
| Nothing restored | **Nothing undone.** |

The rows change back on the server's answer, since only the server holds the earlier values. Turning a resource's version check off with `without_version_check` removes the protection against overwriting later edits. A nested resource's Undo URL sits under its parent record, as its pages do. A relation manager whose related resource is nested offers none, since its Undo URL would name that resource without a parent record. Actions on no record and queued actions reject `undoable`.

## Undo with another action

Return `undo::<A>()` when the reversal has its own business rules:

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
            .visible_with(|order: &Order| order.status.is_open())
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
            .visible_with(|order: &Order| order.status == OrderStatus::Cancelled)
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

Register the reversal in the record actions or the record page's header actions. Its button appears only when the completed record allows that action. The reversal has no input and opens no modal or URL. Its endpoint authorizes the run again.

The automatic Undo takes precedence when an action has both.

## Restore a deleted record

A delete on a resource that [soft-deletes](../resources/soft-deletes.md) its records offers **Restore** under its toast, which stays until the user closes it, under the policy's `restore`: a user whom `restore` refuses gets the toast without it. The row's delete offers the resource's `RestoreAction`, and the bulk delete restores the selection in one transaction. A relation manager's delete of a related record, such as an order deleted from its customer's Orders tab, offers the same Restore through the related resource, under its slug.

## Test an undo

Read `undo_url()` from the resulting page and post to it as the same user. Assert on the stored values and the outcome toast. With an event fake, start it after the original action, so that the Undo's listener collects its changes. A relation manager's run reads the same way from the page that `relation_manager::<R, M>(key)` leads back to. [Test actions](../testing/actions.md) gives endpoint examples.

## See also

- How-to: [Show the outcome at once](optimistic.md)
- How-to: [Delete, trash and restore records](../resources/soft-deletes.md)
- Reference: [Action definitions and results](reference.md)
- Explanation: [The life of a write](../concepts/writes.md)
