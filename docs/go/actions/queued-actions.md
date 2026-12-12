---
title: Run long actions in the background
description: Queue record and bulk actions, track their progress, cancel pending jobs and receive a database notification when work finishes.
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

A queued action goes back at once with a toast that says it's running, and the team keeps using the panel while workers run it. Register [database notifications](../notifications/database.md) first, since the run tells its user how it went in one.

## Queue the action

Call `Queued` on the definition of a record or bulk action:

::include[../../../go/examples/shop/docs/actions/queued-actions/admin/archive_selected.go#actions/queued-actions/1]{meta='title="admin/archive_selected.go"'}

List it as any bulk action, with `action.NewBulkAction(ArchiveSelected{})` in the table's `ToolbarActions`. The request checks the input and the user's access, dispatches a queue batch and goes back with its toast. A record action queues one job. A bulk action freezes the selected route keys, up to 100,000 records, and runs them in jobs of 100 records each.

An `Atomic` bulk action runs on every selected record or on none, so its run is one job that writes the whole selection in one transaction: a failure on any record rolls back the others, and the notification counts them as not attempted.

The same action queues from a relation manager's rows or toolbar, whose jobs are the manager's own. A form action, which runs beside a field as the form changes, and an action on no record don't queue, and the panel refuses either at boot.

## Recheck access when jobs run [#how-a-queued-run-goes]

Each job reloads the user and the records, checks the panel's access ability and the user's membership of the tenant, then runs `Authorize` on each record again. A record that was deleted, left the resource's scope or became forbidden while it waited is skipped, with the denial's message as its reason. A relation manager's job binds the manager to its owner record again, as the owner's edit page does, and reads each record among the owner's related records.

A denial that holds for the whole run, such as a user who left the tenant, fails the job for good instead of retrying it. The batch keeps the panel, the tenant, the locale and the time zone of the request that queued it, so the job's messages and dates read as the request's would. Queued work runs without the 20-second budget that a bulk run inside a request has.

A job dispatches the events that the same run inside a request dispatches: `ActionRan` for a record action's record, and `BulkActionRan` for each record of a bulk run, with the run's ID as its `Batch`.

## Follow and cancel a run

The pages show the user's runs below the top bar, with their progress, through the shared `queuedRuns` prop, which loads after the page. A panel that broadcasts reloads it as each job finishes; otherwise the page polls it while a run goes on. A run's cancel button, such as **Cancel Archive**, cancels its batch: the jobs that haven't started never run, and what the finished jobs wrote stays written. Only the user who started a run sees it and cancels it.

When the run ends, the user gets a database notification that counts the records it ran on, the ones it skipped and why, the ones that failed and those that weren't attempted, as an in-request bulk run's toast does.

## Choose options that work on the queue [#know-what-a-queued-action-cant-do]

A queued run ends after its request, so it can't answer with a file or show its outcome on the row at once. The panel refuses `Queued` beside `Downloads`, `Optimistic` or `OptimisticFunc` at boot:

```text
halogen: the admin panel's products resource: its toolbar action 1: the action archive-selected runs on the queue, after the request: it can't download a file or show its outcome at once
```

A job has no session, so it can't take the files that a modal uploads. The panel refuses a queued action whose modal has a file field:

```text
halogen: the admin panel's products resource: its toolbar actions hold the archive-selected action, which runs on the queue, whose jobs have no session for the files that its modal uploads: drop its Queued or its file fields
```

A panel without database notifications fails its boot when one of its resources or relation managers has a queued action, naming each:

```text
halogen: the admin panel's products resource: its archive-selected action runs on the queue and tells its user how it went in a database notification: add DatabaseNotifications to the panel
```

## Run the workers

Run `laravel queue:work` against the application's queue connection, and restart the workers on each release. [Run workers, scheduling and pruning](../deployment/workers.md) covers the workers and the schedule that queued work needs.

`halogentest.AssertActionQueued` asserts on the queue fake that a resource's action dispatched its batch, without running it, and `AssertBulkBatch` checks how many jobs it froze. `halogentest.QueuedRun` and `QueuedRelationManagerRun` return a resource's or a relation manager's batch, whose jobs a test attempts one at a time, changing records or access between them. `RunBatchFinally` then runs the batch's finally callback, cancelled or not, and `QueuedRunFinish` returns the job that sends the notification.

## See also

- How-to: [Write an action](write-an-action.md)
- How-to: [Keep database notifications](../notifications/database.md)
- How-to: [Run workers, scheduling and pruning](../deployment/workers.md)
- How-to: [Limit how often an action runs](rate-limits.md)
