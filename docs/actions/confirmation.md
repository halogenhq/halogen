---
title: Confirm before running
description: Ask the user to confirm an action, show the record before they do, require their password for sensitive work, and decide what a denied user sees.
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

Make the user confirm an action that's hard to take back, such as cancelling an order, and decide what a user whom the policy refuses sees in its place.

Before you start: [Write an action](write-an-action.md) shows the action this page adds a confirmation to.

## Ask the user to confirm

`requires_confirmation()` opens a confirmation before an action without fields runs: the action's label as the heading, a description and a button that runs it.

```rust,standalone_crate {title="src/admin/actions/cancel_order.rs"}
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

A confirmation is a modal without fields, content or footer actions. Its description reads "Are you sure you would like to do this?" unless `modal_description` sets another, and assistive technology reads it as the alert dialog's message. Its width is `Width::Medium`. Every option of [Shape the modal](modals.md#shape-the-modal) applies.

Where the focus lands decides what Enter does:

- A confirmation focuses its button, so Enter runs what the user asked for.
- A danger action's confirmation focuses its heading instead, so Enter never runs a destructive action the user hasn't read about.

An action with fields needs no `requires_confirmation()`: its modal is already the step where the user commits. The built-in deletes write their own confirmation, with a heading such as **Delete “Aria headphones”?** and a button that names what goes, **Delete product** or **Delete 3 products**. On a resource that [soft-deletes](../resources/soft-deletes.md) its records, the delete asks nothing, since its toast offers to take it back.

## Show the record before the user confirms

`content` shows the record's entries, read-only, in the modal, so the user sees what the action runs on before they commit. A modal with content and nothing to fill in puts the focus where a confirmation does.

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

The page loads the entries as the modal opens, under the same check as the run, so the modal shows the order as it stands when the user opens it. The infolist can't hold a lazy section, and one that does panics while the definition is built. [Infolists](../infolists/index.md) lists the entries.

## Ask for the password first

Some actions move money or open the shop to someone else, and a colleague's unlocked laptop shouldn't be enough to run them. `requires_password_confirmation()` runs the action only for a user who confirmed it's them recently:

```rust,standalone_crate {title="src/admin/actions/refund_order.rs"}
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

The policy decides who may run the action, and the confirmation decides only when. A run whose user hasn't confirmed within the panel's timeout runs nothing: it stops once it has found the record and authorized the action there, before the [rate limit](rate-limits.md) counts it and before the input is validated, and sends the browser to the panel's confirm page, `/admin/confirm-password`.

- The page asks for the user's password, or for a code or a passkey of their [second factor](../users-and-access/mfa.md) once they turned one on. It allows 5 wrong answers a minute for a user from an address.
- Once the user confirms, the page returns to where the run came from, and a record action run from its list opens its modal on the record again, through the [action's link](linking.md), so the user runs it on the record as it stands after the confirmation.
- A request that expects JSON, such as a script's, gets `423 Locked` instead.

The confirmation lasts three hours, as Laravel's `password.confirm` keeps one, unless the panel sets another with `Panel::password_confirmation(15.minutes())`. Every kind of action that runs on the server takes the option. A Precognition request never asks, and a [queued](queued-actions.md) run's jobs go on under the confirmation of the request that queued them. [Ask for the password again](../users-and-access/password-confirmation.md) covers the confirm page, its events and its tests.

## Show what a denied user may not do

An action hides on every record where `authorize` denies the user, so the staff never meet a **Restock** button they can't use. Two options show the action all the same, with the reason it doesn't run, and a third supplies that reason:

| Option | Shows |
|---|---|
| `authorization_tooltip()` | The action, disabled, with the denial's message as its tooltip |
| `authorization_notification()` | The action as usual. A click, or its key binding, shows the denial's message in a danger toast and runs nothing. |
| `authorization_message("..")` | The message of a denial that carries none, such as a policy's `false` |

Restock asks `ProductPolicy::update`, which denies the staff with "Only an admin changes the catalog.". With `authorization_tooltip()`, the staff see Restock disabled, and its tooltip gives that reason:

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

`disabled` disables the action on each record for which its closure returns true, and the `tooltip` gives the reason there. A disabled trigger with a tooltip stays in the tab order and runs nothing: its reason opens on hover, on a tap, or on Enter or Space, and assistive technology announces it as the trigger's description.

A denial without a message, and without an `authorization_message` to fall back on, keeps the action hidden, so no user meets a trigger that does nothing and explains nothing. A request that runs a denied, hidden or disabled action anyway answers `403`. Resource, page and form actions take the same three options.

## Confirm runs that come from AI clients

An [MCP client](../ai-and-apis/mcp-server.md) runs the panel's actions as the user it connects for. A delete, an action with `requires_confirmation()`, and an action marked `destructive()` ask that user before they run there:

```rust,ignore {title="src/admin/actions/refund_order.rs"}
fn definition(definition: ActionDefinition<Order, ()>) -> ActionDefinition<Order, ()> {
    definition
        .label("Refund")
        .color(Color::Danger)
        .requires_password_confirmation()
        .destructive()
}
```

The tool call answers first with a form that names what will change and asks one yes-or-no question, and only the retried call with the user's acceptance runs the action. A client without such forms gets a link to the panel's own confirmation modal, where the action runs. A client with neither is refused, and declining ends the call with "cancelled by the user". An action marked `destructive()` also carries the `destructiveHint` annotation, so the client knows before it asks. [MCP tools](../ai-and-apis/mcp-tools.md) lists the tools and their confirmations.

## See also

- How-to: [Ask for the password again](../users-and-access/password-confirmation.md)
- How-to: [Let users undo](undo.md), an alternative to confirming
- Reference: [`ActionDefinition`](reference.md#confirmation-and-authorization)
- Testing: [Test authorization](../testing/authorization.md)
