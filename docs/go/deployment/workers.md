---
title: Run workers, scheduling and pruning
description: Operate queued panel work and maintain temporary files, receipts and durable workflows.
type: how-to
related:
  - deployment/index
  - concepts/type-safety
  - concepts/writes
prerequisites:
  - concepts/schema-and-renderers
---

A panel's queued work finishes on queue workers, and its scheduled pruning removes the working data that outlives it. Laravel for Go's [queue guide](https://laravel.com/go/docs/0.x/queues#running-the-worker) and [scheduling guide](https://laravel.com/go/docs/0.x/scheduling) cover the commands themselves.

## Run a queue worker

Use a queue that workers read, such as the `database` connection, and supervise `queue:work`. Restart the workers on every release. A `sync` queue runs the work inside the request, which `halogen:doctor` reports outside development. An export plans its records' keys on a worker before it dispatches its jobs.

```shell
laravel queue:work
```

| Panel work | What the worker runs |
|---|---|
| Account mail | Password reset and email verification messages. |
| [Queued actions](../actions/queued-actions.md) | A queue batch of jobs of 100 records, or of one job for an atomic action's whole selection, then a job that sends the database notification that sums the run up. |
| Queued and Excel exports | A job that plans the export by freezing the keys of its records, then a queue batch with a job for each range of 10,000 records, then the file's assembly and its notification. |
| Imports | A durable workflow that dispatches queue batches of jobs, each writing a chunk of rows, waits for each batch, then notifies the user. |
| [Broadcasting](realtime.md) | The delivery of events after committed writes, and of the progress of each user's queued runs, an import's end included. |

A relation manager's export and import run the same jobs as a resource's, over its owner's related records.

## Check access when jobs run

A job enters the panel, the tenant, the locale and the time zone of the request that queued it. Actions, exports and imports check the panel's access ability and the tenant's membership again, and queued actions authorize each record again. A relation manager's run binds the manager to its owner record again, as the owner's edit page does. An export's frozen keys keep a record from moving between the file's ranges while others write.

A denial or a missing record fails a job for good, with no retry. Any other error lets the queue retry the job, or a workflow retry its step.

## Give imports their tables

An import runs in the workflow tables and records each written row in the `imported_rows` table. Add both migrations to your application's migrations. An import also needs the job batch tables, which the queue's `queue.CreateTables` migration creates, and the panel's [database notifications](../notifications/database.md). Run `migrate` before you enable an import:

```shell
laravel migrate
```

The workflow tables come from Laravel for Go's `workflow.CreateTables`:

::include[../../../go/examples/shop/database/migrations/migrations.go#deployment/workers/3]{meta='title="database/migrations/migrations.go"'}

The `imported_rows` table holds each row that a running import has written, by the import's ID and the row's line:

::include[../../../go/examples/shop/database/migrations/migrations.go#deployment/workers/4]{meta='title="database/migrations/migrations.go"'}

Each row commits with its receipt, so a chunk that runs again skips the rows it wrote. The workflow is named `halogen.import:` and the panel's user type, such as `halogen.import:models.User`, with the resource's slug in its `resource` attribute and a relation manager's relation in its `relation` attribute. The user follows an import among their queued runs and can cancel it there. A retry resumes at the failed step and keeps the input and the receipts. A cancelled run dispatches no more chunks, and a chunk that is running may finish.

A batch's callback resumes the run once the batch finishes. The queue runs that callback once and logs its error, so the run also reads the batch from the job batch tables after every ten minutes without a resume, and goes on once the batch finished or was pruned. An import whose callback failed finishes at most ten minutes late.

```shell
laravel workflow:list --name halogen.import:models.User --attribute resource=customers
laravel workflow:cancel 01K7XRWX0E4CMFRGZ8F5T0XFJN
laravel workflow:retry 01K7XRWX0E4CMFRGZ8F5T0XFJN
```

## Scheduled pruning [#schedule-halogenprune]

Run `schedule:run` every minute, or `schedule:work` as a process. Each panel schedules its own pruning hourly, with no code of yours. Schedule the workflows' recovery every five minutes and their pruning daily, in the function that `laravel.Options.Schedule` names:

::include[../../../go/examples/shop/bootstrap/schedule.go#deployment/workers/6]{meta='title="bootstrap/schedule.go"'}

`halogen:prune` runs every listed panel's pruning at once and reports how many files it deleted. An error while listing or deleting stops the pass, which the command reports with an exit code of `1`; the next run retries what is left. A failed cleanup never fails a user's request.

| Data | Removal rule |
|---|---|
| Unclaimed uploads | Older than one day. |
| Export and import files, abandoned work files included | Older than the panel's `ExportsRetention`, seven days by default. The row receipts of the panel's imports that started as long ago go with them, and another panel's stay for as long as its own retention says. |
| Activity log entries | Older than the panel's `ActivityLogRetention`, when it is set; otherwise they stay. |

## See also

- How-to: [Run long actions in the background](../actions/queued-actions.md)
- How-to: [Run realtime in production](realtime.md)
- How-to: [Configure Content Security Policy](csp.md)
- How-to: [Keep database notifications](../notifications/database.md)
- Explanation: [How a panel handles a request](../concepts/request-lifecycle.md)
