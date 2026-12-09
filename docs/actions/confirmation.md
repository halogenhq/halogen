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

Ask users to review sensitive work before submitting it, confirm their identity when needed and understand why an action is unavailable.

Before you start: define an action with [Write an action](write-an-action.md).

## Ask the user to confirm

Use `ActionDefinition::requires_confirmation()` to put a dialog before an action without input fields:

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

A plain confirmation has no fields, content or footer actions. It defaults to `Width::Medium` and the description “Are you sure you would like to do this?”. Set `modal_description` to explain the consequence; assistive technology announces it as the alert dialog's message. The [modal options](modals.md#shape-the-modal) control its presentation.

A confirmation focuses the submit button. A danger confirmation focuses the heading so Enter cannot immediately submit it. An action with fields already has a review and submit step and does not need this option.

Built-in hard deletes identify the record in the heading and name the submit button, such as **Delete product** or **Delete 3 products**. [Soft deletes](../resources/soft-deletes.md) run without confirmation and offer Restore in their toast.

## Show the record before the user confirms

Add `content` to show an infolist above the submit button:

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
        .modal_heading_with(|order: &Order| format!("Cancel order #{}?", order.number))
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

The modal loads these entries when it opens and checks access as the run does. Content without fields follows confirmation focus behavior. A lazy section in this infolist panics while building the definition. See [Infolists](../infolists/index.md) for entry types.

## Ask for the password first

Require recent identity confirmation for actions such as refunds:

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
            .visible(|order: &Order| order.status != OrderStatus::Cancelled)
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

`requires_password_confirmation()` supplements the policy check. After authorizing the action, the endpoint checks confirmation before applying its [rate limit](rate-limits.md) or validating input. An unconfirmed browser request goes to `/admin/confirm-password` without running the action. A request expecting JSON receives `423 Locked`.

The confirmation page accepts the user's password, or a code or passkey when [multi-factor authentication](../users-and-access/mfa.md) is enabled. It permits five incorrect answers per minute for each user and address. After confirmation, the user returns to the originating page. A record action from the list reopens through its [modal link](linking.md) for review and submission.

Confirmation lasts three hours by default. Set another timeout with `Panel::password_confirmation(15.minutes())`. Server action kinds share this option. Precognition skips confirmation, and [queued jobs](queued-actions.md) inherit the confirmation from the queuing request. [Ask for the password again](../users-and-access/password-confirmation.md) covers setup and tests.

## Show what a denied user may not do

Denied actions are hidden by default. To explain the refusal in place, choose an authorization presentation:

| Option | Presentation |
|---|---|
| `authorization_tooltip()` | Disabled trigger with the denial message as a tooltip |
| `authorization_notification()` | Trigger that shows a danger toast on click or key binding, without running |
| `authorization_message("..")` | Fallback text when the policy denial has no message |

Shop's product policy denies catalog updates to staff with “Only an admin changes the catalog.” Show that reason on Restock:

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
        .disabled(|product: &Product| product.status == ProductStatus::Archived)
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

Without a denial message or fallback, the action stays hidden. A request that attempts a denied, hidden or disabled action returns `403`. Resource, page and form actions support the same authorization options.

Use `disabled` for a record condition independent of policy denial and `tooltip` for its reason. A disabled trigger with a tooltip stays in the tab order. Hover, tap, Enter or Space reveals the reason, which assistive technology receives as its description.

## Confirm runs that come from AI clients

Require user acceptance for destructive work through an [MCP client](../ai-and-apis/mcp-server.md):

```rust,ignore {title="src/admin/actions/refund_order.rs"}
fn definition(definition: ActionDefinition<Order, ()>) -> ActionDefinition<Order, ()> {
    definition
        .label("Refund")
        .color(Color::Danger)
        .requires_password_confirmation()
        .destructive()
}
```

Deletes and actions marked `requires_confirmation()` or `destructive()` first return a confirmation form naming the operation. The retried call runs only with the user's acceptance. Declining or cancelling ends with “cancelled by the user”.

A client without form confirmation receives a link to the panel's confirmation modal. A client supporting neither mechanism is refused. `destructive()` also supplies `destructiveHint` so the client can identify the operation before calling it. [MCP tools](../ai-and-apis/mcp-tools.md) describes this protocol.

## See also

- How-to: [Ask for the password again](../users-and-access/password-confirmation.md)
- How-to: [Let users undo](undo.md)
- Reference: [`ActionDefinition`](reference.md#confirmation-and-authorization)
- Testing: [Test authorization](../testing/authorization.md)
