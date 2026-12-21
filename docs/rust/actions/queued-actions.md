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

A queued action answers at once with a toast that says it's running, and workers run it while the team keeps using the panel. The run tells its user how it went in a [database notification](../../panels/notifications.md#database), so give the panel `database_notifications` first.

## Queue the action

Add `ActionDefinition::queued` to the definition of a record, bulk or bulk collection action. `ArchiveSelected` asks for confirmation, shows on products that aren't archived and checks `ProductPolicy::update` before it archives each one.

::include[../../../rust/examples/shop/docs/actions/src/queued_actions.rs#actions/queued-actions/1]{meta='title="src/admin/actions/archive_selected.rs"'}

The request checks the input and the user's access, counts the run against the action's [rate limit](rate-limits.md), dispatches a batch on the queue and goes back with the toast **Archive is running in the background.**

| Action | Jobs |
|---|---|
| Record action | One job |
| Bulk action | The selected route keys, frozen up to 100,000 records, in jobs of 100 records each |
| `atomic` bulk action | One job that writes the whole selection in one transaction |
| Bulk collection action | One job, whose `handle` takes every selected record that the user may run it on, up to the table's `max_selectable_records` |
| Action on no record | One job |

An `atomic` run writes every selected record or none: a failure on any record rolls back the others, and the notification counts them as not attempted. Its one job takes the action's [`timeout`](#queue-and-timeout), a minute unless you give it more, so give an atomic action that runs on large selections the time that the whole selection needs. A job that runs out rolls back every record, which fails as out of time.

The same action queues from a [relation manager's](../../resources/relation-managers.md) rows or toolbar, whose jobs are the manager's own, and from a plugin's resources and pages that are generic over the panel's user. A form action, which runs beside a field as the form changes, and the panel's own header actions run during the request, and `queued` on either stops the boot.

## Queue an action on no record

`queued` works on a `ResourceAction` in a list's header and on a `PageAction` in the header of a page or a dashboard, such as a backup that a maintenance page starts. The run is one job, which calls the action's `handle` as the request would have. Its notification is the toast that `handle` returns, or one that says the action finished.

## Give the runs a queue and a timeout [#queue-and-timeout]

Each job runs once, since a second try would run its records again, and for a minute at most. A long run sets both of these:

- `queue("backups")` puts the run's jobs on a queue of their own and makes the action queued. A worker started with `queue:work --queue=backups` takes them, so a long job holds up no other work.
- `timeout(6.hours())` lets each job run that long. It takes from a second to a day, and panics outside that range. A job that runs out stops, its records fail as out of time, and the notification says that the run didn't finish.

## Run one at a time [#without-overlapping]

`without_overlapping()` keeps one run of the action at a time in each panel and tenant, as Laravel's `WithoutOverlapping` does. While a run is queued or running, the action answers its user with a warning toast, such as **Archive is running already.**, and queues nothing. The next run can start once the last one's notification has gone out, or a day after it started if it never ends.

## Recheck access when jobs run [#how-a-queued-run-goes]

Each job restores the panel and the tenant of the request that queued it, so `is_panel::<P>()` names that panel. It reloads the user, checks that the panel's access rule still lets them in and that they still belong to the tenant, and runs the action's `authorize` on each record again, with the input validated again. A record that was deleted, left the resource's scope or became forbidden while it waited is skipped, with the denial's message as its reason. A relation manager's job binds the manager to its owner record again, as the owner's edit page does. A page's job checks first that the user may still open the page.

- Password confirmation carries over from the request that queued the run.
- Queued work runs without the 20-second budget of a bulk run inside a request.

A job dispatches the events that the same run inside a request dispatches: `ActionRan` for a record action's record, `BulkActionRan` for each record of a bulk run, and `ResourceActionRan` or `PageActionRan` for an action on no record.

## Follow and cancel a run

The pages show the user's runs below the top bar, with their progress, through the shared `queuedRuns` prop, which loads after the page. A run on records shows their count, as **Archive on 250 records**, and a run on no record shows its label. A panel that [broadcasts](../../panels/realtime.md#set-up) reloads the runs as each job finishes, and otherwise the page polls them every three seconds while a run goes on. Once a run ends, the page reloads what it shows, so the archived products or the new backup appear without another visit.

A run's cancel button, such as **Cancel Archive**, cancels its batch: the jobs that haven't started never run, and what the finished jobs wrote stays written. Only the user who started a run, in the same panel and tenant, sees it and cancels it.

When the run ends, the user gets a database notification that counts the records it ran on, the ones it skipped and why, the ones that failed and those it didn't attempt, as an in-request bulk run's toast does. `success_notification_title` and `failure_notification_title` name the operation in it.

## Choose options that work on the queue [#know-what-a-queued-action-cant-do]

A queued run ends after its request, so it can't answer with a file, show its outcome on the row at once or offer an undo. `queued` beside `downloads`, an optimistic patch or `undoable` stops the boot:

```text
the action `archive-selected` runs on the queue, after the request: it can't download a file, show its outcome at once or offer an undo
```

A `timeout` or `without_overlapping` without `queued` stops the boot too. A job has no session, so it can't take the files that a modal uploads, and a queued action whose modal has a file field stops the boot:

```text
the action `archive-selected` runs on the queue, whose jobs have no session for the files that its modal uploads: drop its `queued()` or its file fields
```

The jobs come from `#[derive(halogen::DatabaseNotificationStore)]`, beside the panel's notification model, over the application's user model, which the queue stores by its key and reads again when a job runs. A panel without `database_notifications` fails its boot when one of its resources, relation managers or pages has a queued action, naming each:

```text
the `products` resource's `archive-selected` runs on the queue and tells its user how it went in a database notification: add `database_notifications` to the panel
```

## Run the workers

Run `queue:work` against the application's queue connection, and a worker for each queue that an action names, and restart the workers on each release. [Run workers, scheduling and pruning](../deployment/workers.md) covers the workers and the schedule that queued work needs.

| Helper of `halogen::testing` | Checks |
|---|---|
| `assert_action_queued::<A>()` | That a run of `A` was queued on the queue fake, without running it |
| `assert_bulk_batch(jobs)` | How many jobs the batch froze |
| `queued_run::<R, S, _>()`, `queued_page_run::<P, S>()`, `queued_relation_manager_run::<R, M, S, _>()` | The jobs and the callback of a resource's, a page's or a relation manager's last run, which a test runs one at a time, with records or access changed between them |

`S` is the panel's notification store, such as `DatabaseNotification`. [Test a queued action](../testing/actions.md#test-a-queued-action) shows them in a test.

## See also

- How-to: [Act on many records](bulk-actions.md)
- How-to: [Keep database notifications](../../panels/notifications.md#database)
- Reference: [Action definitions and results](reference.md)
- Explanation: [The life of a write](../concepts/writes.md)
