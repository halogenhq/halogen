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

A panel's queued work finishes on queue workers that run beside the [application server](deployment.md), and its scheduled tasks resume stalled imports and delete the working data that outlives them. Laravel for Rust's [queue guide](https://laravel.com/rust/docs/0.x/queues) and [scheduling guide](https://laravel.com/rust/docs/0.x/scheduling) cover the commands themselves.

## Run a queue worker

Supervise `queue:work` from the release binary, on the queue connection that the application uses, and restart the workers with each release. A `sync` connection runs every job inside the request that queues it, and [`halogen:doctor`](doctor.md) reports it outside development.

```shell
./halogen-shop queue:work
```

| Panel work | What the worker runs |
|---|---|
| Account mail | Password reset links, verification links, address change links and email codes. |
| [Queued actions](../actions/queued-actions.md) | A job for a record or a selection, or jobs of 100 records for a bulk action, then the database notification that sums the run up. |
| [Queued and Excel exports](../resources/exports.md) | A job that freezes the keys of the export's records, a batch with a job for each range of 10,000 records, then the file's assembly and its notification. |
| [Imports](../resources/imports.md) | A durable workflow that dispatches batches of row chunks, waits for each, then notifies the user. |
| [Broadcasting](realtime.md) | The events of committed writes, one for up to 100 records, and the progress of each user's queued runs. |
| [Discussions](../realtime/discussions.md) | The notifications of a discussion's mentions and replies. |

A relation manager's exports and imports run the same jobs as a resource's, over its owner's related records.

## Check access when jobs run

A job enters the panel and the tenant of the request that queued it. Actions, exports and imports check the panel's access and the tenant's membership again, and a queued action authorizes each record again. A relation manager's run binds the manager to its owner record, as the owner's edit page does.

An export's frozen keys keep a record in its range while other writes go on. An Excel workbook is assembled in the system's temporary directory, `TMPDIR` or `/tmp`, before it's stored, so give that directory room for the largest workbook you allow.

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

Each row commits with its receipt, so a chunk that runs again skips the rows it wrote. An import also needs the job batch tables, which a new application's `create_jobs_table` migration creates with `laravel::queue::tables!()`, and the panel's [database notifications](../notifications/database.md), which `halogen:install --notifications` writes. [The doctor](doctor.md#the-imports-tables) checks the receipt table on each importing model's connection and the workflow tables of the default database store.

## Resume a stopped import

An import whose run fails keeps its files and receipts, and its user gets an **Import stopped** notification. **Try again** there, or among the user's queued runs, resumes the run at the step that failed, after the rows it wrote. Only the user who started the import can resume it, in the panel and tenant it started in, until pruning deletes its files. While another import of theirs into the same list runs, the retry is refused as a second import is, and the stopped one stays among their runs.

A batch's callback moves the run on. The queue runs that callback once and logs its error, so the run also reads its batch every ten minutes and goes on once the batch has finished or is gone. An import whose callback was lost finishes at most ten minutes late.

An operator follows and cancels any run by its ID. An import's workflow is named after the type that `#[halogen::resource]` generates beside the resource or the relation manager, as [Imports](../resources/imports.md) describes. A run's `list` attribute is `halogen.import.{user}/{panel}/{tenant}/{list}`, with each key percent-encoded, and one over 255 characters is stored as its first 190, a dot and its SHA-256. A cancelled run dispatches no more chunks, and a chunk that's running may finish.

```shell
./halogen-shop workflow:list --name=app::admin::resources::products::ProductResourceImport
./halogen-shop workflow:cancel 0198c3a0-7d6e-7c41-9a55-2f1f6f2f7a10
```

Resume an import from the panel rather than with `workflow:retry`. The console command checks neither the user's other import into the list nor whether pruning deleted the run's files.

## Scheduled pruning [#schedule-halogenprune]

Run `schedule:run` every minute, or `schedule:work` as a process of its own. Register a `#[schedule::tasks]` function that prunes the panels hourly, recovers stranded workflow runs every five minutes and prunes the workflows' history daily:

::include[../../../rust/examples/shop/docs/deployment/tests/samples/workers.rs#deployment/workers/6]{meta='title="src/console/mod.rs"'}

One prune runs at a time. `halogen:prune` holds a lock in the application's default cache store while it runs, and for six hours at most after a process that dies. A prune that finds the lock taken prints that the command is already running and exits with `0`. Servers share the lock through a shared store such as `database` or `redis`, while the `memory` store locks within one process alone. When several servers run the scheduler, chain `on_one_runner()` as well, which needs the same shared store, so that one server starts each task.

| Data | When pruning deletes it |
|---|---|
| Uploads that no save took | After one day. |
| Export and import files, abandoned working files included | Past the panel's [file retention](files.md#keep-export-files-for-as-long-as-you-need), seven days by default. An import's receipts go first, then its files. |
| [Activity log entries](../resources/activity-log.md) | Past the panel's `activity_log_retention`, when it's set. Otherwise they stay. |
| Discussion messages | Once their record is deleted. |
| [Collaborative drafts](../realtime/collaborative-editing.md) | Past the panel's `collaboration_draft_retention` without an edit, 30 days by default. |
| [Personal access tokens](../integrations/access.md) | More than a day after they expired or were revoked. |
| OAuth codes and tokens | With an OAuth store, more than a day after they expired or were revoked. |

Each panel prunes its own files, and panels that share a disk leave each other's alone. The command prints what it deleted. An error while listing or deleting is reported and the rest is still deleted, and the command then exits with `1`. A file whose import receipts couldn't be deleted stays until the next run. A failed prune never fails a user's request.

## See also

- How-to: [Run long actions in the background](../actions/queued-actions.md)
- How-to: [Check a release with halogen:doctor](doctor.md)
- Reference: [Production checklist](checklist.md)
- Explanation: [Security boundaries and responsibilities](../concepts/security.md)
