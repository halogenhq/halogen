---
title: Queued actions and rate limits
description: Run work in the background, track progress, cancel pending jobs and limit how often a user can run an action.
type: how-to
related:
  - actions/bulk-actions
  - panels/notifications
  - test-and-deploy/workers
  - test-and-deploy/test-actions
prerequisites:
  - actions
filament: Action
api:
  rust: halogen::action::ActionDefinition
  go: halogenhq.dev/halogen/action.Definition
---

Queue **Archive** so the team can keep working while the panel takes selected products off the store.

::include[../../rust/examples/shop/docs/actions/src/queued_actions.rs#actions/queued-actions/1]{meta='title="src/admin/actions/archive_selected.rs"'}

::include[../../go/examples/shop/docs/actions/queued-actions/admin/archive_selected.go#actions/queued-actions/1]{meta='title="admin/archive_selected.go"'}

Register the [bulk action](bulk-actions.md) in the toolbar. Enable [database notifications](../panels/notifications.md#database) with :rust[`database_notifications`]:go[`DatabaseNotifications`] so the panel can deliver the outcome. The panel refuses queued actions without that store at boot.

## Options

| Option | Rust | Go | Does |
|---|---|---|---|
| Background work | `queued` | `Queued` | Dispatches jobs and returns a toast. |
| Named queue | `queue` | `Queue` | Enables queuing and selects the queue. |
| Job duration | `timeout` | `Timeout` | Limits each job to one minute by default. |
| Overlap | `without_overlapping` | `WithoutOverlapping` | Allows one run at a time per panel and tenant. |
| Attempts | `rate_limit` | `RateLimit` | Caps attempts per user over a period. |
| Limit message | `rate_limited_notification_with` | `RateLimitedNotificationFunc` | Builds a toast from the remaining wait. |

## Choose the work for each job

A record action runs in one job. So does a resource, page or dashboard action without a record. A queued selection freezes up to 100,000 route keys, subject to the table's selection limit.

| Selection | Jobs |
|---|---|
| Per record | One job for each group of up to 100 records |
| Atomic | One job and one transaction for the selection |
| Collection | One job with all the allowed records together |

### Set the queue and timeout [#queue-and-timeout]

Each job gets one attempt. Give an atomic job enough time for the entire selection. A timeout stops the job and rolls back its open transaction. In a run per record, finished records keep their outcome, the running one fails and the rest count as unattempted. An atomic or collection run fails for every record.

Set :rust[`queue("backups")` and `timeout(6.hours())`]:go[`Queue("backups")` and `Timeout(6 * time.Hour)`] for a long backup. Use a duration from one second to one day. :rust[An out-of-range timeout panics.]:go[Zero leaves the default in place. Other out-of-range values fail at boot.] Start a [worker](../test-and-deploy/workers.md) for each named queue.

```shell
laravel queue:work --queue=backups
```

### Run one at a time [#without-overlapping]

Prevent overlap when two users could start the same backup. While a run waits or executes, a second attempt gets a warning and dispatches nothing. The lock expires after a day if the run never finishes.

### Check access again [#how-a-queued-run-goes]

The request checks access and input before dispatch. Each job reloads the user, checks panel and tenant access, and validates the input again. :rust[Use `is_panel` inside the job to identify the panel that dispatched it.] A page action checks admission to the page. A relation manager resolves its owner and looks up records within that relationship.

The worker checks each record against the scope and action policy. An order removed from scope while waiting stays untouched. A denial covering the whole job, such as lost tenant membership, stops it.

Queued work dispatches the same [write events](../getting-started/how-it-works.md#hooks-and-write-events) as a request. Listen for `ActionRan` on a record, `BulkActionRan` for each successful bulk write, and `ResourceActionRan` or `PageActionRan` for work without a record.

## Follow and cancel a run

The user who started the run sees progress below the top bar in the same panel and tenant. Broadcasting refreshes progress as jobs finish. Otherwise the page polls every three seconds.

**Cancel** skips jobs that haven't started. Completed writes stand. When a run ends, the page refreshes and a database notification reports the outcome. A bulk report counts successes, rejections, failures and records left unattempted.

<details>
<summary>Options that fail at boot</summary>

Form and user menu actions run during the request. Queued actions can't download, patch rows optimistically, offer automatic Undo or accept uploads. A timeout or overlap restriction requires queuing.

</details>

## Rate limits

Limit each user to three attempts an hour to resend one order's confirmation. This example allows the whole team. Apply your order policy before sending mail.

::include[../../rust/examples/shop/docs/actions/src/queued_actions.rs#actions/queued-actions/rate-limits-1]{meta='title="src/admin/actions/resend_confirmation.rs"'}

::include[../../go/examples/shop/docs/actions/queued-actions/ratelimits/resend_confirmation.go#actions/queued-actions/rate-limits-1]{meta='title="admin/resend_confirmation.go"'}

Use :rust[`Limit::per_minute`, `per_hour`, `per_day` or `per`]:go[`rate.PerMinute`, `PerHour`, `PerDay` or `Per`] for a standard or custom period. An attempt over the limit returns `429` and a toast with the wait in seconds.

:::rust
Set `rate_limit` before the notification callback. Reversing the order panics.
:::

:::go
Either setter can come first. A notification callback without a limit fails the boot check.
:::

Row, header and toast triggers share the same order's allowance. A form action on Edit also counts per record. A bulk action shares its counter across selections. Actions without a record count by action. Servers sharing the default cache share the counters.

Invalid input uses an attempt. Precognition and requests stopped for password confirmation don't. Downloads count when the user follows the link. Queuing counts once for the run. Individual jobs spend no further attempts.
