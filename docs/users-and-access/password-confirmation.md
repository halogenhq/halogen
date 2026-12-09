---
title: Ask for the password again
description: Make a sensitive action run only for a user who confirmed it's them recently, with their password or their second factor.
type: how-to
related:
  - actions/confirmation
  - actions/reference
  - users-and-access/mfa
  - testing/accounts
prerequisites:
  - actions/write-an-action
filament: requiresConfirmation
---

Ask a logged-in user to confirm it's them before an action whose damage would be hard to undo, such as cancelling a paid order.

![The confirm page: Confirm it's you, Enter your password to go on, a password input and Confirm](/previews/users-and-access/password-confirmation.png)

Before you start: the action is a type of yours, as [Write an action](../actions/write-an-action.md) shows.

## Require a confirmation

`requires_password_confirmation()` on an action's definition makes it run only for a user who confirmed it's them within the panel's timeout. Cancelling a paid order refunds the customer, so Shop asks first:

```rust,standalone_crate {title="src/admin/actions/cancel_order.rs"}
# use app::*;
use halogen::{Action, ActionDefinition, ActionResult, Color, Icon};
use laravel::auth::Access;

use crate::admin::resources::OrderResource;
use crate::models::{Order, OrderStatus, User};

/// Cancels an open order, which refunds the customer.
#[derive(Action)]
pub struct CancelOrder;

impl Action<OrderResource> for CancelOrder {
    type Input = ();

    fn definition(definition: ActionDefinition<Order, ()>) -> ActionDefinition<Order, ()> {
        definition
            .icon(Icon::CircleX)
            .color(Color::Danger)
            .requires_confirmation()
            .modal_description("The customer is refunded in full.")
            .requires_password_confirmation()
    }

    async fn authorize(user: &User, order: &Order) -> laravel::Result<Access> {
        Ok(match user.is_admin() && order.status.is_open() {
            true => Access::allow(),
            false => Access::deny("Only an admin cancels an open order."),
        })
    }

    async fn handle(order: &mut Order, _user: &User, _input: ()) -> laravel::Result<ActionResult> {
        order.update().status(OrderStatus::Cancelled).await?;
        Ok(ActionResult::success(format!("Order #{} cancelled.", order.number)))
    }
}
# fn main() {}
```

`requires_confirmation()` asks "are you sure?" in a modal, every time. `requires_password_confirmation()` asks who the user is, once per timeout. The two answer different questions, and an action can ask both.

## What the user sees

A run without a recent confirmation runs nothing. The browser goes to the confirm page, `{panel}/confirm-password`, which asks:

- for the user's password, "Enter your password to go on.";
- or, for a user with a [second factor](mfa.md) on, for a code or a passkey of that factor instead.

Once it passes, the user returns to the page the run came from. For a record action run from the list, its modal opens again on its record, and the user runs it. A request that expects JSON gets `423` instead of the page.

The confirm page answers under the panel's own path, even from a page under a tenant, and is a simple page, as wide as the login.

## Set the timeout

A confirmation lasts three hours, as Laravel's `auth.password_timeout`, unless `password_confirmation` sets another:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::Panel;
use laravel::time::ToSpan;

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel).password_confirmation(15.minutes())
}
# fn main() {}
```

A span that isn't positive, or that counts months or years, whose length varies, panics as the panel is built, with "the password confirmation's timeout … isn't positive" or "… has no fixed length", naming the span.

## What's kept and checked

- The session keeps when the user confirmed, and for which user. An admin [acting as another user](impersonation.md) brings no confirmation of their own along, and the other user's account has none until it confirms.
- Nothing else is stored.
- The page allows 5 wrong answers a minute for a user from one IP address, and the panel's [login limit](auth-pages.md#limit-failed-logins) for the address.
- A right answer dispatches `PasswordConfirmed`, a wrong one `PasswordConfirmationFailed` at `warn`, each with the user's key and the client's address.

Creating a personal access token for AI clients on the [profile](profile.md#manage-ai-access) asks for the same confirmation.

## Test it

`with_password_confirmed(&user)` sends a request whose session confirmed the user at the current time. `app.travel(..)` moves past the timeout:

```rust,no_run,test_harness {title="tests/orders.rs"}
# use halogen::{Action, ActionDefinition, ActionResult};
# use laravel::auth::Access;
# #[derive(Action)]
# pub struct CancelOrder;
# impl Action<OrderResource> for CancelOrder {
#     type Input = ();
#     fn definition(definition: ActionDefinition<Order, ()>) -> ActionDefinition<Order, ()> {
#         definition.requires_password_confirmation()
#     }
#     async fn authorize(_: &User, _: &Order) -> laravel::Result<Access> {
#         Ok(Access::allow())
#     }
#     async fn handle(order: &mut Order, _: &User, _: ()) -> laravel::Result<ActionResult> {
#         order.update().status(OrderStatus::Cancelled).await?;
#         Ok(ActionResult::none())
#     }
# }
use app::admin::resources::OrderResource;
use app::models::{Order, OrderStatus, User};
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn cancelling_an_order_asks_who_you_are(app: Application) -> laravel::Result<()> {
    let olivia = User::factory().create().await?;
    let order = Order::factory().create().await?;

    app.halogen()
        .call_action::<OrderResource, CancelOrder>(&order.number, ())
        .acting_as(&olivia)
        .header("x-inertia", "true")
        .await
        .assert_redirect_to("/admin/confirm-password");

    app.halogen()
        .call_action::<OrderResource, CancelOrder>(&order.number, ())
        .acting_as(&olivia)
        .with_password_confirmed(&olivia)
        .header("x-inertia", "true")
        .await
        .assert_redirect();
    assert_eq!(Order::find_or_fail(order.id).await?.status, OrderStatus::Cancelled);
    Ok(())
}
```

## See also

- How-to: [Confirm before running](../actions/confirmation.md)
- Reference: [`Action` and `ActionDefinition`](../actions/reference.md)
- How-to: [Multi-factor authentication](mfa.md)
- Testing: [Test account flows](../testing/accounts.md)
