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

A panel's queued work finishes on queue workers that run beside the [application server](deployment.md). Its scheduled tasks resume stalled imports and delete the working data that outlives them. Laravel Rust's [queue guide](https://laravel.com/rust/docs/0.x/queues#running-the-worker) and [scheduling guide](https://laravel.com/rust/docs/0.x/scheduling) cover the commands themselves.

## Run a queue worker

Use a queue connection that workers read, such as `database`. Supervise `queue:work` from the release binary, and restart the workers with each release. A `sync` connection runs every job inside the request that queues it, and [`halogen:doctor`](doctor.md) reports it outside development.

```shell
./halogen-shop queue:work
```

| Panel work | What the worker runs |
|---|---|
| Account mail | Password reset links, verification links, address change links and notices, and email codes. |
| [Queued actions](../../actions/queued-actions.md) | A batch of one job for a record or for no record, one job for each 100 records of a bulk action, or one job for the whole selection of an atomic or collection action, then the database notification that sums the run up. |
| [Queued and Excel exports](../../resources/exports.md) | A job that freezes the keys of the export's records, a batch with a job for each range of 10,000 records, then the file's assembly and its notification. |
| [Imports](../../resources/exports.md) | A durable workflow that dispatches batches of jobs, each writing a chunk of rows, waits for each batch, then notifies the user. |
| [Broadcasting](../../panels/realtime.md#production) | The events of committed writes, one for up to 100 records, and the progress of each user's queued runs. |
| [Discussions](../../panels/collaboration.md#discussions) | The notifications of a discussion's mentions and replies, and their emails on a panel with `discussion_mail`. |

A relation manager's exports and imports run the same jobs as a resource's, over its owner's related records.

## Check access when jobs run

A job enters the panel and the tenant of the request that queued it. Actions, exports and imports check the panel's access rule and the user's membership of the tenant again, and a queued action authorizes each record again. A relation manager's run binds the manager to its owner record, as the owner's edit page does.

An export's frozen keys keep a record in its range while other writes go on. An Excel workbook is assembled in the system's temporary directory, `TMPDIR` or `/tmp`, before it's stored. Give that directory room for the largest workbook you allow.

## Give imports their tables

An import runs in the workflow tables and records each row it writes in the `imported_rows` table. Write both migrations with the installer, then run them:

```shell
./halogen-shop halogen:install --imports
./halogen-shop migrate
```

The workflow tables' migration is one macro call. The installer leaves it out when a migration of yours already calls `workflow::tables!`.

::include[../../../rust/examples/shop/database/migrations/2026_12_10_019001_create_workflow_tables.rs#deployment/workers/3]{meta='title="database/migrations/2026_12_10_019001_create_workflow_tables.rs"'}

`imported_rows` takes the import's ID and the row's line as its primary key:

::include[../../../rust/examples/shop/database/migrations/2026_12_10_019002_create_imported_rows_table.rs#deployment/workers/4]{meta='title="database/migrations/2026_12_10_019002_create_imported_rows_table.rs"'}

Each row commits with its receipt, so a chunk that runs again skips the rows it wrote. An import also needs the job batch tables, which the application skeleton's `create_jobs_table` migration creates with `laravel::queue::tables!()`. It needs the panel's [database notifications](../../panels/notifications.md#database) too, which `halogen:install --notifications` writes. [The doctor](doctor.md#the-imports-tables) checks the `imported_rows` table on each importing model's connection, and the workflow tables when the default workflow store keeps its runs in the database.

## Resume a stopped import

An import whose run fails keeps its files and receipts, and its user gets an **Import stopped** notification. **Try again** there, or among the user's queued runs, resumes the run at the step that failed, after the rows it wrote. Only the user who started the import can resume it, in the panel and tenant it started in, while the policy still lets them import and until pruning deletes its files. While another import of theirs into the same list runs, the retry is refused as a second import is, and the stopped one stays among their runs.

A batch's callback moves the run on. The queue runs that callback once and reports its error, so the run also reads its batch every ten minutes and goes on once the batch has finished or is gone. An import whose callback was lost finishes at most ten minutes late.

An operator follows and cancels any run by its ID. An import's workflow is named after the path of the `{Resource}Import` type that `#[halogen::resource]` or `#[halogen::relation_manager]` generates beside the declaration, as [Imports](../../resources/exports.md#process-rows-durably) describes. A run's `import` attribute holds the import's ID and `rows` its row count. Its `list` attribute is `halogen.import.{user}/{panel}/{tenant}/{list}`, with each key percent-encoded, where `{list}` is the resource's slug or the manager's path under its owner record. A value over 255 characters is stored as its first 190, a dot and its SHA-256. A cancelled run writes no more chunks, and a chunk that's running may finish.

```shell
./halogen-shop workflow:list --name=app::admin::resources::customers::CustomerResourceImport
./halogen-shop workflow:cancel 0198c3a0-7d6e-7c41-9a55-2f1f6f2f7a10
```

Resume an import from the panel rather than with `workflow:retry`. The console command checks neither the user's other import into the list nor whether pruning deleted the run's files.

## Scheduled pruning [#schedule-halogenprune]

Run `schedule:run` every minute, or `schedule:work` as a process of its own. Register a `#[schedule::tasks]` function that prunes the panels hourly, recovers stranded workflow runs every five minutes and prunes the workflows' history daily:

::include[../../../rust/examples/shop/docs/deployment/tests/samples/workers.rs#deployment/workers/6]{meta='title="src/console/mod.rs"'}

One prune runs at a time. `halogen:prune` holds a lock in the application's default cache store while it runs, which outlives a process that dies by six hours at most. A prune that finds the lock taken prints that the command is already running and exits with `0`. Servers share the lock through a shared store such as `database` or `redis`, while the `memory` store locks within one process alone. When several servers run the scheduler, chain [`on_one_runner()`](https://laravel.com/rust/docs/0.x/scheduling#running-on-one-runner) as well, on the same shared store, so that one server starts each task.

| Data | When pruning deletes it |
|---|---|
| Uploads that no save took | After one day. |
| Export and import files, abandoned working files included | Past the panel's [`exports_retention`](files.md#keep-export-files-for-as-long-as-you-need), seven days by default. An import's receipts go first, then its files. |
| [Activity log entries](../../resources/activity-log.md) | Past the panel's `activity_log_retention`, when it's set. Otherwise they stay. |
| Discussion messages | Once their record is deleted. |
| [Collaborative drafts](../../panels/collaboration.md#collaborative-editing) | Past the panel's `collaboration_draft_retention` without an edit, 30 days by default. |
| Conversations with the [assistant](../../integrations/assistant.md) | Past `Assistant::retention` since their last message, 90 days by default. |
| The tokens that each of the assistant's steps spent, which the [daily budget](../../integrations/assistant.md#set-its-limits) sums | Older than two days, since a day's budget reads its own day's tokens alone. |
| [Personal access tokens](../../integrations/access.md) and the [OAuth server](../../integrations/oauth.md)'s codes and tokens | More than a day after they expired or were revoked. |

Each panel prunes the export and import files that it wrote, past its own retention, and leaves another panel's on a shared disk alone. The files of a panel that you removed from the application go with the other panels' pruning. The command prints what it deleted. An error while listing or deleting goes to the error log, the rest is still deleted, and the command then exits with `1`. When an import's receipts can't be deleted, the panel's export and import files stay until the next run. A failed prune never fails a user's request.

## See also

- How-to: [Run long actions in the background](../../actions/queued-actions.md)
- How-to: [Check a release with halogen:doctor](doctor.md)
- Reference: [Production checklist](checklist.md)
- Explanation: [Security boundaries and responsibilities](../concepts/security.md)
