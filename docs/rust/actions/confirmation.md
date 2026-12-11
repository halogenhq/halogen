---
title: Confirm before running
description: Require action confirmation or recent identity verification, show record details, and explain policy denials at the trigger.
type: how-to
related:
  - actions/modals
  - users-and-access/password-confirmation
  - actions/reference
  - testing/mcp
prerequisites:
  - actions
  - concepts/authorization
filament: Action
roadmap: [P55]
---

Ask the team to review a consequential action before submitting it, or require recent identity confirmation. Define an [action](write-an-action.md) with its own authorization before adding either requirement.

## Ask the user to confirm

For an action with no input fields, call `requires_confirmation`:

```rust,standalone_crate {title="src/admin/actions/cancel_order.rs" preview="A Cancel order confirmation for order 10265 with a warning icon, a line on what cancelling does, and a red Cancel the order button beside Cancel."}
# use app::*;
# use halogen::{Action, ActionResult};
# use laravel::auth::Access;
# use crate::admin::resources::OrderResource;
# use crate::models::User;
use halogen::{ActionDefinition, Color, Icon};

use crate::models::Order;

# #[derive(Action)]
# pub struct CancelOrder;
# impl Action<OrderResource> for CancelOrder {
#     type Input = ();
fn definition(definition: ActionDefinition<Order, ()>) -> ActionDefinition<Order, ()> {
    definition
        .icon(Icon::CircleX)
        .color(Color::Danger)
        .requires_confirmation()
        .modal_description(
            "The customer gets no parcel, and the order leaves the open tabs.",
        )
        .modal_submit_action_label("Cancel the order")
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

Explain the consequence in `modal_description`. A plain confirmation otherwise asks **Are you sure you would like to do this?** and uses medium width. Danger confirmations focus the heading, reducing accidental submission with Enter. Fields already provide a review and submit step.

## Show the record before the user confirms

Use `content` for a read-only infolist above the controls:

```rust,standalone_crate {title="src/admin/actions/cancel_order.rs"}
# use app::*;
# use halogen::{Action, ActionResult};
# use laravel::auth::Access;
# use crate::admin::resources::OrderResource;
# use crate::models::User;
use halogen::entries::{Infolist, TextEntry};
use halogen::{ActionDefinition, Color, Icon};

use crate::models::Order;

# #[derive(Action)]
# pub struct CancelOrder;
# impl Action<OrderResource> for CancelOrder {
#     type Input = ();
fn definition(definition: ActionDefinition<Order, ()>) -> ActionDefinition<Order, ()> {
    definition
        .icon(Icon::CircleX)
        .color(Color::Danger)
        .modal_heading("Cancel this order?")
        .content(Infolist::new().components((
            TextEntry::new(Order::total).money("USD"),
            TextEntry::new(Order::shipping_country),
            TextEntry::new(Order::notes),
        )))
        .modal_submit_action_label("Cancel the order")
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

Opening record-dependent content checks access before loading it. Lazy infolist sections are rejected in modal content. For a consequence that needs no record details, use a fixed heading:

```rust,standalone_crate {title="src/admin/actions/cancel_order.rs" preview="A Cancel this order confirmation with a warning icon, a cancellation description and a red Cancel the order button."}
# use app::*;
# use halogen::{Action, ActionResult};
# use laravel::auth::Access;
# use crate::admin::resources::OrderResource;
# use crate::models::User;
use halogen::entries::{Infolist, TextEntry};
use halogen::{ActionDefinition, Color, Icon};

use crate::models::Order;

# #[derive(Action)]
# pub struct CancelOrder;
# impl Action<OrderResource> for CancelOrder {
#     type Input = ();
fn definition(definition: ActionDefinition<Order, ()>) -> ActionDefinition<Order, ()> {
    definition
        .icon(Icon::CircleX)
        .color(Color::Danger)
        .modal_heading("Cancel this order?")
        .requires_confirmation()
        .modal_description("The customer gets no parcel; the order leaves the open tabs.")
        .modal_submit_action_label("Cancel the order")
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

## Ask for the password first

Refunds can require a recent identity check:

```rust,standalone_crate {title="src/admin/actions/refund_order.rs" preview="A Refund confirmation for order 10265 with a warning icon, the line The customer gets back what they paid, and a red Refund button."}
# use app::*;
use halogen::{Action, ActionDefinition, ActionResult, Color, Icon};
use laravel::auth::Access;

use crate::admin::resources::OrderResource;
use crate::models::{Order, OrderStatus, User};

/// Records a refund of what the customer paid, and closes the order.
#[derive(Action)]
pub struct RefundOrder;

impl Action<OrderResource> for RefundOrder {
    type Input = ();

    fn definition(
        definition: ActionDefinition<Order, ()>,
    ) -> ActionDefinition<Order, ()> {
        definition
            .label("Refund")
            .icon(Icon::Undo2)
            .color(Color::Danger)
            .requires_confirmation()
            .modal_description("The customer gets back what they paid.")
            .requires_password_confirmation()
            .visible_with(|order: &Order| order.status != OrderStatus::Cancelled)
    }

    async fn authorize(user: &User, _order: &Order) -> laravel::Result<Access> {
        Ok(match user.is_admin() {
            true => Access::allow(),
            false => Access::deny("Only an admin refunds an order."),
        })
    }

    async fn handle(
        order: &mut Order,
        _user: &User,
        _input: (),
    ) -> laravel::Result<ActionResult> {
        let note = format!("Refunded ${}.", order.total);
        order
            .update()
            .status(OrderStatus::Cancelled)
            .notes(Some(note))
            .await?;
        Ok(ActionResult::success(format!(
            "Order #{} refunded.",
            order.number
        )))
    }
}
# fn main() {}
```

`requires_password_confirmation` runs after action authorization and before rate limiting and input validation. A browser that lacks confirmation is sent through the panel's identity confirmation flow. The completed check is carried into queued work. Read [password confirmation](../users-and-access/password-confirmation.md) for its lifetime and account-method configuration.

Confirmation doesn't grant permission. The handler's authorization still decides whether this user may refund this order.

## Show what a denied user may not do

Denied actions are hidden by default. Keep the trigger with the policy's explanation when understanding the restriction helps the team:

```rust,standalone_crate {title="src/admin/actions/restock.rs"}
# use app::*;
# use halogen::{Action, ActionResult};
# use laravel::auth::Access;
# use crate::admin::resources::ProductResource;
# use crate::models::User;
use halogen::{ActionDefinition, Icon};

use crate::models::{Product, ProductStatus};

# #[derive(halogen::Input, serde::Serialize, serde::Deserialize)]
# pub struct RestockInput {
#     pub quantity: i32,
# }
# #[derive(Action)]
# pub struct Restock;
# impl Action<ProductResource> for Restock {
#     type Input = RestockInput;
fn definition(
    definition: ActionDefinition<Product, RestockInput>,
) -> ActionDefinition<Product, RestockInput> {
    definition
        .icon(Icon::PackagePlus)
        .authorization_tooltip()
        .disabled_with(|product: &Product| product.status == ProductStatus::Archived)
        .tooltip("An archived product takes no stock.")
}
#     async fn authorize(_user: &User, _product: &Product) -> laravel::Result<Access> {
#         Ok(Access::allow())
#     }
#     async fn handle(_product: &mut Product, _user: &User, _input: RestockInput) -> laravel::Result<ActionResult> {
#         Ok(ActionResult::none())
#     }
# }
# fn main() {}
```

`authorization_tooltip` shows the denial on a disabled trigger. `authorization_notification` shows it in a toast when triggered. `authorization_message` supplies fallback wording when the policy gives none. These options change presentation; the endpoint still refuses the operation.

## Confirm runs that come from AI clients

Mark destructive work for the MCP interface as well:

```rust,ignore {title="src/admin/actions/refund_order.rs"}
fn definition(definition: ActionDefinition<Order, ()>) -> ActionDefinition<Order, ()> {
    definition
        .label("Refund")
        .color(Color::Danger)
        .requires_password_confirmation()
        .destructive()
}
```

MCP confirmation binds the user and exact arguments for five minutes. A credential grant alone does not confirm an operation. [MCP tools](../../shared/mcp-tools.md) describes the client exchange; [Serve an MCP server](../integrations/mcp-server.md) owns the resource declaration.

## See also

- How-to: [Ask for input in a modal](modals.md)
- How-to: [Limit how often an action runs](rate-limits.md)
- Reference: [Action definitions and results](reference.md)
- Testing: [Test actions](../testing/actions.md)
