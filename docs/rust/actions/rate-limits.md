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

Let each user resend an order confirmation three times an hour. Put the limit on the [action](write-an-action.md) so the same counter applies wherever the team runs it.

## Limit an action

Import `laravel::rate_limit::Limit`. In `ResendConfirmation`, set `ActionDefinition::rate_limit` before building the warning notification.

::include[../../../rust/examples/shop/docs/actions/src/rate_limits.rs#actions/rate-limits/1]{meta='title="src/admin/actions/resend_confirmation.rs"'}

A fourth attempt before the allowance replenishes returns `429` without looking up the customer. An allowed run queues mail or returns a danger toast if the customer is missing. Replace the unconditional `Access::allow()` with your order policy.

Set the window with `Limit::per_minute`, `Limit::per_hour` or `Limit::per_day`. The default toast says **Too many attempts** and gives the wait in seconds. The callback receives an `ExactDuration` and rounds the wait up to whole minutes. Calling `rate_limited_notification_with` before `rate_limit` panics while building the definition.

## Count attempts in the right scope [#know-what-counts-as-a-run]

| Action | What shares one user's allowance |
|---|---|
| Record or form | The same action on the same record. |
| Bulk | All selections for that action. |
| Resource, page or user menu | All runs of that action. |

A row, header and toast button for the same order share the allowance. Another order gets its own. The limiter uses the application's default cache store and replenishes attempts over the chosen period.

An attempt counts once access is checked, whether or not its input is valid. Precognition and a request stopped for password confirmation don't use one. A download counts when the user follows the link that executes the handler. If a mail provider limits the whole account, enforce that budget separately.

## Test the refusal

Use the [action request helpers](../testing/actions.md) to repeat the request as one user on one order. Check the fourth response and its wait message. Change the order or the user and check that the first request succeeds.

## See also

- How-to: [Confirm before running](confirmation.md)
- How-to: [Run long actions in the background](queued-actions.md)
- Reference: [Action definitions and results](reference.md)
- Explanation: [Security boundaries](../concepts/security.md)
