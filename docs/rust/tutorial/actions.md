---
title: Ship orders with an action
description: Add typed shipping operations with order-state authorization, an optimistic row update and per-record bulk outcomes.
type: tutorial
related:
  - actions/write-an-action
  - actions/bulk-actions
  - actions/optimistic
  - testing/actions
prerequisites:
  - tutorial/orders
---

Give the team a **Mark as shipped** operation for an open order and for a selection. The server checks each order's status, writes its shipment time and returns feedback.

![Shop's orders list, where the team opens each order's shipping action.](../../../art/orders-light.webp)

## Before you start

Finish [Connect customers, products and orders](orders.md). Keep its status enum and registered OrderResource.

## A policy decides whether an order can ship

Replace the order policy implementation, retaining the models, enum and factory in the same file:

```rust,standalone_crate {title="src/models/order.rs"}
# use app::*;
use laravel::auth::{Access, policy};

# use crate::models::Order;
use crate::models::User;

/// The whole team takes and ships orders, and only an admin deletes one.
pub struct OrderPolicy;

#[policy]
impl OrderPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        true
    }

    pub fn update(_user: &User, _order: &Order) -> bool {
        true
    }

    pub fn delete(user: &User, _order: &Order) -> Access {
        match user.is_admin() {
            true => Access::allow(),
            false => Access::deny("Only an admin deletes an order."),
        }
    }

    /// Hands an order to the carrier, once it has been paid for or packed. // [!code ++]
    pub fn ship(_user: &User, order: &Order) -> Access {
        // [!code ++]
        match order.status.is_open() {
            // [!code ++]
            true => Access::allow(),
            false => Access::deny("Only a pending or processing order ships."),
        }
    }
}
# fn main() {}
```


Both roles can ship pending or processing orders. Delivered, shipped and cancelled orders are denied with a reason. [Action authorization](../actions/write-an-action.md) explains how the operation checks that answer on the server.

## The typed action records the shipment

Create `src/admin/actions/mod.rs`, declare `mod mark_as_shipped;` and export `MarkAsShipped`. Add `pub mod actions;` to the admin module. Write the action:

```rust,standalone_crate {title="src/admin/actions/mark_as_shipped.rs"}
# use app::*;
use halogen::{Action, ActionDefinition, ActionResult, Icon, RowPatch};
use laravel::auth::Access;

use crate::admin::resources::OrderResource;
use crate::models::{Order, OrderPolicy, OrderStatus, User};

/// Hands a pending or processing order to the carrier. The row shows it shipped at once,
/// while the server writes it.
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
        ship(order).await?;
        Ok(ActionResult::success(format!(
            "Order #{} shipped.",
            order.number
        )))
    }
}

async fn ship(order: &mut Order) -> laravel::Result<()> {
    order
        .update()
        .status(OrderStatus::Shipped)
        .shipped_at(laravel::now())
        .await
}
# fn main() {}
```


The input type is `()` because this operation needs no additional form values. `authorize` calls the policy, and the handler updates through model setters. Success produces the toast **Order #10263 shipped.** for that order number.

The [optimistic](../actions/optimistic.md) patch shows the order shipped in its row while the request runs. It doesn't bypass the server: the answer replaces the row, and a refused run puts it back. The shipment time comes from the server alone.

## Open orders offer the action

Keep the existing form and table. Use the shown complete action hook on OrderResource:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
# use halogen::form::{Form, TextInput};
# use halogen::table::{Table, TextColumn};
# use crate::models::{Order, OrderPolicy};
use halogen::action::{ActionGroup, Actions, DeleteAction, EditAction};

use crate::admin::actions::MarkAsShipped;
# mod admin {
#     pub mod actions {
#         use halogen::{Action, ActionDefinition, ActionResult};
#         use laravel::auth::Access;
#         use crate::OrderResource;
#         use crate::models::{Order, OrderPolicy, User};
#         #[derive(Action)]
#         pub struct MarkAsShipped;
#         impl Action<OrderResource> for MarkAsShipped {
#             type Input = ();
#             fn definition(
#                 definition: ActionDefinition<Order, ()>,
#             ) -> ActionDefinition<Order, ()> {
#                 definition
#             }
#             async fn authorize(user: &User, order: &Order) -> laravel::Result<Access> {
#                 Ok(OrderPolicy::ship(user, order))
#             }
#             async fn handle(
#                 _order: &mut Order,
#                 _user: &User,
#                 _input: (),
#             ) -> laravel::Result<ActionResult> {
#                 Ok(ActionResult::success("Shipped."))
#             }
#         }
#     }
# }
# #[halogen::resource(model = Order, policy = OrderPolicy, record_title_attribute = Order::number)]
# impl OrderResource {
#     fn form(form: Form<Order>) -> Form<Order> {
#         form.components((TextInput::new(Order::number).required(),))
#     }
#     fn table(table: Table<Order>) -> Table<Order> {
#         table.columns((TextColumn::new(Order::number),))
#     }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions
            .add::<MarkAsShipped>()
            .group(ActionGroup::new().add::<EditAction>().add::<DeleteAction>())
    }
# }
# fn main() {}
```


Open an order's row menu and choose **Mark as shipped**. The status changes immediately, then the successful response confirms it. Visit **Shipped** to find the order there. A delivered order cannot perform the operation even when a request is sent directly.

## A selection has per-record results

Replace the action file with the complete single-record and bulk implementations:

```rust,standalone_crate {title="src/admin/actions/mark_as_shipped.rs"}
# use app::*;
use halogen::{Action, ActionDefinition, ActionResult, BulkAction, Icon, RowPatch};
use laravel::auth::Access;

use crate::admin::resources::OrderResource;
use crate::models::{Order, OrderPolicy, OrderStatus, User};

/// Hands a pending or processing order to the carrier. The row shows it shipped at once,
/// while the server writes it.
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
        ship(order).await?;
        Ok(ActionResult::success(format!(
            "Order #{} shipped.",
            order.number
        )))
    }
}

/// Hands every selected order that is still open to the carrier, and skips the others. The selected
/// rows show the orders shipped at once, while the server writes them.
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
        ship(order).await
    }
}

async fn ship(order: &mut Order) -> laravel::Result<()> {
    order
        .update()
        .status(OrderStatus::Shipped)
        .shipped_at(laravel::now())
        .await
}
# fn main() {}
```


Export `MarkSelectedAsShipped` from the actions module too. The shared helper writes the same status and shipment time for both actions, and both show the same patch at once.

Keep the existing form, table and record-action hook; add the bulk-action hook shown in this resource context:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
# use halogen::form::{Form, TextInput};
# use halogen::table::{Table, TextColumn};
# use crate::models::{Order, OrderPolicy};
use halogen::action::{BulkActions, DeleteBulkAction};

use crate::admin::actions::MarkSelectedAsShipped;
# mod admin {
#     pub mod actions {
#         use halogen::{Action, ActionDefinition, BulkAction};
#         use laravel::auth::Access;
#         use crate::OrderResource;
#         use crate::models::{Order, OrderPolicy, User};
#         #[derive(Action)]
#         pub struct MarkSelectedAsShipped;
#         impl BulkAction<OrderResource> for MarkSelectedAsShipped {
#             type Input = ();
#             fn definition(
#                 definition: ActionDefinition<Order>,
#             ) -> ActionDefinition<Order> {
#                 definition
#             }
#             async fn authorize(user: &User, order: &Order) -> laravel::Result<Access> {
#                 Ok(OrderPolicy::ship(user, order))
#             }
#             async fn handle(
#                 _order: &mut Order,
#                 _user: &User,
#                 _input: &(),
#             ) -> laravel::Result<()> {
#                 Ok(())
#             }
#         }
#     }
# }
# #[halogen::resource(model = Order, policy = OrderPolicy, record_title_attribute = Order::number)]
# impl OrderResource {
#     fn form(form: Form<Order>) -> Form<Order> {
#         form.components((TextInput::new(Order::number).required(),))
#     }
#     fn table(table: Table<Order>) -> Table<Order> {
#         table.columns((TextColumn::new(Order::number),))
#     }

    fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
        actions
            .add::<MarkSelectedAsShipped>()
            .add::<DeleteBulkAction>()
    }
# }
# fn main() {}
```


Select an open order and a delivered order. Run **Mark as shipped** on the selection. The open order's row shows it shipped at once, while the delivered one, which the policy refuses, keeps its status. The open order ships, the denied row is skipped, and the toast reports both outcomes. The completed selection clears.

Bulk authorization runs for each record rather than treating permission on one as permission on all. The [testing chapter](tests.md) checks the exact mixed-selection toast and reads back the stored order.

## What you built

- An explicit order-state shipping ability.
- A typed action with server-generated shipment time.
- Optimistic status feedback on one row and on a selection, reconciled by the response.
- A bulk action that skips denied records.

## Next

[Show an order](view-page.md)
