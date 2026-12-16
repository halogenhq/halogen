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

Run a worker alongside the [application server](deployment.md) to finish queued operations. Schedule recovery and cleanup so that interrupted imports resume and temporary files have a bounded lifetime.

## Run a queue worker

Supervise the release binary on the same queue connection the application uses. Restart workers with each release. A `sync` connection runs jobs inside the request and triggers a doctor finding outside development.

```shell
./halogen-shop queue:work
```

| Work | What to expect on the queue |
|---|---|
| Account mail | Password resets, verification links, address changes and email codes. |
| [Queued actions](../actions/queued-actions.md) | A job for a record or collection, or chunks of 100 for a bulk action, followed by a database notification. |
| [Queued and Excel exports](../resources/exports.md) | Plan the keys, process ranges of 10,000 records in a batch, assemble the file and notify the user. |
| [Imports](../resources/imports.md) | A durable workflow dispatches batches of row chunks and sends the result. |
| Broadcasting | Deliver events after a write commits. |
| [Discussions](../realtime/discussions.md) | Deliver discussion notifications. |

Relation managers use the same import and export jobs over the owner's related records.

## Check access when jobs run

Jobs restore the originating panel and tenant. Actions, imports and exports recheck panel access and tenant membership. Queued actions check each record again. A manager's import or export binds the manager to its owner as the owner's editor does.

Freezing export keys keeps records in the same range while other writes continue. Workbook assembly uses `TMPDIR` or `/tmp` before storing the file. Size that space for the largest workbook you allow.

## Give imports their tables

Install the workflow and receipt migrations before enabling imports. Check the command's report for missing job batch tables from `laravel::queue::tables!()` and missing database notifications.

```shell
./halogen-shop halogen:install --imports
./halogen-shop migrate
```

The installer skips the workflow migration if a migration already declares the workflow tables. Otherwise the migration consists of this macro call.

::include[../../../rust/examples/shop/database/migrations/2026_12_10_019001_create_workflow_tables.rs#deployment/workers/3]{meta='title="database/migrations/2026_12_10_019001_create_workflow_tables.rs"'}

The second migration gives `imported_rows` a primary key over the import ID and line number.

::include[../../../rust/examples/shop/database/migrations/2026_12_10_019002_create_imported_rows_table.rs#deployment/workers/4]{meta='title="database/migrations/2026_12_10_019002_create_imported_rows_table.rs"'}

Each row commits with its receipt, so a job that runs again skips the lines it wrote. [The doctor](doctor.md#the-imports-tables) checks the receipt table on each importing model's connection and the workflow tables for the default database store.

## Resume a stopped import

An import whose run fails keeps its files and receipts, and its user gets an **Import stopped** notification. **Try again** there, or among the user's queued runs, resumes the run at the step that failed, after the rows it wrote. Only the user who started the import can resume it, in the panel and tenant it started in, until pruning deletes its files. While another import of theirs into the same list runs, the retry is refused as a second import is, and the stopped one stays among their runs.

A batch's callback resumes the run. The queue runs that callback once and logs its error, so the run also reads its batch every ten minutes and goes on once the batch has finished or is gone. An import whose callback was lost finishes at most ten minutes late.

An operator works on any run by its ID. List an import's runs by its workflow's name, the path of the type that the macro generates beside the resource or the manager, as [Imports](../resources/imports.md) describes. A run's `list` attribute is `halogen.import.{user}/{panel}/{tenant}/{list}`, with each key percent-encoded, and one over 255 characters is its first 190, a dot and its SHA-256. A cancelled run stops dispatching, though an active chunk can finish.

```shell
./halogen-shop workflow:list --name=app::admin::resources::products::ProductResourceImport
./halogen-shop workflow:cancel 0198c3a0-7d6e-7c41-9a55-2f1f6f2f7a10
./halogen-shop workflow:retry 0198c3a0-7d6e-7c41-9a55-2f1f6f2f7a10
```

## Scheduled pruning [#schedule-halogenprune]

Invoke `schedule:run` every minute. Register `schedule` with `#[schedule::tasks]` to prune panel data hourly, recover workflows every five minutes and prune workflow history daily.

::include[../../../rust/examples/shop/docs/deployment/tests/samples/workers.rs#deployment/workers/6]{meta='title="src/console/mod.rs"'}

One prune runs at a time. `halogen:prune` holds a lock in the application's default cache store while it runs, and for six hours at most if its process dies. A prune that finds the lock held prints that the command is already running and exits with `0`. Servers share the lock through a shared cache store such as `database` or `redis`, while the `memory` store only locks within one process. With several servers running the scheduler, chain `on_one_runner()` too, which needs the same shared store, so that one server starts each task.

| Data | When pruning removes it |
|---|---|
| Pending uploads | Unclaimed for more than one day. |
| Exports, imports and abandoned working files | Past [file retention](files.md#keep-export-files-for-as-long-as-you-need), seven days by default. Import receipts go with their import. |
| [Activity history](../resources/activity-log.md) | Past `activity_log_retention` if configured. Otherwise keep it. |
| Discussion messages | The associated record was deleted. |
| [Collaborative drafts](../realtime/collaborative-editing.md) | Idle beyond `collaboration_draft_retention`, 30 days by default. |
| [Personal access tokens](../integrations/access.md) | Expired or revoked more than a day ago. |
| OAuth codes and tokens | With an OAuth store, expired or revoked more than a day ago. |

The command reports removals and continues after listing or deletion errors. Errors give an exit status of `1`. The next run retries remaining data without interrupting user requests.

## See also

- Reference: [Production checklist](checklist.md)
- How-to: [Check a release with halogen:doctor](doctor.md)
- Testing: [Test events and collaboration](../testing/events-and-notifications.md)
- Explanation: [Security boundaries and responsibilities](../concepts/security.md)
