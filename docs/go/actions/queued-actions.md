---
title: Run long actions in the background
description: Queue record, bulk and header actions, follow their progress, cancel pending jobs and receive a database notification when work finishes.
type: how-to
related:
  - actions/bulk-actions
  - deployment/workers
  - panels/notifications
  - testing/actions
prerequisites:
  - actions
filament: BulkAction
---

A queued action answers at once with a toast that says it's running, and workers run it while the team keeps using the panel. The run tells its user how it went in a [database notification](../../panels/notifications.md#database), so give the panel `DatabaseNotifications` first.

## Queue the action

Call `Queued` on the definition of a record, bulk or collection action. `ArchiveSelected` asks for confirmation, shows on products that aren't archived and checks the product's update policy before it archives each one.

::include[../../../go/examples/shop/docs/actions/queued-actions/admin/archive_selected.go#actions/queued-actions/1]{meta='title="admin/archive_selected.go"'}

List it as any bulk action, with `action.NewBulkAction(ArchiveSelected{})` in the table's `ToolbarActions`. The request checks the input and the user's access, counts the run against the action's [rate limit](rate-limits.md), dispatches a batch on the queue and goes back with the toast **Archive is running in the background.**

| Action | Jobs |
|---|---|
| Record action | One job |
| Bulk action | The selected route keys, frozen up to 100,000 records, in jobs of 100 records each |
| `Atomic` bulk action | One job that writes the whole selection in one transaction |
| Collection action | One job, whose handler receives the whole selection |
| Action on no record | One job |

An `Atomic` run writes every selected record or none: a failure on any record rolls back the others, and the notification counts them as not attempted. Its one job takes the action's [`Timeout`](#queue-and-timeout), a minute unless you give it more, so give an atomic action that runs on large selections the time that the whole selection needs. A job that runs out rolls back every record, which fails as out of time.

The same action queues from a [relation manager's](../../resources/relation-managers.md) rows or toolbar, whose jobs are the manager's own. A form action, which runs beside a field as the form changes, and the panel's own actions run during the request, and `Queued` on either fails the boot.

## Queue an action on no record

`Queued` works on an action of a list's header, `action.NewResourceAction`, and of the header of a page or a dashboard, `action.NewPageAction`, such as a backup that a maintenance page starts. The run is one job, which calls the action's `Handle` as the request would have. Its notification is the result's toast, or one that says the action finished.

## Give the runs a queue and a timeout [#queue-and-timeout]

Each job runs once, since a second try would run its records again, and for a minute at most. A long run sets both of these:

- `Queue("backups")` puts the run's jobs on a queue of their own and makes the action queued. A worker started with `laravel queue:work --queue=backups` takes them, so a long job holds up no other work.
- `Timeout(6 * time.Hour)` lets each job run that long. It takes from a second to a day, and the boot fails outside that range. A job that runs out stops, its records fail as out of time, and the notification says that the run didn't finish.

## Run one at a time [#without-overlapping]

`WithoutOverlapping` keeps one run of the action at a time in each panel and tenant, as Laravel's `WithoutOverlapping` does. While a run is queued or running, the action answers its user with a warning toast, such as **Archive is running already.**, and queues nothing. The next run can start once the last one's notification has gone out, or a day after it started if it never ends.

## Recheck access when jobs run [#how-a-queued-run-goes]

Each job restores the panel, the tenant, the locale and the time zone of the request that queued it, so its messages and dates read as the request's would. It reloads the user, checks the panel's access ability and the user's membership of the tenant, and runs `Authorize` on each record again, with the input validated again. A record that was deleted, left the resource's scope or became forbidden while it waited is skipped, with the denial's message as its reason. A relation manager's job binds the manager to its owner record again, as the owner's edit page does, and reads each record among the owner's related records. A page's job checks first that the user may still open the page.

- A denial that holds for the whole run, such as a user who left the tenant, fails the job for good instead of retrying it.
- Queued work runs without the 20-second budget of a bulk run inside a request.

A job dispatches the events that the same run inside a request dispatches: `ActionRan` for a record action's record, `BulkActionRan` for each record of a bulk run, with the run's ID as its `Batch`, and `ResourceActionRan` or `PageActionRan` for an action on no record.

## Follow and cancel a run

The pages show the user's runs below the top bar, with their progress, through the shared `queuedRuns` prop, which loads after the page. A run on records shows their count, as **Archive on 250 records**, and a run on no record shows its label. A panel that [broadcasts](../../panels/realtime.md#set-up) reloads the runs as each job finishes, and otherwise the page polls them every three seconds while a run goes on. Once a run ends, the page reloads what it shows, so the archived products or the new backup appear without another visit.

A run's cancel button, such as **Cancel Archive**, cancels its batch: the jobs that haven't started never run, and what the finished jobs wrote stays written. Only the user who started a run, in the same panel and tenant, sees it and cancels it.

When the run ends, the user gets a database notification that counts the records it ran on, the ones it skipped and why, the ones that failed and those it didn't attempt, as an in-request bulk run's toast does. `SuccessNotificationTitle` and `FailureNotificationTitle` name the operation in it.

## Choose options that work on the queue [#know-what-a-queued-action-cant-do]

A queued run ends after its request, so it can't answer with a file, show its outcome on the row at once or offer an undo. `Queued` beside `Downloads`, `Optimistic`, `OptimisticFunc` or `Undoable` fails the boot:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's products resource: its toolbar action 1: the action archive-selected runs on the queue, after the request: it can't download a file, show its outcome at once or offer an undo
```

A `Timeout` or `WithoutOverlapping` without `Queued` fails the boot too. A job has no session, so it can't take the files that a modal uploads, and the boot fails for a queued action whose modal has a file field:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's products resource: its toolbar actions hold the archive-selected action, which runs on the queue, whose jobs have no session for the files that its modal uploads: drop its Queued or its file fields
```

A panel without database notifications fails its boot when one of its resources, relation managers or pages has a queued action, naming each:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's products resource: its archive-selected action runs on the queue and tells its user how it went in a database notification: add DatabaseNotifications to the panel
```

## Run the workers

Run `laravel queue:work` against the application's queue connection, and a worker for each queue that an action names, and restart the workers on each release. [Run workers, scheduling and pruning](../deployment/workers.md) covers the workers and the schedule that queued work needs.

| Helper of `halogentest` | Checks |
|---|---|
| `AssertActionQueued` | That a resource's action dispatched its batch on the queue fake, without running it |
| `AssertBulkBatch` | How many jobs the batch froze |
| `QueuedRun`, `QueuedRelationManagerRun` | A resource's, a page's or a relation manager's last batch, whose jobs a test attempts one at a time, with records or access changed between them. A page's run goes by the page's path, as `website/settings` |
| `RunBatchFinally` | The batch's finally callback, cancelled or not |
| `QueuedRunFinish` | The job that sends the notification |

[Test a queued action](../testing/actions.md#test-a-queued-action) shows them in a test, with `AssertQueuedOutcome` for one record after the jobs run.

## See also

- How-to: [Act on many records](bulk-actions.md)
- How-to: [Keep database notifications](../../panels/notifications.md#database)
- Reference: [Action definitions and results](reference.md)
- Explanation: [The life of a write](../concepts/writes.md)
