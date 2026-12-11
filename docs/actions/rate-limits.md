---
title: Limit how often an action runs
description: Limit action attempts per user, choose a period, and customize the toast shown when the limit is reached.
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

Limit repeated action runs to protect customers and services from tasks such as sending an order confirmation too often.

Before you start: define the action with [Write an action](write-an-action.md).

## Limit an action

`ActionDefinition::rate_limit` takes a `laravel::rate_limit::Limit`, the framework's own limit type, so the period is part of the value: `Limit::per_minute(5)` permits five attempts a minute for each user within the action's scope, and `Limit::per_hour` and `Limit::per_day` choose a longer period:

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
            .rate_limited_notification_using(|wait| {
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

The example permits three confirmation attempts per hour for each user and order. A fourth attempt on that order returns `429` and does not call `handle`.

`rate_limited_notification_using` receives the remaining `laravel::time::ExactDuration` and builds the refusal toast. Without it, the title is **Too many attempts** and the message gives the seconds to wait. The notification belongs to a limit, so call `rate_limit` first; the other order panics while the definition is built.

Each `Limit` replenishes its attempts one at a time over its period, and the limiter uses the application's default cache store.

## Count attempts in the right scope [#know-what-counts-as-a-run]

| Action kind | Scope for each user's attempts |
|---|---|
| Record or [form action](../forms/form-actions.md) | The action and record |
| Bulk action | The action, across selections |
| Resource, page or user menu action | The action |

A per-order limit lets a user send three confirmations for one order and three for another. A [toast button](results.md#run-an-action-from-a-toast) shares the record action's counter with its other triggers.

A download counts when the browser follows its download link, where `handle` runs. Precognition requests do not count. A request stopped for [password confirmation](confirmation.md#ask-for-the-password-first) also consumes no attempt.

These limits apply per user. [Security](../production/security.md) describes the panel's request, login and upload throttles.

## See also

- How-to: [Confirm before running](confirmation.md)
- Reference: [`rate_limit`](reference.md#how-the-run-behaves)
- Concept: [Security](../production/security.md)
- Testing: [Test actions](../testing/actions.md)
