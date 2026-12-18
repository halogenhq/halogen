---
title: Run long actions in the background
description: Queue record, bulk and header actions, follow their progress, cancel pending jobs and receive a database notification when work finishes.
type: how-to
related:
  - actions/bulk-actions
  - deployment/workers
  - notifications/database
  - testing/actions
prerequisites:
  - actions
filament: BulkAction
---

Let the team archive a large product selection, or start a long task from a page's header, and leave the page while a worker finishes. A queued run tells its user how it went in a [database notification](../notifications/database.md), so the panel needs `database_notifications` first.

## Queue the action

Add `ActionDefinition::queued` to a record, bulk or collection action. `ArchiveSelected` asks for confirmation, excludes archived products and checks `ProductPolicy::update` before changing a product's status.

::include[../../../rust/examples/shop/docs/actions/src/queued_actions.rs#actions/queued-actions/1]{meta='title="src/admin/actions/archive_selected.rs"'}

The request checks access and input, counts the run against the action's rate limit, and dispatches it:

| Action | Jobs |
|---|---|
| Record action | One job |
| Bulk action | The selected route keys, frozen up to 100,000 records, in jobs of 100 records each |
| `atomic` bulk action | One job that writes the whole selection in one transaction |
| Collection action | One job, whose `handle` receives the whole selection |
| Action on no record | One job |

An `atomic` run writes every selected record or none: a failure on any record rolls back the others, and the notification counts them as not attempted. Its one job takes the action's [`timeout`](#queue-and-timeout), a minute unless you give it more, so give an atomic action that runs on large selections the time that the whole selection needs. A job that runs out rolls back every record, which fails as out of time.

A [relation manager](../resources/relation-managers.md) queues its row and toolbar actions the same way, and so do a plugin's resources and pages that are generic over the panel's user.

## Queue an action on no record

`queued` works on a `ResourceAction` in a list's header and on a `PageAction` in a page's header, such as a backup that a maintenance page starts. The run is one job, which calls the action's `handle` as the request would have. Its notification is the toast that `handle` returns, or one that says the action finished.

## Give the runs a queue and a timeout [#queue-and-timeout]

Each job runs once, since a second try would run its records again, and for a minute at most. A long run sets both of these:

- `queue("backups")` puts the run's jobs on a queue of their own, and makes the action queued. A worker for it, `queue:work --queue=backups`, takes them, so that a long job holds up no other work.
- `timeout(6.hours())` lets each job run that long, from a second to a day. A job that runs out stops, its records fail as out of time, and the notification says that the run didn't finish.

## Run one at a time [#without-overlapping]

`without_overlapping()` keeps one run of the action at a time in each panel and tenant, as Laravel's `WithoutOverlapping` does. While a run is queued or running, the action answers its user with a warning, such as "Archive is running already.", and queues nothing. The next run can start once the notification of the last one has gone out, or a day after it started should it never end.

## Recheck access when jobs run [#how-a-queued-run-goes]

A job restores the originating panel and tenant. `is_panel::<P>()` identifies that panel. The worker reloads the user and records and checks panel entry and action access again. It skips a product that has disappeared or fallen outside the user's access. A page's job checks first that the user may still open the page.

For a manager, the worker also checks `update` on the owner and `view_any` on the related resource. Each record must still belong to the owner and pass the related resource's `update` check.

Password confirmation carries over from the request. The 20-second limit for bulk work inside a request doesn't apply to the worker.

## Follow and cancel a run

Watch the bar below the top navigation. It names a run on records with their count, as **Archive on 250 records**, and a run on no record with its label. The panel receives progress on the user's broadcast channel, or polls while a run goes on when broadcasting is off. Once a run ends, the page reloads what it shows, so the archived products or the new backup appear without another visit.

Cancellation skips jobs that haven't started. Completed writes stand. The database notification counts successes, refusals, failures and records left unattempted. Set the bulk notification titles to name the operation in that report.

## Choose options that work on the queue [#know-what-a-queued-action-cant-do]

Leave downloads, optimistic patches and automatic Undo off a queued definition. Combining them stops the boot:

```text
the action `archive-selected` runs on the queue, after the request: it can't download a file, show its outcome at once or offer an undo
```

A `timeout` or `without_overlapping` without `queued` is refused, and so is `queued` on a form action or on one of the panel's own actions, which run during the request.

A job has no session, so it can't take the files that a modal uploads, and the boot refuses a queued action whose modal has a file field:

```text
the action `import-prices` runs on the queue, whose jobs have no session for the files that its modal uploads: drop its `queued()` or its file fields
```

The jobs come from `#[derive(halogen::DatabaseNotificationStore)]`, beside the panel's notification model, over the application's user model, which the queue stores by its key and reads again when a job runs. Enable `database_notifications` on every panel with a queued action. The boot check names each resource, manager and page that needs it:

```text
the `products` resource's `archive-selected` runs on the queue and tells its user how it went in a database notification: add `database_notifications` to the panel
```

## Run the workers

Run `queue:work` on the configured connection, and a worker for each queue that an action names. [Worker deployment](../deployment/workers.md) covers supervision and restarts after a release.

With a queue fake, `assert_action_queued::<A>()` checks dispatch from a resource, a manager or a page. `queued_run::<R, DatabaseNotification, _>()` gives [tests](../testing/actions.md) a resource's jobs and callback, and `queued_page_run::<P, DatabaseNotification>()` a page's, so you can change access before they run.

## See also

- How-to: [Act on many records](bulk-actions.md)
- How-to: [Keep database notifications](../notifications/database.md)
- Reference: [Action definitions and results](reference.md)
- Explanation: [The life of a write](../concepts/writes.md)
