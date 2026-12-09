---
title: Ship orders with an action
description: Write Shop's Mark as shipped as a typed action with a policy check, an instant outcome and a toast, then ship a selection.
type: tutorial
related:
  - actions/write-an-action
  - actions/optimistic
  - actions/bulk-actions
  - actions/placing-actions
  - tutorial/view-page
prerequisites:
  - tutorial/relations
---

This chapter adds the button the team presses most. **Mark as shipped** on an open order's row hands it to the carrier: the row shows the order shipped at once, the server writes it, and a toast confirms it. The same action runs on a selection of orders, shipping the open ones and skipping the rest. An order that has left the warehouse offers no button, and the server refuses to ship it again.

## Before you start

You finished [Add categories, customers and orders](relations.md): the orders list has its status tabs, and the team edits orders through their form.

## Only an open order ships

Who may ship an order is a rule of the orders' policy, beside the others. An order ships while it's pending or processing, whoever presses the button. Replace the `OrderPolicy` block with the following, keeping the model, status enum and factory. Its imports are already in the file:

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

A policy may hold any methods beside the four a resource needs. This one takes the order, so the answer can differ from row to row.

## A row ships its order

An action is a type. Its `definition` shapes the button, `authorize` decides whether the user may run it on a record, and `handle` does the work and returns what the user sees. Create a module for the panel's actions, declared with `pub mod actions;` in `src/admin/mod.rs`, and write the action:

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

- `Action<OrderResource>` ties the action to the orders' resource, so `handle` receives an `Order` and the compiler refuses to list it on any other resource.
- `type Input = ()` means the action asks for nothing, so the button runs it with no modal. An action that needs input declares a struct there, and its modal asks for each field.
- `optimistic` gives the row the patch's values as soon as the button is pressed. The badge turns to Shipped before the server answers, and if the server refuses, the row goes back to what it was and a toast says why.
- `authorize` returns the policy's answer. A delivered or cancelled order gets no button at all.
- `handle` writes through the model, so the model's events run, and returns a success toast.

Export it from `src/admin/actions/mod.rs` with `mod mark_as_shipped;` and `pub use mark_as_shipped::MarkAsShipped;`. Then list it in the orders' resource, in a `record_actions` function. The row keeps Mark as shipped in view and folds Edit and Delete into a menu:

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

Open **Orders**, on the **Pending** tab. Each row has **Mark as shipped**. Press it on the first order, the newest: its badge turns to Shipped at once, and a toast confirms it with the order's number, "Order #10320 shipped." The Pending count drops by one, and the order sits under **Shipped**, where its row has no Mark as shipped. Open the menu at the end of a row to find Edit and Delete.

Log in as `staff@example.com`: Sam ships orders too, since `ship` asks only about the order. The menu holds Edit alone, since `delete` refuses Sam.

## A selection ships at once

At the end of the day, the packer marks a whole batch as shipped. A bulk action runs on each selected record, one at a time, and implements `BulkAction` where a record action implements `Action`. Its `handle` returns nothing for its record, since the panel sums up the run in one toast. Add it to the same file, sharing `ship`:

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

Export it beside the first, `pub use mark_as_shipped::{MarkAsShipped, MarkSelectedAsShipped};`, and list it in the resource's `toolbar_actions`, the actions of the selection bar. Listing a resource's bulk actions replaces the default ones, so list the bulk delete too:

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

On the **All** tab, tick a pending order and a delivered one. The selection bar shows the count with **Mark as shipped** and **Delete**. Press **Mark as shipped**. The panel asks `authorize` for each record, ships the pending order, skips the delivered one, and sums up the run in a warning toast: "Mark as shipped: done for 1, skipped 1.", with the skipped order and the policy's reason in its body. The selection clears, since the definition asks for it.

## What you built

- A `ship` rule in the orders' policy that allows open orders alone, with a reason for the others.
- `MarkAsShipped`, a typed record action that shows its outcome at once and confirms it in a toast.
- `MarkSelectedAsShipped`, a bulk action that ships the open orders of a selection and reports the rest.
- The order rows' actions: Mark as shipped in view, Edit and Delete in a menu.

[Write an action](../actions/write-an-action.md) covers modals with input, confirmations and the other results an action may return.

## Next

[Show an order](view-page.md) gives each order a page that reads it, with what the customer bought.
