---
title: "Ask for the password again"
description: Require a recent identity confirmation before a sensitive action and configure how long that confirmation lasts.
type: how-to
related:
  - actions/confirmation
  - actions/reference
  - users-and-access/mfa
  - testing/accounts
prerequisites:
  - actions/write-an-action
---

Ask the user to prove identity again before a sensitive action runs. Define a [typed action](../actions/write-an-action.md) before adding the requirement.

## Protect the action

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

Register the action in the resource's record actions. `requires_confirmation()` asks for consent on each run; `requires_password_confirmation()` checks recent identity confirmation. They can be combined.

Without recent confirmation, the handler performs no work. Browser requests lead to `{panel}/confirm-password`; JSON requests receive `423`. The page asks for the password, or an enabled second factor when the user has one.

After success the browser returns to its originating page. A record action opened from a list has its modal reopened for another submit; confirmation doesn't silently execute the action. The confirmation route remains at the panel root even when the original page belongs to a tenant.

## Choose a timeout

The default is three hours. Override it with a positive, fixed duration:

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

Months, years and non-positive durations panic during construction. Confirmation stores the user key and time in the session, so an impersonator's confirmation doesn't transfer to the impersonated user.

## Handle failed answers

The page permits five wrong answers per minute for a user/IP pair and applies the shared IP login budget. Success clears the pair's count. Over the budget, the answer field reports the wait.

`PasswordConfirmed` and `PasswordConfirmationFailed` record the user and client IP. Creating a personal token uses the same requirement. Confirmation establishes identity; action authorization still decides whether the operation is allowed.

## Test the requirement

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

Use `with_password_confirmed(&user)` when testing an action after confirmation. Travel the clock to verify expiry, and assert a refused run leaves its records unchanged.


## See also

- Explanation: [Users and access](index.md)
- How-to: [Confirm an action](../actions/confirmation.md)
- Testing: [Test account flows](../testing/accounts.md)
