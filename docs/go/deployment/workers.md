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

A panel's queued work finishes on queue workers that run beside the [application server](deployment.md). Its scheduled tasks resume stalled imports and delete the working data that outlives them. Laravel Go's [queue guide](https://laravel.com/go/docs/0.x/queues#running-the-worker) and [scheduling guide](https://laravel.com/go/docs/0.x/scheduling) cover the commands themselves.

## Run a queue worker

Use a queue connection that workers read, such as `database`. Supervise `queue:work`, and restart the workers with each release. A `sync` connection runs every job inside the request that queues it, and [`halogen:doctor`](doctor.md) reports it outside development.

```shell
laravel queue:work
```

| Panel work | What the worker runs |
|---|---|
| Account mail | Password reset links, verification links, address change links and notices, and email codes. |
| [Queued actions](../../actions/queued-actions.md) | A batch of jobs of 100 records each, or one job for the whole selection of an atomic or collection action, then a job that sends the database notification that sums the run up. |
| Queued and Excel exports | A job that freezes the keys of the export's records, a batch with a job for each range of 10,000 records, then the file's assembly and its notification. |
| Imports | A durable workflow that dispatches batches of jobs, each writing a chunk of rows, waits for each batch, then notifies the user. |
| [Broadcasting](../../panels/realtime.md#production) | The events of committed writes, one for up to 100 records, and the progress of each user's queued runs. |
| [Discussions](../../panels/collaboration.md#discussions) | The emails of a discussion's notifications, on a panel that mails them. |

A relation manager's exports and imports run the same jobs as a resource's, over its owner's related records.

## Check access when jobs run

A job enters the panel, the tenant, the locale and the time zone of the request that queued it. Actions, exports and imports check the panel's access ability and the tenant's membership again, and a queued action authorizes each record again. A relation manager's run binds the manager to its owner record, as the owner's edit page does.

A denial, or an error with a 4xx status such as a missing record, fails a job for good, with no retry. Any other error lets the queue retry the job, or the workflow retry its step. An export's frozen keys keep a record in its range while other writes go on.

## Give imports their tables

An import runs in the workflow tables and records each row it writes in the `imported_rows` table. Run the installer with the `--imports` flag:

```shell
laravel halogen:install --imports
```

The installer writes the `imported_rows` migration and prints the line that adds it to `All` in `database/migrations/migrations.go`. It prints the line of the workflow tables too, which run Laravel Go's `workflow.CreateTables`, unless `migrations.go` already names it:

::include[../../../go/examples/shop/database/migrations/migrations.go#deployment/workers/3]{meta='title="database/migrations/migrations.go"'}

`imported_rows` takes the import's ID and the row's line as its primary key:

::include[../../../go/examples/shop/database/migrations/migrations.go#deployment/workers/4]{meta='title="database/migrations/migrations.go"'}

Each row commits with its receipt, so a chunk that runs again skips the rows it wrote. An import also needs the job batch tables, which a new application's jobs migration creates with `queue.CreateTables`. It needs the panel's [database notifications](../../panels/notifications.md#database) too, which `halogen:install --notifications` writes. Run `migrate` before you enable an import:

```shell
laravel migrate
```

## Resume a stopped import

An import whose run fails keeps its files and receipts, and its user gets an **Import stopped** notification. **Try again** there, or among the user's queued runs, resumes the run at the step that failed, after the rows it wrote. Only the user who started the import can resume it, in the panel and tenant it started in, until pruning deletes its files. While another import of theirs into the same list runs, the retry is refused as a second import is, and the stopped one stays among their runs.

A batch's callback moves the run on. The queue runs that callback once and logs its error, so the run also reads its batch every ten minutes and goes on once the batch has finished or was pruned. An import whose callback was lost finishes at most ten minutes late.

An operator follows and cancels any run by its ID. An import's workflow is named `halogen.import:` and the panel's user type, such as `halogen.import:models.User`. Its `resource` attribute holds the resource's slug, and a relation manager's run has a `relation` attribute with the relation. Its `list` attribute is `halogen.import.{user}/{panel}/{tenant}/{list}`, with each key percent-encoded. A value over 255 characters is stored as its first 190, a dot and its SHA-256. A cancelled run dispatches no more chunks, and a chunk that's running may finish.

```shell
laravel workflow:list --name halogen.import:models.User --attribute resource=customers
laravel workflow:cancel 01K7XRWX0E4CMFRGZ8F5T0XFJN
```

Resume an import from the panel rather than with `workflow:retry`. The console command checks neither the user's other import into the list nor whether pruning deleted the run's files.

## Scheduled pruning [#schedule-halogenprune]

Run `schedule:run` every minute, or `schedule:work` as a process of its own. Each panel schedules its own pruning every hour, with no code of yours. Schedule the recovery of stranded workflow runs every five minutes and the pruning of the workflows' history daily, in the function that `laravel.Options.Schedule` names:

::include[../../../go/examples/shop/bootstrap/schedule.go#deployment/workers/6]{meta='title="bootstrap/schedule.go"'}

One server runs each panel's pruning every hour, and skips an hour while the last run is still going. `halogen:prune` runs every listed panel's pruning at once, one command at a time: a second one prints that the command is already running and exits with `0`. Both hold a lock in the application's default cache store, which outlives a process that dies by six hours at most. Servers share the locks through a shared store such as `database` or `redis`, while the `memory` store locks within one process alone.

| Data | When pruning deletes it |
|---|---|
| Uploads that no save took | After one day. |
| Export and import files, abandoned working files included | Past the panel's [`ExportsRetention`](files.md#keep-export-files-for-as-long-as-you-need), seven days by default. An import's receipts go first, then its files. Panels that share a disk read only their own directories, so another panel's imports keep their files for as long as that panel's retention says. |
| [Activity log entries](../../resources/activity-log.md) | Past the panel's `ActivityLogRetention`, when it's set. Otherwise they stay. |
| Discussion messages | Once their record is deleted. |
| [Collaborative drafts](../../panels/collaboration.md#collaborative-editing) | Past the panel's `CollaborationDraftRetention` without an edit, 30 days by default. |
| Conversations with the [assistant](../../integrations/assistant.md) | Past the assistant's `Retention` since their last message, 90 days by default. |
| The tokens that each of the assistant's steps spent, which the [daily budget](../../integrations/assistant.md#set-its-limits) sums | Older than two days, since a day's budget reads its own day's tokens alone. |
| [Access tokens](../../integrations/access.md) and the [OAuth server](../../integrations/oauth.md)'s codes and tokens | More than a day after they expired or were revoked. |

The command prints how many files it deleted. An error while listing or deleting is reported with its panel, the rest is still deleted, and the command then exits with `1`. A file whose import receipts couldn't be deleted stays until the next run. A failed prune never fails a user's request.

## See also

- How-to: [Run long actions in the background](../../actions/queued-actions.md)
- How-to: [Check a release with halogen:doctor](doctor.md)
- Reference: [Production checklist](checklist.md)
- Explanation: [Security boundaries and responsibilities](../concepts/security.md)
