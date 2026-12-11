---
title: Confirm before running
description: Require action confirmation or recent identity verification, show record details, and explain policy denials at the trigger.
type: how-to
related:
  - actions/modals
  - users-and-access/password-confirmation
  - actions/reference
  - ai-and-apis/mcp-tools
prerequisites:
  - actions
  - core-concepts/authorization
filament: Action
roadmap: [P55]
---

Ask users to review sensitive actions, confirm their identity and understand why an action is unavailable.

Before you start: define an action with [Write an action](write-an-action.md).

## Ask the user to confirm

Call `ActionDefinition::requires_confirmation()` to request confirmation before running an action without fields:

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

A plain confirmation contains no fields, content or footer actions. Its width defaults to `Width::Medium` and its description to “Are you sure you would like to do this?”. Explain the consequence with `modal_description`; assistive technology announces that text as the alert dialog’s message. [Modal options](modals.md#shape-the-modal) set the presentation.

Confirmations focus the submit button, except danger confirmations, which focus the heading to prevent Enter from immediately submitting. Fields already give users a review and submit step, so an action with fields does not need this option.

Built-in hard deletes name the record in the heading and the operation in the submit button, such as **Delete product** or **Delete 3 products**. [Soft deletes](../resources/soft-deletes.md) skip confirmation and offer Restore in a toast.

## Show the record before the user confirms

Put an infolist in `content` to display record details above the submit button. A static heading can accompany those details:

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

Opening the modal loads its entries and checks the same access as a run. Content without fields uses confirmation focus behavior. A lazy section in modal content panics when the definition is built. [Infolists](../infolists/index.md) describes the entry types.

When the consequence needs no record details, use a static heading and description. This variant opens without loading record-dependent content:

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

For sensitive actions such as a refund, require recent identity confirmation:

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
            .visible_using(|order: &Order| order.status != OrderStatus::Cancelled)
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

`requires_password_confirmation()` adds an identity check after action authorization and before the [rate limit](rate-limits.md) and input validation. If confirmation is missing, a browser request redirects to `/admin/confirm-password` without running the action. JSON requests receive `423 Locked`.

The confirmation page accepts a password. With [multi-factor authentication](../users-and-access/mfa.md), users can confirm with a code or passkey. It allows five incorrect answers per minute for each user and address. Successful confirmation returns the user to the originating page. A list’s record action reopens through its [modal link](linking.md), ready for review and submission.

Confirmation lasts three hours by default. Choose a different timeout with `Panel::password_confirmation(15.minutes())`. Server action kinds share this setting. Precognition skips confirmation, and [queued jobs](queued-actions.md) inherit it from the queuing request. [Ask for the password again](../users-and-access/password-confirmation.md) covers configuration and tests.

## Show what a denied user may not do

By default, a denied action is hidden. Choose an authorization presentation when users need to understand the refusal:

| Option | Presentation |
|---|---|
| `authorization_tooltip()` | Disabled trigger with the denial message as a tooltip |
| `authorization_notification()` | Trigger that shows a danger toast on click or key binding, without running |
| `authorization_message("..")` | Fallback text when the policy denial has no message |

Shop’s product policy refuses staff catalog updates with “Only an admin changes the catalog.” This Restock definition presents the reason at its trigger:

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
        .disabled_using(|product: &Product| product.status == ProductStatus::Archived)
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

Without a denial message or fallback, the trigger remains hidden. A direct attempt to run a denied, hidden or disabled action returns `403`. Resource, page and form actions accept these authorization options too.

Use `disabled` for record conditions independent of policy and `tooltip` to explain them. A disabled trigger with a tooltip remains in the tab order. Hover, tap, Enter or Space reveals its reason, which assistive technology receives as a description.

## Confirm runs that come from AI clients

Require user acceptance for destructive work submitted by an [MCP client](../ai-and-apis/mcp-server.md):

```rust,ignore {title="src/admin/actions/refund_order.rs"}
fn definition(definition: ActionDefinition<Order, ()>) -> ActionDefinition<Order, ()> {
    definition
        .label("Refund")
        .color(Color::Danger)
        .requires_password_confirmation()
        .destructive()
}
```

Deletes and actions declaring `requires_confirmation()` or `destructive()` return a confirmation form naming the operation. A retry runs only after the user accepts. Declining or cancelling ends with “cancelled by the user”.

Clients without form confirmation receive a panel confirmation-modal link. Clients supporting neither mechanism are refused. `destructive()` supplies `destructiveHint` so a client can identify the operation before invoking it. [MCP tools](../ai-and-apis/mcp-tools.md) covers the protocol.

## See also

- How-to: [Ask for the password again](../users-and-access/password-confirmation.md)
- How-to: [Let users undo](undo.md)
- Reference: [`ActionDefinition`](reference.md#confirmation-and-authorization)
- Testing: [Test authorization](../testing/authorization.md)
