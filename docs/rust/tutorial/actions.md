---
title: Ship orders with an action
description: Add a policy-checked shipping action with an optimistic status badge, then ship open orders from a selection.
type: tutorial
related:
  - actions/write-an-action
  - actions/optimistic
  - actions/bulk-actions
  - actions/placing-actions
  - tutorial/view-page
prerequisites:
  - tutorial/customers
---

Add **Mark as shipped** to open orders. Pressing it changes the row's status badge while the server saves the shipment and returns a toast. A second action handles a selection, shipping pending and processing orders while reporting the records it skips.

![The orders list with Mark as shipped beside open orders and a menu for other actions](../../../art/orders-light.webp)

## Before you start

Finish [Add categories, customers and orders](customers.md), ending with the seeded orders list and its status tabs.

## The policy permits shipping open orders

Keep the order model, status enum and factory. Replace `OrderPolicy` with this declaration, using the auth imports shown:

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

Run `cargo check`. `ship` permits either team role when the order is pending or processing. Other statuses receive “Only a pending or processing order ships.”

## A row can ship its order

Declare `pub mod actions;` in `src/admin/mod.rs`, then write the action:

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

Declare `mod mark_as_shipped;` and export `MarkAsShipped` in `src/admin/actions/mod.rs`. Add the following function and imports to the orders resource:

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

Open **Orders** and select **Pending**. Press **Mark as shipped** on an order. Its badge changes to **Shipped** while the request runs; a successful response confirms the order number in a toast. The refreshed tabs put the order under **Shipped** and reduce the pending count. If the request fails, the optimistic value is rolled back.

Log in as Sam and repeat with another open order. Staff can ship too. Sam's row menu offers **Edit**, while Olivia's also offers **Delete**. [Write an action](../actions/write-an-action.md) covers action input and other results.

## A selection ships its open orders

Replace the action file with the complete version below. Both action types share the `ship` function:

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
        ship(order).await?;
        Ok(ActionResult::success(format!(
            "Order #{} shipped.",
            order.number
        )))
    }
}

/// Hands every selected order that is still open to the carrier, and skips the others.
#[derive(Action)]
pub struct MarkSelectedAsShipped;

impl BulkAction<OrderResource> for MarkSelectedAsShipped {
    type Input = ();

    fn definition(definition: ActionDefinition<Order>) -> ActionDefinition<Order> {
        definition
            .label("Mark as shipped")
            .icon(Icon::Truck)
            .deselect_records_after_completion()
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

Export `MarkSelectedAsShipped` beside `MarkAsShipped`. In the orders resource, add these imports and `toolbar_actions`. Include bulk delete because declaring toolbar actions supplies the selection's action list:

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

On **All**, select one pending order and one delivered order, then choose **Mark as shipped** in the selection bar. The server authorizes each record, ships the pending order and skips the delivered one. Its warning toast reads “Mark as shipped: done for 1, skipped 1.” The body identifies the skipped order and its denial reason. The selection clears when the run completes.

## What you built

- A shipping policy that accepts pending and processing orders.
- A typed row action with an optimistic status update and success toast.
- A bulk action that reports shipped and skipped records.
- Row and selection controls for the shipping workflow.

## Next

[Show an order](view-page.md)
