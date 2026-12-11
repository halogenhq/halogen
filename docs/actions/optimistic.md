---
title: Show the outcome at once
description: Preview an action’s row changes while its request runs, and use version checks to reject stale records.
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

Show the expected row values immediately after a click, and stop an action when its record differs from what the user reviewed.

Before you start: [Write an action](write-an-action.md) explains the record action used here.

## Patch the row at once

Return a typed `RowPatch` from `ActionDefinition::optimistic_using`. Shop's shipping action patches the order status while its request runs:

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
        definition.icon(Icon::Truck).optimistic_using(|_order: &Order| {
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

`RowPatch::set` checks each value against its column type. The row's status badge becomes **Shipped** immediately, without a trigger spinner. Match the patch to what `handle` writes so the final response agrees with the preview.

The page computes the patch for each record offering the action. The renderer waits for requests in flight, then uses an Inertia optimistic visit. A successful response supplies the saved record and result toast, including [Undo](undo.md) when configured. A refusal restores the replaced row and displays a danger toast without leaving the page.

For example, if a colleague cancelled the order before the shipping request, the policy refuses it with “Only a pending or processing order ships.” The preview is discarded. Optimistic actions also [require versions](#run-on-the-record-as-the-user-saw-it), so an authorized but stale run stops with “The order changed since you opened it.”

Patches apply to rows and cards on resource lists, relation managers and [table widgets](../dashboards-and-widgets/table-widgets.md). Edit and View headers have no row to patch. Their optimistic modal closes immediately, and the page receives the outcome with the response.

## Choose an eligible action [#know-when-a-run-cant-be-optimistic]

`optimistic` is available on definitions with `Input = ()`. Input modals must remain open until validation succeeds. Bulk actions have no single row to patch; setting this option on one panics during registration. A [queued action](queued-actions.md) reports progress instead and cannot be optimistic.

## Run on the record as the user saw it

Use `requires_version()` when the action depends on values the user reviewed. A refund, for example, must stop if someone changed the order total:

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

Record action states carry versions in rows, edit and View headers, entry suffixes and relation managers. The trigger submits that token. After locking and authorizing the record inside the transaction, the server compares it with the current version before calling `handle`.

A mismatch writes nothing and produces a danger toast using the model label, such as “The order changed since you opened it.” Version tokens use the resource's [concurrent-edit check](../resources/stale-saves.md). Requests without a token skip this comparison, and resources using `without_version_check` supply no token.

A [versioned bulk action](bulk-actions.md#run-on-the-rows-as-the-user-saw-them) checks each selected row separately.

## Troubleshooting

### The row flips back after a moment

Compare the patch with the handler's writes. If the request succeeds, a different final value means the patch predicted a value the handler did not save. A refusal also restores the row; read its toast for the cause.

### The toast says the record changed, but nobody touched it

Check hooks, queued jobs and other tabs for writes between page load and submission. The version includes model writes outside this action.

## See also

- How-to: [Let users undo](undo.md)
- How-to: [Handle concurrent edits](../resources/stale-saves.md)
- Reference: [`RowPatch` and `requires_version`](reference.md#how-the-run-behaves)
- Concept: [The life of a write](../core-concepts/writes.md)
