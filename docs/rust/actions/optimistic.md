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
  - concepts/writes
filament: Action
---

Show an order's expected status while its shipping request runs. Use an [authorized record action](write-an-action.md) whose handler and optimistic patch describe the same write.

## Patch the row at once

Return a `RowPatch` from `ActionDefinition::optimistic_with`:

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
        definition.icon(Icon::Truck).optimistic_with(|_order: &Order| {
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

`RowPatch::set` checks the value against the typed column. The page computes the patch for each offered record. The renderer applies it during an Inertia optimistic visit, then replaces it with the server response. A refused run restores the row and reports the refusal.

Lists, relation managers and table widgets can patch their rows or cards. Edit and View headers have no row to patch; their modal closes and their response supplies the outcome. Match the patch to the handler so success doesn't visibly replace a prediction with a different value.

## Choose an eligible action [#know-when-a-run-cant-be-optimistic]

Optimistic definitions require `Input = ()`. An input modal must wait for validation. Bulk actions have no single patch target, and queued actions report progress separately. Invalid combinations panic during registration.

## Run on the record as the user saw it

Require a version when an operation depends on the values the user reviewed:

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

Optimistic runs enable this check themselves. The trigger submits the record's version; after locking and authorization, the server compares it before calling the handler. A stale order produces **The order changed since you opened it.** and writes nothing.

The token comes from the resource's [concurrent-edit protection](../resources/stale-saves.md). Requests without a token skip this comparison, and a resource using `without_version_check` supplies none. Bulk version checks compare individual selected rows.

## Troubleshooting

### The row returns to its earlier value

Read the result toast first. A refusal restores the preview. If the action succeeded, compare the patch with the handler and model hooks: the final response shows the saved value.

### A record changed without another browser open

Check jobs, hooks and external model updates. The version check covers writes beyond the action's own endpoint.

## See also

- How-to: [Let users undo](undo.md)
- How-to: [Act on many records](bulk-actions.md)
- Reference: [Action definitions and results](reference.md)
- Explanation: [The life of a write](../concepts/writes.md)
