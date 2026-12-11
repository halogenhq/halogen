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
  - core-concepts/writes
filament: Action
---

Offer a way to reverse a completed action from its toast, either by restoring changed fields or running a separate reversal action.

Before you start: [Write an action](write-an-action.md) introduces the action definition and result used here.

## Make the run undoable

Add `ActionDefinition::undoable()` to offer **Undo** after the run. A mistaken shipment can then be taken back from its toast:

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

The panel adds Undo after the result's notification actions. If the result has no toast, it supplies “Done.”. Undo is offered only for changed form fields on records the user may still edit. Clicking it closes the toast and patches the rows [optimistically](optimistic.md); a refusal restores the preview.

## Understand which values are restored [#know-what-an-undo-puts-back]

The panel collects `ActionRan` and `BulkActionRan` events, which describe changes to the record's form fields. It caches the earlier values and the version left by the run, read inside the write transaction. Bulk runs retain only records whose outcome is `Succeeded`. The cache entry belongs to the user who ran the action.

Columns outside the form, files, related records and masked secrets are not restored. Use a [reversal action](#undo-with-another-action) for work beyond these field changes.

Closing the toast sends `DELETE` to the undo URL and removes the cached operation. Entries expire after ten minutes if the renderer never sends that request.

## Restore the changed fields [#what-the-undo-does]

Undo posts to `/admin/orders/undo/{id}`. The endpoint consumes the cached operation once and restores records in one transaction through the resource's field update path. The policy's `update`, field authorization, validation, hooks and `RecordUpdated` event all apply.

| Condition | Result |
|---|---|
| Wrong user or resource, expired entry, or repeated request | `404` |
| Record version differs from the completed run | Keep that record's values, as for a [stale save](../resources/stale-saves.md) |
| Policy refuses the update | Keep that record's values |
| Every record restored | “Undone.” success toast |
| Some records kept | Warning counting changed and unauthorized records separately |
| All records kept | “Nothing undone.” danger toast |

For example, undoing ten shipments restores nine if a colleague cancelled the tenth afterward. A resource using `without_version_check` has no version comparison to protect subsequent edits.

Resource and relation manager record and bulk actions can offer Undo. Relation managers use the related resource's slug. [Nested resources](../resources/nested-resources.md) do not offer automatic Undo because its URL lacks the parent record. Recordless and [queued](queued-actions.md) actions cannot use `undoable()`; registration panics.

## Undo with another action

Use `ActionResult::undo::<A>()` when reversing the task requires application logic. Cancelling an order restocks its items; reopening must remove those units again:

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
            .visible_using(|order: &Order| order.status.is_open())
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
            .visible_using(|order: &Order| order.status == OrderStatus::Cancelled)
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

Register `ReopenOrder` in the resource's record actions or edit or View header actions. Its toast button uses the action's label, **Reopen**, and the toast remains until dismissed. The button appears only if the completed record permits the action under `authorize`, `visible` and `disabled`.

Clicking posts to the action's endpoint and closes the toast. The reversal must accept no input and cannot open a modal or URL; incompatible actions fail the run. An automatic `undoable()` offer takes precedence over the result's reversal.

On [soft-deleting resources](../resources/soft-deletes.md), `DeleteAction` offers `RestoreAction` this way. `DeleteBulkAction` offers Restore for the records it trashed, restoring allowed records together in one transaction under the `restore` policy.

## Test an undo

Read the offer with `undo_url()` from the page reached after the action. Post to it as the same user and assert on the records and resulting toast. If the test uses `event::fake()`, start the fake after the original run so its undo listener receives the write events. [Test actions](../testing/actions.md) includes examples.

## See also

- How-to: [Show the outcome at once](optimistic.md)
- How-to: [Delete, trash and restore records](../resources/soft-deletes.md)
- Reference: [`undoable` and `ActionResult::undo`](reference.md#how-the-run-behaves)
- Concept: [The life of a write](../core-concepts/writes.md)
