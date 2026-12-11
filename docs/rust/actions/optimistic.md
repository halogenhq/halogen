---
title: Show the outcome at once
description: Show an action's write in its rows while the request runs, for one record or a selection, and reject runs on stale records.
type: how-to
related:
  - actions/undo
  - actions/bulk-actions
  - resources/stale-saves
  - actions/reference
prerequisites:
  - actions
  - concepts/writes
filament: Action
---

Show an order as shipped in its row while the shipping request runs, and every selected order as shipped while a bulk run writes them. Start with an [authorized record action](write-an-action.md) or [bulk action](bulk-actions.md) whose patch and handler describe the same write.

## Patch the row at once

Pass a `RowPatch` to `ActionDefinition::optimistic`:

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
        definition
            .icon(Icon::Truck)
            .optimistic(RowPatch::new().set(Order::status, OrderStatus::Shipped))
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

`RowPatch::set` checks each value against its typed column. The patch is the same for every order, so the action's schema carries it once. The renderer applies it to the row during an Inertia optimistic visit, then replaces it with the server's answer. A refused run puts the row back and shows the refusal's toast.

Lists, relation managers and table widgets patch their rows. Edit and View headers have no row to patch: their modal closes and the answer shows the outcome. Match the patch to the handler, so that a successful run doesn't replace the prediction with a different value.

## Patch the selected rows

A bulk action takes the same setter:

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

Each selected row on the page whose record allows the action shows the patch. A delivered order, which the policy refuses, keeps its status, as it does in the result. A selection of every matching record patches the rows the page holds. The server's answer replaces the prediction: a record that the run skipped shows its stored values again, and the result toast counts it.

## Patch from the record

Return a `RowPatch` from `ActionDefinition::optimistic_with` when the outcome depends on the record, such as a flag that the action turns over:

```rust,standalone_crate {title="src/admin/actions/toggle_featured.rs"}
# use app::*;
use halogen::{Action, ActionDefinition, ActionResult, Icon, RowPatch};
use laravel::auth::Access;

use crate::admin::resources::ProductResource;
use crate::models::{Product, ProductPolicy, User};

#[derive(Action)]
pub struct ToggleFeatured;

impl Action<ProductResource> for ToggleFeatured {
    type Input = ();

    fn definition(
        definition: ActionDefinition<Product, ()>,
    ) -> ActionDefinition<Product, ()> {
        definition.icon(Icon::Star).optimistic_with(|product: &Product| {
            RowPatch::new().set(Product::featured, !product.featured)
        })
    }

    async fn authorize(user: &User, product: &Product) -> laravel::Result<Access> {
        Ok(ProductPolicy::update(user, product))
    }

    async fn handle(
        product: &mut Product,
        _user: &User,
        _input: (),
    ) -> laravel::Result<ActionResult> {
        let featured = !product.featured;
        product.update().featured(featured).await?;
        Ok(ActionResult::none())
    }
}
# fn main() {}
```

The page computes the patch for each record it offers the action on, from the record as the row shows it. Only a record action has one record to read, and the run requires the row's version, as the [next section](#run-on-the-record-as-the-user-saw-it) describes. The two setters replace each other: the last one called decides.

## Choose an eligible action [#know-when-a-run-cant-be-optimistic]

Both setters exist only on `ActionDefinition<M, ()>`, the definition of an action without input: an input modal waits for its validation, so it can't close as the run starts. Registration rejects the other combinations with a panic:

| Action | Message |
|---|---|
| A bulk action or an action on no record with `optimistic_with` | ``the action `mark-selected-as-shipped` has no one record for `fill_with`, `content`, `modal_heading_with`, `modal_description_with`, `extra_footer_action`, `label_with`, `icon_with`, `color_with`, `badge_with`, `optimistic_with` or `access_selected_records`: only a record action has one`` |
| A queued action | ``the action `mark-selected-as-shipped` runs on the queue, after the request: it can't download a file, show its outcome at once or offer an undo`` |
| A resource's or a user menu's action on no record | ``the action `sync-catalog` runs on no record, so it has no row to show its outcome in at once`` |
| A form action | ``the form action `use-customer-country` has no modal of its own: it runs on the form's state, with a confirmation at most`` |

A queued run reports its progress apart from the request, so its rows wait for the job instead.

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

The trigger submits the record's version; after locking and authorization, the server compares it before calling the handler. A stale order produces **The order changed since you opened it.** and writes nothing.

`optimistic_with` turns this check on, since its patch reads the row and must not stand for a record that someone else changed. `optimistic` leaves it off, since its patch reads nothing: add `requires_version()` beside it when the decision depends on what the row showed. A bulk version check compares each selected row.

The token comes from the resource's [concurrent-edit protection](../resources/stale-saves.md). Requests without a token skip the comparison, and a resource using `without_version_check` supplies none.

## Troubleshooting

### The row returns to its earlier value

Read the result toast first. A refusal restores the rows. If the action succeeded, compare the patch with the handler and the model's hooks: the server's answer shows the saved value.

### A selected row doesn't change

The row's record doesn't allow the bulk action, so the patch leaves it as the run will. Check the action's `authorize` for that record.

### A record changed without another browser open

Check jobs, hooks and external model updates. The version check covers writes beyond the action's own endpoint.

## See also

- How-to: [Let users undo](undo.md)
- How-to: [Act on many records](bulk-actions.md)
- Reference: [Action definitions and results](reference.md)
- Explanation: [The life of a write](../concepts/writes.md)
