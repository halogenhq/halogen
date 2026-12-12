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

Cap repeated action attempts, such as resending an order's confirmation. [Write the action](write-an-action.md) first, then choose the period and the scope that protect its work.

## Limit an action

Pass Laravel for Go's `rate.Limit` to the definition's `RateLimit`:

::include[../../../go/examples/shop/docs/actions/rate-limits/admin/resend_confirmation.go#actions/rate-limits/1]{meta='title="admin/resend_confirmation.go"'}

This declaration lets each user resend each order's confirmation three times an hour. A fourth attempt answers `429` without calling `Handle`. `rate.PerMinute`, `PerHour` and `PerDay` hold their period in the value, and `rate.Per(5, 10*time.Minute)` takes any other; the [rate limiting guide](https://laravel.com/go/docs/0.x/rate-limiting) describes how the attempts come back over the period.

`RateLimitedNotificationFunc` receives how long the user waits and returns the toast. Without it, the panel shows **Too many attempts** and the seconds left, in the request's language. A `RateLimitedNotificationFunc` without a `RateLimit` fails the boot, whichever order the two calls come in:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's orders resource: its record action 1: the resend-confirmation action has a RateLimitedNotificationFunc but no rate limit to go over: set its RateLimit
```

## Count attempts in the right scope [#know-what-counts-as-a-run]

| Kind | Counter for each user |
|---|---|
| Record action | The action and the record |
| Form action | The action, and on the edit page the record |
| Bulk action | The action, across selections |
| Resource, page, dashboard or user menu action | The action |

An order's limit leaves every other order its own attempts. A toast's button that runs a record action with `RunURL` counts against the same counter as the row's and the header's triggers. The counts live in the application's default cache, so every server that shares that store shares the limit.

A download counts when the user follows its link and the link runs `Handle`, not when the modal submits. Precognition's requests count no attempt. When an external service needs one budget across every user, limit your own call to it with the [rate package](https://pkg.go.dev/go.laravel.com/rate).

## Test the refusal

Run the action several times as one user and check the `429` and its toast, then check that another user or another record still runs it when the counters must stay apart. `halogentest.CallAction` runs a record action as the browser does, and `halogentest.AssertNotified` reads the toast that the run flashed.

## See also

- How-to: [Write an action](write-an-action.md)
- How-to: [Bind keys to actions](key-bindings.md)
- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
