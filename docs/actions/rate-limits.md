---
title: Limit how often an action runs
description: Cap how many times each user runs an action in a minute, an hour or a day, and word the toast a user sees past the limit.
type: how-to
related:
  - actions/reference
  - production/security
  - actions/confirmation
  - testing/actions
prerequisites:
  - actions
filament: Action
---

Stop an action from running more often than it should, such as resending an order confirmation to a customer, whose inbox and whose mail provider shouldn't receive ten copies.

Before you start: [Write an action](write-an-action.md) shows the action this page limits.

## Limit an action

`rate_limit(5)` lets each user run an action five times a minute, counted by the framework's rate limiter in the default cache store. `rate_limit_with` takes any `laravel::rate_limit::Limit`, such as three an hour, and `rate_limited_notification` words the toast a user sees past it:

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
            .rate_limit_with(Limit::per_hour(3))
            .rate_limited_notification(|wait| {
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

A run past the limit doesn't happen: it answers `429` with the toast. Without `rate_limited_notification`, the toast reads **Too many attempts**, with the seconds left before the next try. The closure receives the `laravel::time::ExactDuration` that remains.

`Limit::per_minute`, `Limit::per_hour` and `Limit::per_day` give their attempts back one at a time over their period. `rate_limited_notification` requires `rate_limit` or `rate_limit_with` first: a definition that sets it without a limit panics while it is built, as does one with `rate_limit(0)`.

## Know what counts as a run

Each kind of action counts its runs its own way:

- A record action and a [form action](../forms/form-actions.md) count each user's runs per record: three confirmations an hour for each order, so a member of the staff can resend for three orders, or one order three times. A [toast's run](results.md#run-an-action-from-a-toast) of the action counts together with the record's own trigger.
- A bulk action counts each user's runs, whichever records the selection holds.
- A resource action, a page action and a user menu action count each user's runs, having no record to count by.
- A download counts the request to its link, because that request is the one that runs the action.
- A Precognition request doesn't count, since it runs nothing, and neither does a run that stops for a [password confirmation](confirmation.md#ask-for-the-password-first).

The limit counts per user, so it protects your services and your customers from one user's repeated clicks. The panel's other throttles, on logins, uploads and every request, are in [Security](../production/security.md).

## See also

- How-to: [Confirm before running](confirmation.md)
- Reference: [`rate_limit`](reference.md#how-the-run-behaves)
- Concept: [Security](../production/security.md)
- Testing: [Test actions](../testing/actions.md)
