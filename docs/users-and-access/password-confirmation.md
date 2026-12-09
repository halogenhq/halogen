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
---

Require a recent identity confirmation before users run a sensitive action.

Before you start: define an action as described in [Write an action](../actions/write-an-action.md).

## Require a confirmation

Add `requires_password_confirmation()` to the action definition. This action requires confirmation before cancelling an open order:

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

Register it through `actions.add::<CancelOrder>()` in the order resource's `record_actions`.

`requires_confirmation()` displays the action's confirmation modal for each run. `requires_password_confirmation()` checks whether the session has a recent identity confirmation. You can use both on the same action.

Without a recent identity confirmation, the action performs no work. Browser requests go to `{panel}/confirm-password`; requests expecting JSON receive `423`. The page asks for the password, or an enabled [second factor](mfa.md) instead when the user has one.

On success, the browser returns to the originating page. A record action started from a list reopens its modal on that record, ready for the user to run again. The confirmation page uses the panel's own path even when the action originated under a tenant, and uses the login page's compact layout.

## Set the timeout

Use `Panel::password_confirmation` to replace the default three-hour timeout:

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

The span must have a positive, fixed duration. Months, years and non-positive spans panic when the panel is built.

## Account for sessions and failure limits

The session stores the user key and confirmation time. An admin's confirmation does not transfer when [impersonating a colleague](impersonation.md); the impersonated user needs their own confirmation.

The page permits 5 wrong answers a minute for one user from one IP. A separate IP bucket uses the panel's [login limit](auth-pages.md#limit-failed-logins). Success clears the user-and-IP count. Over either limit, the answer field states how long to wait.

Successful confirmation dispatches `PasswordConfirmed`. A wrong answer dispatches `PasswordConfirmationFailed` at `warn`. Both identify the user and client IP. Creating a personal access token on the [profile](profile.md#manage-ai-access) uses the same confirmation requirement.

## Test confirmation

Submit the factory user's password to the endpoint:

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

For a test of the protected action, `with_password_confirmed(&user)` supplies recent confirmation. Use `app.travel(..)` to test the timeout.

## See also

- How-to: [Confirm before running](../actions/confirmation.md)
- Reference: [`Action` and `ActionDefinition`](../actions/reference.md)
- Testing: [Test account flows](../testing/accounts.md)
