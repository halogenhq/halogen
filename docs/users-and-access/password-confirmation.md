---
title: Ask for the password again
description: Require a recent password or second-factor confirmation before a sensitive action runs.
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

Ask a logged-in user to confirm it's them before an action whose damage would be hard to undo, such as cancelling an order.

Before you start: the action is a type of yours, as [Write an action](../actions/write-an-action.md) shows.

## Require a confirmation

`requires_password_confirmation()` on an action's definition makes it run only for a user who confirmed it's them within the panel's timeout. This example asks before marking an open order as cancelled:

```rust,standalone_crate {title="src/admin/actions/cancel_order.rs"}
# use app::*;
use halogen::{Action, ActionDefinition, ActionResult, Color, Icon};
use laravel::auth::Access;

use crate::admin::resources::OrderResource;
use crate::models::{Order, OrderStatus, User};

/// Marks an open order as cancelled.
#[derive(Action)]
pub struct CancelOrder;

impl Action<OrderResource> for CancelOrder {
    type Input = ();

    fn definition(
        definition: ActionDefinition<Order, ()>,
    ) -> ActionDefinition<Order, ()> {
        definition
            .icon(Icon::CircleX)
            .color(Color::Danger)
            .requires_confirmation()
            .modal_description("The order will be marked as cancelled.")
            .requires_password_confirmation()
    }

    async fn authorize(user: &User, order: &Order) -> laravel::Result<Access> {
        Ok(match user.is_admin() && order.status.is_open() {
            true => Access::allow(),
            false => Access::deny("Only an admin cancels an open order."),
        })
    }

    async fn handle(
        order: &mut Order,
        _user: &User,
        _input: (),
    ) -> laravel::Result<ActionResult> {
        order.update().status(OrderStatus::Cancelled).await?;
        Ok(ActionResult::success(format!(
            "Order #{} cancelled.",
            order.number
        )))
    }
}
# fn main() {}
```

Register `CancelOrder` in the order resource’s `record_actions` with `actions.add::<CancelOrder>()`.

`requires_confirmation()` asks "are you sure?" in a modal, every time. `requires_password_confirmation()` asks who the user is, once per timeout. The two answer different questions, and an action can ask both.

## What the user sees

A run without a recent confirmation runs nothing. The browser goes to the confirm page, `{panel}/confirm-password`, which asks:

- for the user's password, "Enter your password to go on.";
- or, for a user with a [second factor](mfa.md) on, for a code or a passkey of that factor instead.

Once it passes, the user returns to the page the run came from. For a record action run from the list, its modal opens again on its record, and the user runs it. A request that expects JSON gets `423` instead of the page.

The confirm page answers under the panel's own path, even from a page under a tenant, and is a simple page, as wide as the login.

## Set the timeout

A confirmation lasts three hours unless `password_confirmation` sets another:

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

Use a positive span with a fixed length, such as minutes or hours. A non-positive span, or one containing months or years, panics while the panel is built.

## What's kept and checked

- The session keeps when the user confirmed, and for which user. An admin [acting as another user](impersonation.md) brings no confirmation of their own along, and the other user's account has none until it confirms.
- Nothing else is stored.
- The page allows 5 wrong answers a minute for a user from one IP address. A separate IP bucket uses the panel's [login limit](auth-pages.md#limit-failed-logins).
- A right answer dispatches `PasswordConfirmed`, a wrong one `PasswordConfirmationFailed` at `warn`, each with the user's key and the client's address.

Creating a personal access token for AI clients on the [profile](profile.md#manage-ai-access) asks for the same confirmation.

## Test it

Test the confirmation endpoint with the password from the factory. `with_password_confirmed(&user)` supplies a recent confirmation on a test request; `app.travel(..)` can move past its timeout:

```rust,no_run,test_harness {title="tests/accounts.rs"}
use app::models::User;
use halogen::events::PasswordConfirmed;
use halogen::testing::prelude::*;
use laravel::event;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_password_confirms_the_logged_in_user(app: Application) -> laravel::Result<()> {
    let events = event::fake();
    let olivia = User::factory().create().await?;

    app.post("/admin/confirm-password")
        .acting_as(&olivia)
        .json(json!({ "password": "password" }))
        .await
        .assert_redirect_to("/admin");

    assert_security_event::<PasswordConfirmed>(&events, |event| {
        event.actor == json!(olivia.id)
    });
    Ok(())
}
```

## See also

- How-to: [Confirm before running](../actions/confirmation.md)
- Reference: [`Action` and `ActionDefinition`](../actions/reference.md)
- How-to: [Multi-factor authentication](mfa.md)
- Testing: [Test account flows](../testing/accounts.md)
