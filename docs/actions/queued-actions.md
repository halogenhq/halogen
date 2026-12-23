---
title: Queued Actions
description: Run a long action in the background, show its progress and limit how often it may run.
type: how-to
related:
  - actions/index
  - actions/bulk-actions
  - panels/notifications
  - production/queues-and-files
  - testing/actions-and-accounts
filament: Action
api:
  rust: halogen::ActionDefinition::queued
  go: halogenhq.dev/halogen/action.Definition.Queued
  php: Halogen\Action\Definition::queued
---

## Introduction

By default, an action runs while the user waits. If it takes more than a few seconds, you may run it in the background so your team can keep working.

Call :rust[`queued`]:go[`Queued`]:php[`queued`] in the definition. For example, this action takes hundreds of products off the store:

::include[../../rust/examples/shop/docs/actions/src/queued_actions.rs#actions/queued-actions/1]{meta='title="src/admin/actions/archive_selected.rs"'}

::include[../../go/examples/shop/docs/actions/queued-actions/admin/archive_selected.go#actions/queued-actions/1]{meta='title="admin/archive_selected.go"'}

::include[../../php/examples/shop/docs/app/QueuedActions/ArchiveSelected.php#actions/queued-actions/1]{meta='title="app/Admin/Actions/ArchiveSelected.php"'}

When someone runs it, a toast says the work has started. Progress appears below the top bar, and a notification tells them how it ended.

That notification is stored in your database, so turn on [database notifications](../panels/notifications.md) for the panel. The panel won't start with a queued action and nowhere to store its notifications. You also need a running [queue worker](../production/queues-and-files.md).

## Choosing what to queue

You may queue an action on a record, a selection, a resource, a page or a dashboard. A [form action](../forms/form-actions.md) and an action in the user menu always run right away.

A few things only work while the user waits. A queued action can't:

- send a file to download
- take an uploaded file
- [change the row](results-and-undo.md#optimistic) before the server answers
- offer [automatic undo](results-and-undo.md#undo)

The panel tells you at startup if you combine them.

### Queuing a selection

When the run starts, Halogen writes down which records were selected. A queued action takes up to 100,000, whatever the [table's own limit](bulk-actions.md#limiting-the-selection) is.

The table's limit still decides when the selection bar offers to select every matching record. If your list is longer than that, raise the limit so your team sees the offer.

How the work is split depends on the kind of bulk action:

| Bulk action | Jobs |
|---|---|
| Runs on each record | One job for every 100 records |
| [All or none](bulk-actions.md#changing-all-records-or-none) | One job and one transaction for everything |
| [One call](bulk-actions.md#handling-the-selection-in-one-call) | One job that receives every allowed record |

Each job is tried once. If it fails, it doesn't start again by itself.

:::php
The jobs run as a [batch](https://laravel.com/docs/queues#job-batching). Laravel's own migration of the `jobs` table creates the `job_batches` table too. If your application lacks it, run `php artisan make:queue-batches-table` and migrate.
:::

## Choosing a queue and a time limit [#queue-and-timeout]

A long backup may hold up shorter work. Use :rust[`queue`]:go[`Queue`]:php[`queue`] to give it a queue of its own, which also puts the action in the background. A job may take one minute by default, so raise that with :rust[`timeout`]:go[`Timeout`]:php[`timeout`]:

::include[../../rust/examples/shop/docs/actions/src/queued_actions.rs#actions/queued-actions/queue]{meta='title="src/admin/actions/back_up.rs"'}

::include[../../go/examples/shop/docs/actions/queued-actions/admin/back_up.go#actions/queued-actions/queue]{meta='title="admin/back_up.go"'}

::include[../../php/examples/shop/docs/app/QueuedActions/BackUpOrders.php#actions/queued-actions/queue]{meta='title="app/Admin/Actions/BackUpOrders.php"'}

Then start a worker for that queue:

::::rust
```shell
laravel queue:work --queue=backups
```
::::

::::go
```shell
laravel queue:work --queue=backups
```
::::

::::php
```shell
php artisan queue:work --queue=backups
```

:::warning
The queue connection hands a job to a second worker after its `retry_after`, which is 90 seconds by default. Set it above your longest time limit in `config/queue.php`. The panel won't start otherwise.
:::
::::

The time limit may be from one second to one day. :rust[Any other value panics at startup.]:go[Zero keeps the default. Any other value outside that range stops the panel from starting.]:php[You pass it in seconds, and any other value throws an exception.] When the time is up, the job stops and its open transaction is rolled back.

What this means for a selection depends on how the action runs:

- With one record at a time, the finished records stay changed. The one that was running counts as failed, and the rest as not reached.
- An all or none action, or one that handles the selection in one call, does everything in one job. It fails for every record, so give it enough time for the whole selection.

A time limit needs an action on the queue. The panel won't start if you call :rust[`timeout`]:go[`Timeout`]:php[`timeout`] without :rust[`queued` or `queue`]:go[`Queued` or `Queue`]:php[`queued` or `queue`].

### Running one at a time [#without-overlapping]

Two people may start the same backup. The sample above calls :rust[`without_overlapping`]:go[`WithoutOverlapping`]:php[`withoutOverlapping`], so the second one gets a warning and nothing is queued.

This counts runs that are waiting as well as running. Each panel and each [tenant](../users/tenancy.md) counts on its own. If a run never finishes, the action is free again after a day. Like a time limit, this only works on the queue, and the panel won't start without it.

## Checking access in the background

Some time may pass between the click and the job. Halogen checks access and the input before it queues anything, then checks again inside the job. If the user has left the team or an order has moved out of their reach, that work doesn't happen.

:rust[The input waits in your queue as plain text, and stays there if the job fails. Don't ask for a password or another secret in a queued action.]:go[The input waits in your queue as plain text, and stays there if the job fails. Don't ask for a password or another secret in a queued action.]:php[The input waits in your queue encrypted with the key of your application, and stays there if the job fails. Don't ask for a secret in a queued action, because your handler would receive it long after the user typed it.]

A job on a selection checks each record. If the user may no longer use the panel or the tenant at all, the job stops. The same happens in two other cases:

- The action is on a page, and the user may no longer open that page.
- The action is in a [relation manager](../resources/managing-relationships.md), and the user may no longer edit the record it belongs to.

:::rust
If your code runs in several panels, call `is_panel` inside the job to find out which panel started it.
:::

A queued action sends the same [events](../reference/events.md) as one that runs right away. Listen for `ActionRan` on a record. A selection sends `BulkActionRan` for each record that went through, but not for one that was refused, skipped or failed. An action without a record sends `ResourceActionRan` or `PageActionRan`.

## Following and cancelling a run

The person who started a run sees its progress on every page of the same panel and tenant. If you set up [broadcasting](../panels/realtime.md), the progress moves as each job ends. Otherwise the page asks every three seconds.

They may press **Cancel** to skip the jobs that haven't started. What has already been saved stays saved.

At the end, the page refreshes and the notification arrives. For a selection, it counts the records that went through, were refused, failed or weren't reached. If the action [handles the selection in one call](bulk-actions.md#handling-the-selection-in-one-call) and every record went through, the message your handler returns replaces that count.

## Limiting how often an action runs [#rate-limits]

A customer shouldn't get the same email ten times. Use :rust[`rate_limit`]:go[`RateLimit`]:php[`rateLimit`] to set how often one user may run an action. Here it's three times an hour for each order. The toast that explains the limit comes from :rust[`rate_limited_notification_with`]:go[`RateLimitedNotificationFunc`]:php[`rateLimitedNotificationUsing`], which receives :rust[the time left]:go[the time left]:php[the seconds left]:

::include[../../rust/examples/shop/docs/actions/src/queued_actions.rs#actions/queued-actions/rate-limits-1]{meta='title="src/admin/actions/resend_confirmation.rs" preview="A warning toast saying Three confirmations an hour, with the line Resend this one in 40 minutes."'}

::include[../../go/examples/shop/docs/actions/queued-actions/ratelimits/resend_confirmation.go#actions/queued-actions/rate-limits-1]{meta='title="admin/resend_confirmation.go"'}

::include[../../php/examples/shop/docs/app/QueuedActions/ResendConfirmation.php#actions/queued-actions/rate-limits-1]{meta='title="app/Admin/Actions/ResendConfirmation.php"'}

This works for any action, queued or not. Without a message of your own, the toast says how many seconds are left. The answer to the request is `429`.

This sample lets everyone on the team send the email. Check your own policy in :rust[`authorize`]:go[`Authorize`]:php[`ability`].

Choose the period with :rust[`Limit::per_minute`, `Limit::per_hour`, `Limit::per_day`]:go[`rate.PerMinute`, `rate.PerHour`, `rate.PerDay`]:php[`Limit::perMinute`, `Limit::perHour`, `Limit::perDay`], or :rust[`Limit::per`]:go[`rate.Per`]:php[`new Limit(maxAttempts: 3, decaySeconds: 600)`] for any other.

:::rust
Call `rate_limit` before `rate_limited_notification_with`. The other order panics.
:::

:::go
You may call the two in any order. The panel won't start with a message and no limit.
:::

:::php
You may call the two in any order. Halogen counts for each user, so it leaves out a `by` that you set on the limit.
:::

### Understanding what counts

The limit is per user. For a record action, each record has its own limit. The other kinds count like this:

- A [form action](../forms/form-actions.md) on an edit page counts for each record. On a create page, every run counts together.
- A bulk action counts each run, whatever was selected.
- An action without a record counts each run.

A run with invalid input counts too. Checking a field while typing doesn't, and neither does a run that stops to ask for a password. A download counts when the browser follows its link. A queued run counts once, however many jobs it has.

The counts live in your default cache. If you have several servers, let them share it.

## Available methods

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Background | `queued` | `Queued` | `queued` | Run the action on the queue. |
| Queue | `queue` | `Queue` | `queue` | Choose the queue, and run the action on it. |
| Time limit | `timeout` | `Timeout` | `timeout` | Change the one minute each job may take. |
| One at a time | `without_overlapping` | `WithoutOverlapping` | `withoutOverlapping` | Refuse a second run while one is waiting or running. |
| Rate limit | `rate_limit` | `RateLimit` | `rateLimit` | Limit how often a user may run the action. |
| Limit message | `rate_limited_notification_with` | `RateLimitedNotificationFunc` | `rateLimitedNotificationUsing` | Build the toast from the time left. |
