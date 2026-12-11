---
title: Limit how often an action runs
description: Limit action attempts per user, choose a period, and customize the toast shown when the limit is reached.
type: how-to
related:
  - actions/reference
  - concepts/security
  - actions/confirmation
  - testing/actions
prerequisites:
  - actions
filament: Action
---

Cap repeated action attempts, such as resending an order confirmation. Define the [action](write-an-action.md) first, then choose the period and the scope that protect its work.

## Limit an action

Pass the framework's `Limit` value to `ActionDefinition::rate_limit`:

```rust,standalone_crate {title="src/admin/actions/resend_confirmation.rs"}
# use app::*;
use halogen::{Action, ActionDefinition, ActionResult, Icon, Notification, Status};
use laravel::auth::Access;
use laravel::mail::{self, Message};
use laravel::rate_limit::Limit;

use crate::admin::resources::OrderResource;
use crate::models::{Customer, Order, User};

#[derive(Action)]
pub struct ResendConfirmation;

impl Action<OrderResource> for ResendConfirmation {
    type Input = ();

    fn definition(
        definition: ActionDefinition<Order, ()>,
    ) -> ActionDefinition<Order, ()> {
        definition
            .label("Resend confirmation")
            .icon(Icon::MailCheck)
            .rate_limit(Limit::per_hour(3))
            .rate_limited_notification_with(|wait| {
                Notification::new("Three confirmations an hour")
                    .body(format!(
                        "Resend this one in {} minutes.",
                        wait.as_millis().div_ceil(60_000)
                    ))
                    .status(Status::Warning)
            })
    }

    async fn authorize(_user: &User, _order: &Order) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(
        order: &mut Order,
        _user: &User,
        _input: (),
    ) -> laravel::Result<ActionResult> {
        let customer = Customer::query()
            .filter(Customer::id.eq(order.customer_id))
            .first()
            .await?;
        let Some(customer) = customer else {
            return Ok(ActionResult::danger(
                "This order has no customer to write to.",
            ));
        };
        let message = Message::new()
            .subject(format!("Your order #{}", order.number))
            .text(format!(
                "We have your order #{} for ${}.",
                order.number, order.total
            ));
        mail::to(customer.email.as_str()).queue(message).await?;
        Ok(ActionResult::success(format!(
            "Confirmation sent to {}.",
            customer.email
        )))
    }
}
# fn main() {}
```

This declaration permits three attempts per hour for each user and order. A fourth returns `429` without calling the handler. `Limit::per_minute`, `per_hour` and `per_day` include the period in the value.

`rate_limited_notification_with` receives the remaining `ExactDuration` and returns a notification. Without that callback, the panel shows **Too many attempts** and the seconds to wait. Set the limit before configuring its notification; reversing those calls panics during definition building.

## Count attempts in the right scope [#know-what-counts-as-a-run]

| Kind | Counter for each user |
|---|---|
| Record or form action | Action and record |
| Bulk action | Action across selections |
| Resource, page or user menu action | Action |

An order-specific limit allows another order its own attempts. Toast buttons share the same record action counter as row and header triggers. The limiter uses the default application cache and replenishes attempts over the configured period.

A download counts when following the link executes its handler. Precognition doesn't consume action attempts. A request stopped for password confirmation consumes none either. Apply separate application limits when an external service requires a global budget across all users.

## Test the refusal

Exercise the endpoint repeatedly as one user and assert the throttled response and notification. Also check another user or record when isolation of counters matters. [Test actions](../testing/actions.md) describes the action request helpers.

## See also

- How-to: [Confirm before running](confirmation.md)
- How-to: [Run long actions in the background](queued-actions.md)
- Reference: [Action definitions and results](reference.md)
- Explanation: [Security boundaries](../concepts/security.md)
